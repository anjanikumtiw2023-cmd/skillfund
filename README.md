# SkillFund

SkillFund is a milestone-based education grant platform built for Stellar. Sponsors fund a learner's campaign, reviewers verify submitted evidence, and a Soroban contract releases support only after approved progress.

## Current status

- Responsive MVP frontend
- Campaign discovery and creation prototype
- Soroban contract source
- Eight contract test scenarios
- Testnet deployment and real Freighter integration are the next phase

The frontend currently labels wallet and campaign actions as demo behavior. It does not claim that a blockchain transaction occurred.

## Contract workflow

1. A learner creates a campaign and defines its milestones.
2. The milestone amounts must exactly equal the campaign total.
3. A sponsor funds the campaign in one supported Stellar token.
4. The learner submits evidence for a milestone.
5. The assigned reviewer approves or rejects the evidence.
6. The sponsor releases an approved milestone payment.
7. The contract marks the campaign completed after every amount is released.

## Contract methods

- `create_campaign`
- `add_milestone`
- `fund_campaign`
- `submit_milestone`
- `review_milestone`
- `release_payment`
- `cancel_campaign`
- `refund_remaining`
- `get_campaign`
- `get_milestone`

## Safety rules

- Every state-changing role action calls `require_auth`.
- Campaigns accept between 1 and 12 milestones.
- Milestone amounts must be positive and sum to the funded total.
- Evidence is required before review.
- Only the assigned reviewer can approve evidence.
- Only the recorded sponsor can release or refund escrowed funds.
- A milestone cannot be paid twice.
- Refunds are blocked while a milestone is submitted or approved.

## Local setup

Requirements:

- Node.js 22.13 or newer
- Rust with the `wasm32v1-none` target
- Stellar CLI

```bash
npm ci
npm run dev
```

Run the contract tests:

```bash
cargo test --workspace
```

Build the optimized contract:

```bash
stellar contract build
```

Contract source: `contracts/skillfund/src/lib.rs`

## Test coverage

The Rust tests cover:

- Campaign and milestone creation
- Escrow funding
- Approved payment release
- Rejection and evidence resubmission
- Full campaign completion
- Sponsor refund
- Incorrect milestone totals
- Maximum milestone count enforcement

## Technology

- React, TypeScript, and Vinext
- Rust and Soroban SDK
- Stellar token interface
- Stellar Testnet and Freighter planned for integration

## Roadmap

1. Verify the contract with Rust tests.
2. Deploy it to Stellar Testnet.
3. Replace demo wallet behavior with Freighter.
4. Connect frontend reads and signed contract transactions.
5. Add analytics, error monitoring, feedback collection, CI, and submission evidence.
