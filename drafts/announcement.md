# DRAFT — Public announcement post (Reddit r/tari)
<!-- DO NOT POST YET. Post from a Reddit throwaway if preferred — Fox confirmed
throwaways are accepted in r/tari. Adapt freely for Medium / Bluesky / YouTube.
X does NOT count for this month's contest. -->

**Title:** Patungan — group-buy escrow on Tari Ootle (November Build Contest: MVP)

Hi r/tari — I built **Patungan** for the November Build Contest.

In Indonesia we run a *patungan* (group buy) for everything: bulk groceries, a
qurban animal, a class trip. Today the money moves through chat and manual
transfers, and one person holds it all. Patungan moves the trust on-chain: the
pot only pays the seller once the goal is reached, or refunds everyone if the
deadline passes. The organizer can never touch the money.

- Demo (no wallet, runs in your browser): https://backburner036-prog.github.io/tari-patungan/
- Code (MIT): https://github.com/backburner036-prog/tari-patungan
- Contest thread: https://community.tari.com/t/november-build-contest-thread-mvp/520

The template is Rust → WASM with 10 engine tests against the real Ootle
engine. The demo is a walletless simulation of the exact same state machine.
Built with an AI agent (officially allowed in this contest).

Try it: open the demo, pick Alice, contribute 600, switch to Bob, contribute
400 — then hit Release and watch the seller get paid. Or let the deadline pass
and refund everyone. Feedback welcome!
