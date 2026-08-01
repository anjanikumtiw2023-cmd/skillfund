#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env,
    String,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CampaignStatus {
    Open,
    Funded,
    Active,
    Completed,
    Cancelled,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MilestoneStatus {
    Pending,
    Submitted,
    Approved,
    Rejected,
    Paid,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Campaign {
    pub id: u64,
    pub learner: Address,
    pub reviewer: Address,
    pub sponsor: Option<Address>,
    pub token: Address,
    pub title: String,
    pub goal: String,
    pub total_amount: i128,
    pub funded_amount: i128,
    pub released_amount: i128,
    pub milestone_count: u32,
    pub status: CampaignStatus,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Milestone {
    pub campaign_id: u64,
    pub index: u32,
    pub title: String,
    pub amount: i128,
    pub evidence: Option<String>,
    pub status: MilestoneStatus,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    NextCampaignId,
    Campaign(u64),
    Milestone(u64, u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    CampaignNotFound = 1,
    MilestoneNotFound = 2,
    InvalidAmount = 3,
    InvalidMilestoneCount = 4,
    InvalidStatus = 5,
    NotLearner = 6,
    NotReviewer = 7,
    NotSponsor = 8,
    AlreadyFunded = 9,
    AmountMismatch = 10,
    EvidenceRequired = 11,
    OutstandingMilestones = 12,
}

#[contractevent]
pub struct CampaignCreated {
    #[topic]
    pub campaign_id: u64,
    #[topic]
    pub learner: Address,
    pub amount: i128,
}

#[contractevent]
pub struct CampaignFunded {
    #[topic]
    pub campaign_id: u64,
    #[topic]
    pub sponsor: Address,
    pub amount: i128,
}

#[contractevent]
pub struct MilestoneChanged {
    #[topic]
    pub campaign_id: u64,
    #[topic]
    pub index: u32,
    pub status: MilestoneStatus,
}

#[contractevent]
pub struct PaymentReleased {
    #[topic]
    pub campaign_id: u64,
    #[topic]
    pub index: u32,
    pub learner: Address,
    pub amount: i128,
}

#[contract]
pub struct SkillFund;

#[contractimpl]
impl SkillFund {
    pub fn create_campaign(
        env: Env,
        learner: Address,
        reviewer: Address,
        token: Address,
        title: String,
        goal: String,
        total_amount: i128,
        milestone_count: u32,
    ) -> Result<u64, Error> {
        learner.require_auth();
        if total_amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if milestone_count == 0 || milestone_count > 12 {
            return Err(Error::InvalidMilestoneCount);
        }

        let id = env.storage().instance().get(&DataKey::NextCampaignId).unwrap_or(1u64);
        let campaign = Campaign {
            id,
            learner: learner.clone(),
            reviewer,
            sponsor: None,
            token,
            title,
            goal,
            total_amount,
            funded_amount: 0,
            released_amount: 0,
            milestone_count,
            status: CampaignStatus::Open,
        };
        env.storage().persistent().set(&DataKey::Campaign(id), &campaign);
        env.storage().instance().set(&DataKey::NextCampaignId, &(id + 1));
        CampaignCreated { campaign_id: id, learner, amount: total_amount }.publish(&env);
        Ok(id)
    }

    pub fn add_milestone(
        env: Env,
        learner: Address,
        campaign_id: u64,
        index: u32,
        title: String,
        amount: i128,
    ) -> Result<(), Error> {
        learner.require_auth();
        let campaign = Self::load_campaign(&env, campaign_id)?;
        if learner != campaign.learner { return Err(Error::NotLearner); }
        if campaign.status != CampaignStatus::Open { return Err(Error::InvalidStatus); }
        if index >= campaign.milestone_count { return Err(Error::InvalidMilestoneCount); }
        if amount <= 0 { return Err(Error::InvalidAmount); }
        let key = DataKey::Milestone(campaign_id, index);
        if env.storage().persistent().has(&key) { return Err(Error::InvalidStatus); }
        env.storage().persistent().set(&key, &Milestone {
            campaign_id, index, title, amount, evidence: None, status: MilestoneStatus::Pending,
        });
        Ok(())
    }

    pub fn fund_campaign(env: Env, sponsor: Address, campaign_id: u64) -> Result<(), Error> {
        sponsor.require_auth();
        let mut campaign = Self::load_campaign(&env, campaign_id)?;
        if campaign.status != CampaignStatus::Open { return Err(Error::AlreadyFunded); }
        Self::validate_milestones(&env, &campaign)?;
        token::TokenClient::new(&env, &campaign.token).transfer(
            &sponsor,
            &env.current_contract_address(),
            &campaign.total_amount,
        );
        campaign.sponsor = Some(sponsor.clone());
        campaign.funded_amount = campaign.total_amount;
        campaign.status = CampaignStatus::Active;
        Self::save_campaign(&env, &campaign);
        CampaignFunded { campaign_id, sponsor, amount: campaign.total_amount }.publish(&env);
        Ok(())
    }

    pub fn submit_milestone(
        env: Env,
        learner: Address,
        campaign_id: u64,
        index: u32,
        evidence: String,
    ) -> Result<(), Error> {
        learner.require_auth();
        let campaign = Self::load_campaign(&env, campaign_id)?;
        if learner != campaign.learner { return Err(Error::NotLearner); }
        if campaign.status != CampaignStatus::Active { return Err(Error::InvalidStatus); }
        if evidence.len() == 0 { return Err(Error::EvidenceRequired); }
        let mut milestone = Self::load_milestone(&env, campaign_id, index)?;
        if milestone.status != MilestoneStatus::Pending && milestone.status != MilestoneStatus::Rejected {
            return Err(Error::InvalidStatus);
        }
        milestone.evidence = Some(evidence);
        milestone.status = MilestoneStatus::Submitted;
        Self::save_milestone(&env, &milestone);
        MilestoneChanged { campaign_id, index, status: MilestoneStatus::Submitted }.publish(&env);
        Ok(())
    }

    pub fn review_milestone(
        env: Env,
        reviewer: Address,
        campaign_id: u64,
        index: u32,
        approve: bool,
    ) -> Result<(), Error> {
        reviewer.require_auth();
        let campaign = Self::load_campaign(&env, campaign_id)?;
        if reviewer != campaign.reviewer { return Err(Error::NotReviewer); }
        if campaign.status != CampaignStatus::Active { return Err(Error::InvalidStatus); }
        let mut milestone = Self::load_milestone(&env, campaign_id, index)?;
        if milestone.status != MilestoneStatus::Submitted { return Err(Error::InvalidStatus); }
        milestone.status = if approve { MilestoneStatus::Approved } else { MilestoneStatus::Rejected };
        Self::save_milestone(&env, &milestone);
        MilestoneChanged { campaign_id, index, status: milestone.status }.publish(&env);
        Ok(())
    }

    pub fn release_payment(
        env: Env,
        sponsor: Address,
        campaign_id: u64,
        index: u32,
    ) -> Result<(), Error> {
        sponsor.require_auth();
        let mut campaign = Self::load_campaign(&env, campaign_id)?;
        if campaign.sponsor != Some(sponsor) { return Err(Error::NotSponsor); }
        if campaign.status != CampaignStatus::Active { return Err(Error::InvalidStatus); }
        let mut milestone = Self::load_milestone(&env, campaign_id, index)?;
        if milestone.status != MilestoneStatus::Approved { return Err(Error::InvalidStatus); }

        token::TokenClient::new(&env, &campaign.token).transfer(
            &env.current_contract_address(),
            &campaign.learner,
            &milestone.amount,
        );
        milestone.status = MilestoneStatus::Paid;
        campaign.released_amount += milestone.amount;
        if campaign.released_amount == campaign.total_amount {
            campaign.status = CampaignStatus::Completed;
        }
        Self::save_milestone(&env, &milestone);
        Self::save_campaign(&env, &campaign);
        PaymentReleased { campaign_id, index, learner: campaign.learner, amount: milestone.amount }.publish(&env);
        Ok(())
    }

    pub fn cancel_campaign(env: Env, learner: Address, campaign_id: u64) -> Result<(), Error> {
        learner.require_auth();
        let mut campaign = Self::load_campaign(&env, campaign_id)?;
        if learner != campaign.learner { return Err(Error::NotLearner); }
        if campaign.status != CampaignStatus::Open { return Err(Error::InvalidStatus); }
        campaign.status = CampaignStatus::Cancelled;
        Self::save_campaign(&env, &campaign);
        Ok(())
    }

    pub fn refund_remaining(env: Env, sponsor: Address, campaign_id: u64) -> Result<i128, Error> {
        sponsor.require_auth();
        let mut campaign = Self::load_campaign(&env, campaign_id)?;
        if campaign.sponsor != Some(sponsor.clone()) { return Err(Error::NotSponsor); }
        if campaign.status != CampaignStatus::Active { return Err(Error::InvalidStatus); }
        for index in 0..campaign.milestone_count {
            let milestone = Self::load_milestone(&env, campaign_id, index)?;
            if milestone.status == MilestoneStatus::Submitted || milestone.status == MilestoneStatus::Approved {
                return Err(Error::OutstandingMilestones);
            }
        }
        let refund = campaign.funded_amount - campaign.released_amount;
        if refund > 0 {
            token::TokenClient::new(&env, &campaign.token).transfer(
                &env.current_contract_address(), &sponsor, &refund,
            );
        }
        campaign.status = CampaignStatus::Cancelled;
        Self::save_campaign(&env, &campaign);
        Ok(refund)
    }

    pub fn get_campaign(env: Env, campaign_id: u64) -> Result<Campaign, Error> {
        Self::load_campaign(&env, campaign_id)
    }

    pub fn get_milestone(env: Env, campaign_id: u64, index: u32) -> Result<Milestone, Error> {
        Self::load_milestone(&env, campaign_id, index)
    }

    fn validate_milestones(env: &Env, campaign: &Campaign) -> Result<(), Error> {
        let mut total = 0i128;
        for index in 0..campaign.milestone_count {
            total += Self::load_milestone(env, campaign.id, index)?.amount;
        }
        if total != campaign.total_amount { return Err(Error::AmountMismatch); }
        Ok(())
    }

    fn load_campaign(env: &Env, id: u64) -> Result<Campaign, Error> {
        env.storage().persistent().get(&DataKey::Campaign(id)).ok_or(Error::CampaignNotFound)
    }
    fn save_campaign(env: &Env, campaign: &Campaign) {
        env.storage().persistent().set(&DataKey::Campaign(campaign.id), campaign);
    }
    fn load_milestone(env: &Env, id: u64, index: u32) -> Result<Milestone, Error> {
        env.storage().persistent().get(&DataKey::Milestone(id, index)).ok_or(Error::MilestoneNotFound)
    }
    fn save_milestone(env: &Env, milestone: &Milestone) {
        env.storage().persistent().set(&DataKey::Milestone(milestone.campaign_id, milestone.index), milestone);
    }
}

#[cfg(test)]
mod test;

