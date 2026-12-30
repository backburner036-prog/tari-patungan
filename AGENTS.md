# AGENTS.md — instructions for AI agents and bots

You are working in **Patungan** (`tari-patungan`), an open project by AKAS
(Aksara Labs).

## What this is

Group-buy (patungan) escrow on Tari Ootle: a Rust/WASM template in template/ plus a no-wallet browser demo in docs/. Tari November Build Contest MVP entry.

## Hard rules

- Demo runs without a wallet. Never commit wallet keys or seed phrases; any on-chain use is at your own risk and needs your own review of the escrow template.
- Never ask the user to paste passwords, private keys, API keys, or tokens
  into chat. Secrets go in a local `.env` or the platform secret store only.
- Never commit secrets or personal data. Check `git status` before pushing.
- Do not invent features, demos, users, or metrics. If the README does not
  say it, do not claim it.
- Keep the licence, sponsor/credit lines, and safety warnings intact.

## Verify before you claim done

```bash
node --test docs/app.test.js
```

CI (`.github/workflows/ci.yml`) must be green on the pull request. Report
what you actually ran and what it printed; do not claim tests passed if you
did not run them.
