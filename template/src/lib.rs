// SPDX-License-Identifier: MIT
//! Patungan — group-buy escrow on Tari Ootle.
//!
//! Indonesians run a *patungan* (group buy) for almost everything: bulk groceries,
//! a qurban animal, a class trip, an office gift. Today the money moves through chat
//! and manual bank transfers, and one person — the organizer — holds it all. If they
//! disappear, change their mind, or "borrow" it for a week, everyone else just loses.
//!
//! Patungan moves the trust into the template:
//! - The organizer opens a pot with a title, a goal amount, a deadline (epoch), and
//!   the seller's account. Anyone can contribute TARI until the deadline.
//! - Once the pot reaches the goal, anyone can call `release` and the whole pot goes
//!   to the seller. The organizer can never touch the money.
//! - If the deadline passes and the goal was not reached, every contributor can call
//!   `refund` and get their own contribution back, in full.
//! - The organizer can `cancel` an unfunded pot (refunds open immediately), but once
//!   the goal is reached a pot can no longer be cancelled — the only exit is paying
//!   the seller.
//!
//! The demo at `docs/` is a walletless simulation of this exact state machine; the
//! "On-chain" tab explains how to publish the template and connect a real wallet.

use tari_template_lib::prelude::*;

#[template]
mod patungan {
    use super::*;

    /// A pot is open for contributions.
    pub const STATUS_OPEN: u8 = 0;
    /// The pot reached its goal and was paid to the seller.
    pub const STATUS_RELEASED: u8 = 1;
    /// The organizer cancelled the pot before it was funded; refunds are open.
    pub const STATUS_CANCELLED: u8 = 2;

    /// "Beli 1 ekor kambing qurban bareng" fits; a novel does not.
    pub const MAX_TITLE_BYTES: usize = 140;
    /// Keeps the component state small.
    pub const MAX_CONTRIBUTORS: usize = 64;

    pub struct Patungan {
        /// The account that opened the pot (shown for display; `cancel` is enforced by
        /// the component owner badge, i.e. the signer who created the pot).
        organizer: ComponentAddress,
        /// The account that receives the whole pot when the goal is reached.
        seller: ComponentAddress,
        /// What the group is buying together.
        title: String,
        /// The amount the group must reach for the seller to be paid.
        goal: Amount,
        /// Last epoch in which contributions are accepted.
        deadline_epoch: u64,
        /// The pot. Only ever holds TARI.
        vault: Vault,
        /// One record per contributor: (account, total contributed).
        contributions: Vec<(ComponentAddress, Amount)>,
        /// Distinct contributors so far (never decreases, even after a refund).
        contributor_count: u64,
        total_raised: Amount,
        status: u8,
    }

    impl Patungan {
        /// Opens a pot. The signer of the creating transaction becomes the owner — the
        /// only one who can call `cancel`.
        pub fn new(
            organizer: ComponentAddress,
            seller: ComponentAddress,
            title: String,
            goal: Amount,
            deadline_epoch: u64,
        ) -> Component<Self> {
            assert!(!title.is_empty() && title.len() <= MAX_TITLE_BYTES, "title must be 1 to 140 bytes");
            assert!(goal.is_positive(), "goal must be more than zero");
            assert!(
                deadline_epoch > Consensus::current_epoch(),
                "deadline must be in the future"
            );

            let access_rules = ComponentAccessRules::new()
                .method("contribute", rule![allow_all])
                .method("release", rule![allow_all])
                .method("refund", rule![allow_all])
                .method("info", rule![allow_all]);

            Component::new(Self {
                organizer,
                seller,
                title,
                goal,
                deadline_epoch,
                vault: Vault::new_empty(TARI_TOKEN),
                contributions: Vec::new(),
                contributor_count: 0,
                total_raised: Amount::zero(),
                status: STATUS_OPEN,
            })
            .with_access_rules(access_rules)
            .create()
        }

        /// Adds TARI to the pot, recorded against `contributor`. Open pots only, and
        /// only up to and including the deadline epoch. A contributor may top up;
        /// their record keeps one running total.
        ///
        /// The caller names the account the contribution is recorded against. Naming
        /// someone else's account only ever gives *them* the money — a refund pays
        /// the recorded account, never the caller — so there is nothing to steal
        /// by lying here, only your own contribution to lose.
        pub fn contribute(&mut self, contributor: ComponentAddress, contribution: Bucket) {
            assert!(self.status == STATUS_OPEN, "pot is not open");
            assert!(
                Consensus::current_epoch() <= self.deadline_epoch,
                "deadline has passed"
            );
            assert!(
                contribution.resource_address() == TARI_TOKEN,
                "contributions must be in TARI"
            );
            let amount = contribution.amount();
            assert!(amount.is_positive(), "contribution must be more than zero");

            match self
                .contributions
                .iter_mut()
                .find(|(account, _)| *account == contributor)
            {
                Some((_, total)) => {
                    *total = total.saturating_add(amount);
                }
                None => {
                    assert!(
                        self.contributions.len() < MAX_CONTRIBUTORS,
                        "too many contributors"
                    );
                    self.contributions.push((contributor, amount));
                    self.contributor_count += 1;
                }
            }

            self.vault.deposit(contribution);
            self.total_raised = self.total_raised.saturating_add(amount);

            emit_event("Contribute", metadata![
                "title" => self.title.clone(),
                "amount" => amount,
                "total_raised" => self.total_raised,
            ]);
        }

        /// Pays the whole pot to the seller. Anyone can trigger it, but only once the
        /// goal is reached — and only while the pot is still open.
        pub fn release(&mut self) -> Amount {
            assert!(self.status == STATUS_OPEN, "pot is not open");
            let balance = self.vault.balance();
            assert!(balance >= self.goal, "goal not reached");

            let bucket = self.vault.withdraw(balance);
            ComponentManager::get(self.seller).invoke("deposit", args![bucket]);
            self.status = STATUS_RELEASED;

            emit_event("Release", metadata![
                "title" => self.title.clone(),
                "amount" => balance,
            ]);
            balance
        }

        /// Cancels an unfunded pot and opens refunds immediately. Owner only.
        /// A pot that already reached its goal cannot be cancelled — the only exit
        /// then is paying the seller.
        pub fn cancel(&mut self) {
            assert!(self.status == STATUS_OPEN, "pot is not open");
            assert!(self.total_raised < self.goal, "goal already reached, cannot cancel");
            self.status = STATUS_CANCELLED;

            emit_event("Cancel", metadata![
                "title" => self.title.clone(),
                "total_raised" => self.total_raised,
            ]);
        }

        /// Returns one contributor's whole contribution to their own account.
        ///
        /// Refunds are open when the pot was cancelled, or when the deadline has
        /// passed without reaching the goal. Refunding to `account` can only ever
        /// pay `account` — passing someone else's address pays them, not you.
        /// A second refund for the same account returns zero.
        pub fn refund(&mut self, account: ComponentAddress) -> Amount {
            let refundable = self.status == STATUS_CANCELLED
                || (self.status == STATUS_OPEN
                    && Consensus::current_epoch() > self.deadline_epoch
                    && self.total_raised < self.goal);
            assert!(refundable, "refunds are not open yet");

            let Some(position) = self
                .contributions
                .iter()
                .position(|(contributor, _)| *contributor == account)
            else {
                return Amount::zero();
            };
            let amount = self.contributions[position].1;
            if amount.is_zero() {
                return Amount::zero();
            }
            self.contributions[position].1 = Amount::zero();

            let bucket = self.vault.withdraw(amount);
            ComponentManager::get(account).invoke("deposit", args![bucket]);

            emit_event("Refund", metadata![
                "title" => self.title.clone(),
                "amount" => amount,
            ]);
            amount
        }

        /// Returns (title, organizer, seller, goal, total raised, deadline epoch,
        /// contributor count, status).
        pub fn info(
            &self,
        ) -> (String, ComponentAddress, ComponentAddress, Amount, Amount, u64, u64, u8) {
            (
                self.title.clone(),
                self.organizer,
                self.seller,
                self.goal,
                self.total_raised,
                self.deadline_epoch,
                self.contributor_count,
                self.status,
            )
        }
    }
}
