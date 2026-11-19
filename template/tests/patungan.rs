// SPDX-License-Identifier: MIT
//! Engine tests for Patungan, run in-process against the real Ootle engine.
//!
//! Covers the required paths: fund-and-release, release too early, contribute
//! after the deadline, refunds after a missed deadline, cancel + refunds, only
//! the owner can cancel, a funded pot cannot be cancelled, creation validation,
//! topping up, and double release.

use tari_template_lib::{
    prelude::TARI_TOKEN,
    types::{Amount, ComponentAddress, NonFungibleAddress},
};
use tari_template_test_tooling::{
    TemplateTest,
    crypto::RistrettoSecretKey,
    engine_types::virtual_substate::{VirtualSubstate, VirtualSubstateId},
    support::assert_error::assert_reject_reason,
    transaction::args,
};

const TEMPLATE: &str = "Patungan";
const START: u64 = 10;
const DEADLINE: u64 = 20;
const GOAL: u64 = 1_000;
const TITLE: &str = "Beli 1 ekor kambing qurban bareng";

struct Party {
    account: ComponentAddress,
    proof: NonFungibleAddress,
    key: RistrettoSecretKey,
}

fn party(test: &mut TemplateTest) -> Party {
    let (account, proof, key) = test.create_funded_account();
    Party { account, proof, key }
}

fn set_epoch(test: &mut TemplateTest, epoch: u64) {
    test.set_virtual_substate(
        VirtualSubstateId::CurrentEpoch,
        VirtualSubstate::CurrentEpoch(epoch),
    );
}

fn create_pot(
    test: &mut TemplateTest,
    organizer: &Party,
    seller: ComponentAddress,
    goal: u64,
    deadline: u64,
) -> ComponentAddress {
    let template = test.get_template_address(TEMPLATE);
    test.execute_expect_success(
        test.transaction()
            .call_function(
                template,
                "new",
                args![organizer.account, seller, TITLE, Amount::from(goal), deadline],
            )
            .build_and_seal(&organizer.key),
        vec![organizer.proof.clone()],
    );
    let mut pots = test
        .read_only_state_store()
        .get_components_by_template_address(template)
        .unwrap();
    pots.pop().unwrap().0
}

fn contribute(test: &mut TemplateTest, from: &Party, pot: ComponentAddress, amount: u64) {
    test.execute_expect_success(
        test.transaction()
            .call_method(from.account, "withdraw", args![TARI_TOKEN, amount])
            .put_last_instruction_output_on_workspace("contribution")
            .call_method(pot, "contribute", args![from.account, Workspace("contribution")])
            .build_and_seal(&from.key),
        vec![from.proof.clone()],
    );
}

fn release(test: &mut TemplateTest, caller: &Party, pot: ComponentAddress) {
    test.execute_expect_success(
        test.transaction()
            .call_method(pot, "release", args![])
            .build_and_seal(&caller.key),
        vec![caller.proof.clone()],
    );
}

fn cancel(test: &mut TemplateTest, caller: &Party, pot: ComponentAddress) {
    test.execute_expect_success(
        test.transaction()
            .call_method(pot, "cancel", args![])
            .build_and_seal(&caller.key),
        vec![caller.proof.clone()],
    );
}

fn refund(test: &mut TemplateTest, caller: &Party, pot: ComponentAddress, account: ComponentAddress) {
    test.execute_expect_success(
        test.transaction()
            .call_method(pot, "refund", args![account])
            .build_and_seal(&caller.key),
        vec![caller.proof.clone()],
    );
}

fn tari(test: &TemplateTest, account: ComponentAddress) -> Amount {
    test.read_only_state_store()
        .get_vaults_for_account(account)
        .unwrap()
        .get(&TARI_TOKEN)
        .map(|v| v.balance())
        .unwrap_or_default()
}

fn pot_balance(test: &TemplateTest, pot: ComponentAddress) -> Amount {
    let vaults = test.read_only_state_store().get_vaults_for_component(pot).unwrap();
    vaults.values().next().map(|v| v.balance()).unwrap_or_default()
}

fn pot_status(test: &TemplateTest, pot: ComponentAddress) -> u8 {
    test.extract_component_value(pot, "$.9")
}

fn pot_raised(test: &TemplateTest, pot: ComponentAddress) -> Amount {
    test.extract_component_value(pot, "$.8")
}

fn seller_account(test: &mut TemplateTest) -> ComponentAddress {
    test.create_empty_account().0
}

#[test]
fn contributions_release_the_pot_to_the_seller_once_the_goal_is_reached() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let alice = party(&mut test);
    let bob = party(&mut test);
    let alice_before = tari(&test, alice.account);
    let bob_before = tari(&test, bob.account);

    contribute(&mut test, &alice, pot, 600);
    contribute(&mut test, &bob, pot, 400);
    assert_eq!(pot_raised(&test, pot), Amount::from(GOAL));
    assert_eq!(pot_balance(&test, pot), Amount::from(GOAL));

    // Anyone can trigger the release, not just the organizer.
    release(&mut test, &bob, pot);

    assert_eq!(tari(&test, seller), Amount::from(GOAL));
    assert_eq!(pot_balance(&test, pot), Amount::zero());
    assert_eq!(pot_status(&test, pot), 1);
    assert_eq!(tari(&test, alice.account), alice_before - Amount::from(600u64));
    assert_eq!(tari(&test, bob.account), bob_before - Amount::from(400u64));
}

#[test]
fn release_before_the_goal_is_rejected() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let alice = party(&mut test);
    contribute(&mut test, &alice, pot, 600);

    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_method(pot, "release", args![])
            .build_and_seal(&alice.key),
        vec![alice.proof.clone()],
    );
    assert_reject_reason(rejected, "goal not reached");
    assert_eq!(pot_balance(&test, pot), Amount::from(600u64));
}

#[test]
fn contributing_after_the_deadline_is_rejected() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let alice = party(&mut test);
    set_epoch(&mut test, DEADLINE + 1);

    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_method(alice.account, "withdraw", args![TARI_TOKEN, 100u64])
            .put_last_instruction_output_on_workspace("contribution")
            .call_method(pot, "contribute", args![alice.account, Workspace("contribution")])
            .build_and_seal(&alice.key),
        vec![alice.proof.clone()],
    );
    assert_reject_reason(rejected, "deadline has passed");
}

#[test]
fn refunds_open_after_a_missed_deadline() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let alice = party(&mut test);
    let bob = party(&mut test);
    let alice_before = tari(&test, alice.account);
    let bob_before = tari(&test, bob.account);
    contribute(&mut test, &alice, pot, 600);
    contribute(&mut test, &bob, pot, 300);

    // Refunds are closed before the deadline.
    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_method(pot, "refund", args![alice.account])
            .build_and_seal(&alice.key),
        vec![alice.proof.clone()],
    );
    assert_reject_reason(rejected, "refunds are not open yet");

    set_epoch(&mut test, DEADLINE + 1);
    refund(&mut test, &alice, pot, alice.account);
    refund(&mut test, &bob, pot, bob.account);

    assert_eq!(tari(&test, alice.account), alice_before);
    assert_eq!(tari(&test, bob.account), bob_before);
    assert_eq!(pot_balance(&test, pot), Amount::zero());
    assert_eq!(tari(&test, seller), Amount::zero());
}

#[test]
fn cancel_opens_refunds_and_blocks_release() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let alice = party(&mut test);
    let alice_before = tari(&test, alice.account);
    contribute(&mut test, &alice, pot, 600);

    cancel(&mut test, &organizer, pot);
    assert_eq!(pot_status(&test, pot), 2);

    // A cancelled pot can no longer be released, even if topped up to the goal.
    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_method(pot, "release", args![])
            .build_and_seal(&alice.key),
        vec![alice.proof.clone()],
    );
    assert_reject_reason(rejected, "pot is not open");

    refund(&mut test, &alice, pot, alice.account);
    assert_eq!(tari(&test, alice.account), alice_before);
    assert_eq!(pot_balance(&test, pot), Amount::zero());
}

#[test]
fn only_the_owner_can_cancel() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let mallory = party(&mut test);
    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_method(pot, "cancel", args![])
            .build_and_seal(&mallory.key),
        vec![mallory.proof.clone()],
    );
    assert_reject_reason(rejected, "Access Denied");
    assert_eq!(pot_status(&test, pot), 0);
}

#[test]
fn a_funded_pot_cannot_be_cancelled() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let alice = party(&mut test);
    contribute(&mut test, &alice, pot, GOAL);

    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_method(pot, "cancel", args![])
            .build_and_seal(&organizer.key),
        vec![organizer.proof.clone()],
    );
    assert_reject_reason(rejected, "goal already reached, cannot cancel");
    assert_eq!(pot_status(&test, pot), 0);
}

#[test]
fn creation_rejects_a_past_deadline_a_zero_goal_and_an_empty_title() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let template = test.get_template_address(TEMPLATE);

    // Deadline equal to the current epoch is not in the future.
    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_function(
                template,
                "new",
                args![organizer.account, seller, TITLE, Amount::from(GOAL), START],
            )
            .build_and_seal(&organizer.key),
        vec![organizer.proof.clone()],
    );
    assert_reject_reason(rejected, "deadline must be in the future");

    // A zero goal is not a pot.
    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_function(
                template,
                "new",
                args![organizer.account, seller, TITLE, Amount::from(0u64), DEADLINE],
            )
            .build_and_seal(&organizer.key),
        vec![organizer.proof.clone()],
    );
    assert_reject_reason(rejected, "goal must be more than zero");

    // An empty title is not a pot either.
    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_function(
                template,
                "new",
                args![organizer.account, seller, "", Amount::from(GOAL), DEADLINE],
            )
            .build_and_seal(&organizer.key),
        vec![organizer.proof.clone()],
    );
    assert_reject_reason(rejected, "title must be 1 to 140 bytes");
}

#[test]
fn topping_up_keeps_one_record_and_refunds_once() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let alice = party(&mut test);
    let alice_before = tari(&test, alice.account);
    contribute(&mut test, &alice, pot, 200);
    contribute(&mut test, &alice, pot, 150);
    assert_eq!(pot_raised(&test, pot), Amount::from(350u64));
    let contributor_count: u64 = test.extract_component_value(pot, "$.7");
    assert_eq!(contributor_count, 1);

    set_epoch(&mut test, DEADLINE + 1);
    refund(&mut test, &alice, pot, alice.account);
    assert_eq!(tari(&test, alice.account), alice_before);

    // A second refund for the same account returns zero and moves nothing.
    refund(&mut test, &alice, pot, alice.account);
    assert_eq!(tari(&test, alice.account), alice_before);
    assert_eq!(pot_balance(&test, pot), Amount::zero());
}

#[test]
fn a_second_release_is_rejected() {
    let mut test = TemplateTest::my_crate();
    set_epoch(&mut test, START);
    let organizer = party(&mut test);
    let seller = seller_account(&mut test);
    let pot = create_pot(&mut test, &organizer, seller, GOAL, DEADLINE);

    let alice = party(&mut test);
    contribute(&mut test, &alice, pot, GOAL);
    release(&mut test, &alice, pot);

    let rejected = test.execute_expect_failure(
        test.transaction()
            .call_method(pot, "release", args![])
            .build_and_seal(&alice.key),
        vec![alice.proof.clone()],
    );
    assert_reject_reason(rejected, "pot is not open");
}
