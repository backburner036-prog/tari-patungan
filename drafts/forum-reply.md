# DRAFT — Forum reply for the November Build Contest thread
<!-- DO NOT POST YET. Fill in the [BRACKETS] first. Thread: https://community.tari.com/t/november-build-contest-thread-mvp/520 -->

## Patungan — group-buy escrow on Tari Ootle

**Code (MIT):** https://github.com/backburner036-prog/tari-patungan

**MVP app (walletless demo, no wallet needed):** https://backburner036-prog.github.io/tari-patungan/

**Tari payment address:** [ALAMAT TARI IDR — ISI SEBELUM SUBMIT]

**Announcement:** [LINK POSTINGAN PUBLIK — Reddit r/tari / Medium / Bluesky / YouTube]

**What it is**

Indonesians run a *patungan* — a group buy — for almost everything: bulk
groceries, a qurban animal, a class trip, an office gift. Today the money moves
through chat and manual bank transfers, and one person, the organizer, holds it
all. If they disappear, change their mind, or "borrow" it for a week, everyone
else just loses.

Patungan moves the trust into the template. The organizer opens a pot with a
title, a goal, a deadline (epoch), and the seller's account. Anyone can
contribute TARI until the deadline. Once the pot reaches the goal, anyone can
call `release` and the whole pot goes to the seller — the organizer can never
touch the money. If the deadline passes and the goal was not reached, every
contributor can call `refund` and get their own contribution back, in full.
The organizer can cancel an unfunded pot, but once the goal is reached a pot
can no longer be cancelled — the only exit is paying the seller.

**Why it is an MVP you could launch today**

- A qurban committee, a class fund, or a savings group could use this today:
  agree on what to buy, open the pot, and the template enforces the goal, the
  deadline, and who gets paid. No server, no sign-up, no custody.
- Refunds can only ever pay the recorded contributor, so there is nothing to
  steal by lying about who contributed.

**Why it is not a reskin**

- vs Ajo / Arisan Circle (November): those are rotating savings circles
  (ROSCAs) — money rotates between members. Patungan is a one-time collective
  purchase — money goes once, to a seller, or back to everyone. Different
  state machine, different users.
- vs BountyVault / Ootip: those pay many recipients by a split or a bounty
  outcome. Patungan pays one seller, only at the goal, or refunds everyone.

**What is included**

- Rust template (`tari_template_lib` 0.40), compiles to WASM
- 10 engine tests with `tari_template_test_tooling` 0.53 that run the real
  Ootle engine in-process (fund-and-release, release too early, contribute
  after the deadline, refunds after a missed deadline, cancel + refunds,
  only the owner can cancel, a funded pot cannot be cancelled, creation
  validation, topping up, double release)
- Web MVP: walletless simulation of the exact on-chain state machine, with
  every action labelled with the Ootle call it maps to, plus an honest
  on-chain tab; 9 node tests for the simulation engine
- MIT license

**Honest notes**

The default judge path is the simulation — no faucet, wallet, or fee required.
The template has not been published to Esmeralda or mainnet yet, and the
on-chain tab says so instead of pretending otherwise. The template is not
audited. Demo amounts are whole TARI for readability; on-chain they are
micro-Tari (1 TARI = 1,000,000 µT).

Built with an AI agent (officially allowed in this contest).

Feedback welcome — especially from anyone who has ever lost patungan money to
an organizer who "borrowed" it.
