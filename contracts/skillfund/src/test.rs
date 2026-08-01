extern crate std;

use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env, String};

struct Fixture {
    env: Env,
    client: SkillFundClient<'static>,
    learner: Address,
    reviewer: Address,
    sponsor: Address,
    token: Address,
}

fn fixture() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(SkillFund, ());
    let client = SkillFundClient::new(&env, &contract_id);
    let learner = Address::generate(&env);
    let reviewer = Address::generate(&env);
    let sponsor = Address::generate(&env);
    let admin = Address::generate(&env);
    let token_contract = env.register_stellar_asset_contract_v2(admin.clone());
    let token = token_contract.address();
    token::StellarAssetClient::new(&env, &token).mint(&sponsor, &2_000);
    Fixture { env, client, learner, reviewer, sponsor, token }
}

fn create_ready_campaign(f: &Fixture) -> u64 {
    let id = f.client.create_campaign(
        &f.learner,
        &f.reviewer,
        &f.token,
        &String::from_str(&f.env, "Full-Stack Certification"),
        &String::from_str(&f.env, "Complete training and build a portfolio"),
        &1_000,
        &2,
    );
    f.client.add_milestone(&f.learner, &id, &0, &String::from_str(&f.env, "Foundations"), &400);
    f.client.add_milestone(&f.learner, &id, &1, &String::from_str(&f.env, "Capstone"), &600);
    id
}

#[test]
fn creates_campaign_and_milestones() {
    let f = fixture();
    let id = create_ready_campaign(&f);
    let campaign = f.client.get_campaign(&id);
    assert_eq!(campaign.total_amount, 1_000);
    assert_eq!(campaign.status, CampaignStatus::Open);
    assert_eq!(f.client.get_milestone(&id, &0).amount, 400);
}

#[test]
fn funding_moves_tokens_into_escrow() {
    let f = fixture();
    let id = create_ready_campaign(&f);
    f.client.fund_campaign(&f.sponsor, &id);
    let token_client = token::TokenClient::new(&f.env, &f.token);
    assert_eq!(token_client.balance(&f.client.address), 1_000);
    assert_eq!(f.client.get_campaign(&id).status, CampaignStatus::Active);
}

#[test]
fn approved_milestone_releases_payment() {
    let f = fixture();
    let id = create_ready_campaign(&f);
    f.client.fund_campaign(&f.sponsor, &id);
    f.client.submit_milestone(&f.learner, &id, &0, &String::from_str(&f.env, "ipfs://proof"));
    f.client.review_milestone(&f.reviewer, &id, &0, &true);
    f.client.release_payment(&f.sponsor, &id, &0);
    assert_eq!(token::TokenClient::new(&f.env, &f.token).balance(&f.learner), 400);
    assert_eq!(f.client.get_milestone(&id, &0).status, MilestoneStatus::Paid);
}

#[test]
fn rejection_allows_resubmission() {
    let f = fixture();
    let id = create_ready_campaign(&f);
    f.client.fund_campaign(&f.sponsor, &id);
    f.client.submit_milestone(&f.learner, &id, &0, &String::from_str(&f.env, "proof-1"));
    f.client.review_milestone(&f.reviewer, &id, &0, &false);
    f.client.submit_milestone(&f.learner, &id, &0, &String::from_str(&f.env, "proof-2"));
    assert_eq!(f.client.get_milestone(&id, &0).status, MilestoneStatus::Submitted);
}

#[test]
fn full_completion_updates_campaign() {
    let f = fixture();
    let id = create_ready_campaign(&f);
    f.client.fund_campaign(&f.sponsor, &id);
    for index in 0..2 {
        f.client.submit_milestone(&f.learner, &id, &index, &String::from_str(&f.env, "proof"));
        f.client.review_milestone(&f.reviewer, &id, &index, &true);
        f.client.release_payment(&f.sponsor, &id, &index);
    }
    assert_eq!(f.client.get_campaign(&id).status, CampaignStatus::Completed);
    assert_eq!(token::TokenClient::new(&f.env, &f.token).balance(&f.learner), 1_000);
}

#[test]
fn sponsor_can_refund_unsubmitted_balance() {
    let f = fixture();
    let id = create_ready_campaign(&f);
    f.client.fund_campaign(&f.sponsor, &id);
    let refunded = f.client.refund_remaining(&f.sponsor, &id);
    assert_eq!(refunded, 1_000);
    assert_eq!(f.client.get_campaign(&id).status, CampaignStatus::Cancelled);
}

#[test]
#[should_panic]
fn cannot_fund_milestones_with_wrong_total() {
    let f = fixture();
    let id = f.client.create_campaign(
        &f.learner, &f.reviewer, &f.token,
        &String::from_str(&f.env, "Course"), &String::from_str(&f.env, "Goal"), &1_000, &1,
    );
    f.client.add_milestone(&f.learner, &id, &0, &String::from_str(&f.env, "Only"), &900);
    f.client.fund_campaign(&f.sponsor, &id);
}

#[test]
fn limits_milestone_count() {
    let f = fixture();
    let result = f.client.try_create_campaign(
        &f.learner, &f.reviewer, &f.token,
        &String::from_str(&f.env, "Course"), &String::from_str(&f.env, "Goal"), &100, &13,
    );
    assert!(result.is_err());
}
