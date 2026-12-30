# Patungan — group-buy escrow on Tari Ootle

[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue.svg)](LICENSE)

**Docs:** [FAQ](FAQ.md) · [AGENTS.md](AGENTS.md) · [CHANGELOG](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

> **Tari November Build Contest entry (theme: MVP).**
> Demo (no wallet): https://backburner036-prog.github.io/tari-patungan/
> Template: `template/` (Rust → WASM) · Tests: `template/tests/patungan.rs`

Indonesians run a *patungan* — a group buy — for almost everything: bulk
groceries, a qurban animal, a class trip, an office gift. Today the money moves
through chat and manual bank transfers, and one person, the organizer, holds it
all. If they disappear, change their mind, or "borrow" it for a week, everyone
else just loses.

Patungan moves the trust into the template:

- The organizer opens a pot with a title, a goal amount, a deadline (epoch),
  and the seller's account. Anyone can contribute TARI until the deadline.
- Once the pot reaches the goal, anyone can call `release` and the whole pot
  goes to the seller. **The organizer can never touch the money.**
- If the deadline passes and the goal was not reached, every contributor can
  call `refund` and get their own contribution back, in full.
- The organizer can `cancel` an unfunded pot (refunds open immediately), but
  once the goal is reached a pot can no longer be cancelled — the only exit is
  paying the seller.

## Why it is an MVP, not a toy

A savings group, a qurban committee, or a class could use this today: agree on
what to buy, open the pot, and the template enforces the goal, the deadline,
and who gets paid. No server, no sign-up, no custody.

It is deliberately different from the other November entries: Ajo and Arisan
Circle are rotating savings circles (ROSCAs) — money rotates between members.
Patungan is a one-time collective purchase — money goes once, to a seller, or
back to everyone. Different state machine, different users.

## How it works

```
new(organizer, seller, title, goal, deadline_epoch)
  contribute(contributor, bucket)   # open pots only, until the deadline epoch
  release()                         # anyone; only when vault >= goal
  cancel()                          # owner only; only while unfunded
  refund(account)                   # after a cancel, or after a missed deadline
  info()                            # (title, organizer, seller, goal, raised,
                                    #  deadline, contributor count, status)
```

Refunds can only ever pay the recorded contributor: `refund(account)` deposits
into `account`, so passing someone else's address pays them, not you. A second
refund for the same account returns zero.

## Layout

```
template/           Rust Ootle template (tari_template_lib 0.40)
  src/lib.rs        the template
  tests/patungan.rs 10 engine tests against the real Ootle engine
docs/               static web demo (walletless simulation + honest on-chain tab)
  index.html        the demo
  sim.js            simulation engine — same rules as the template
  app.js            demo UI
  app.test.js       9 node tests for the simulation engine
  config.js         on-chain config (template address: not published yet)
drafts/             submission drafts (forum reply, announcement, Council question)
```

## Build and test

```sh
rustup target add wasm32-unknown-unknown

cd template
cargo test                                        # 10 engine tests
cargo build --release --target wasm32-unknown-unknown
# binary: target/wasm32-unknown-unknown/release/patungan.wasm
# (131,473 bytes, sha256 03ae76b5af461b7cccb0574d7e9ea35aaa476e856b394ab8283e5e8b9eca6987)

cd ../docs
node --test app.test.js                           # 9 simulation tests
python3 -m http.server 8000                       # open http://localhost:8000
```

## Publish (a human step — you sign; this repo does not)

Build the WASM above, then publish it from the Tari wallet web UI (Sapient or
Tari Universe) on Esmeralda, then mainnet. A ~72 KiB binary costs about
0.61 TARI to publish. Paste the resulting `template_…` address into
`docs/config.js`. Never put a key, a seed, or a payment address in this
repository.

## Honest notes

- The default judge path is the **simulation** — no faucet, wallet, or fee
  required. The template has not been published to Esmeralda or mainnet yet,
  and the on-chain tab says so instead of pretending otherwise.
- The template is not audited. Amounts in the demo are whole TARI for
  readability; on-chain they are micro-Tari (1 TARI = 1,000,000 µT).
- Built with an AI agent — officially allowed in this contest ("Development
  using agents is fine." — Fox, Tari Council).

## License

MIT. See [LICENSE](LICENSE).

Docs: [Architecture](docs/ARCHITECTURE.md) · [FAQ](FAQ.md) · [AGENTS.md](AGENTS.md) · [CHANGELOG](CHANGELOG.md)

**Docs:** [Development guide](docs/DEVELOPMENT.md)

**Docs:** [Troubleshooting](docs/TROUBLESHOOTING.md)
