// Unit tests for the Patungan simulation engine (docs/sim.js).
// Run: node --test docs/app.test.js
import { test } from "node:test";
import assert from "node:assert/strict";
import { PatunganSim, STATUS_OPEN, STATUS_RELEASED, STATUS_CANCELLED } from "./sim.js";

function pot(overrides = {}) {
  return new PatunganSim({
    organizer: "organizer",
    seller: "seller",
    title: "Beli 1 ekor kambing qurban bareng",
    goal: 1000,
    deadlineEpoch: 20,
    currentEpoch: 10,
    ...overrides,
  });
}

test("contributions release the pot to the seller once the goal is reached", () => {
  const p = pot();
  p.contribute("alice", 600);
  p.contribute("bob", 400);
  assert.equal(p.totalRaised, 1000);
  const paid = p.release();
  assert.equal(paid, 1000);
  assert.equal(p.vault, 0);
  assert.equal(p.status, STATUS_RELEASED);
});

test("release before the goal is rejected", () => {
  const p = pot();
  p.contribute("alice", 600);
  assert.throws(() => p.release(), /goal not reached/);
});

test("contributing after the deadline is rejected", () => {
  const p = pot();
  p.currentEpoch = 21;
  assert.throws(() => p.contribute("alice", 100), /deadline has passed/);
});

test("refunds open after a missed deadline and return the full amount", () => {
  const p = pot();
  p.contribute("alice", 600);
  p.contribute("bob", 300);
  assert.throws(() => p.refund("alice"), /refunds are not open yet/);
  p.currentEpoch = 21;
  assert.equal(p.refund("alice"), 600);
  assert.equal(p.refund("bob"), 300);
  assert.equal(p.vault, 0);
  // A second refund returns zero.
  assert.equal(p.refund("alice"), 0);
});

test("cancel opens refunds, blocks release, and only the owner can cancel", () => {
  const p = pot();
  p.contribute("alice", 600);
  assert.throws(() => p.cancel(false), /Access Denied/);
  p.cancel(true);
  assert.equal(p.status, STATUS_CANCELLED);
  assert.throws(() => p.release(), /pot is not open/);
  assert.equal(p.refund("alice"), 600);
});

test("a funded pot cannot be cancelled", () => {
  const p = pot();
  p.contribute("alice", 1000);
  assert.throws(() => p.cancel(true), /goal already reached, cannot cancel/);
});

test("creation rejects a past deadline, a zero goal, and an empty title", () => {
  assert.throws(() => pot({ deadlineEpoch: 10 }), /deadline must be in the future/);
  assert.throws(() => pot({ goal: 0 }), /goal must be more than zero/);
  assert.throws(() => pot({ title: "" }), /title must be 1 to 140 bytes/);
});

test("topping up keeps one record", () => {
  const p = pot();
  p.contribute("alice", 200);
  p.contribute("alice", 150);
  assert.equal(p.totalRaised, 350);
  assert.equal(p.contributorCount, 1);
});

test("a second release is rejected", () => {
  const p = pot();
  p.contribute("alice", 1000);
  p.release();
  assert.throws(() => p.release(), /pot is not open/);
});
