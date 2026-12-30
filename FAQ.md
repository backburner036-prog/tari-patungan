# Patungan — FAQ

## What is this?

Group-buy (patungan) escrow on Tari Ootle: a Rust/WASM template in template/ plus a no-wallet browser demo in docs/. Tari November Build Contest MVP entry.

## Who made it?

AKAS (Aksara Labs). See the README for the full story and credits.

## How do I check it works?

Run the project check from the repository root:

```bash
node --test docs/app.test.js
```

CI runs the same path on every pull request.

## Is it safe to use with real money / real data?

Demo runs without a wallet. Never commit wallet keys or seed phrases; any on-chain use is at your own risk and needs your own review of the escrow template.

## Can I copy or modify it?

Check the `LICENSE` file in this repository; it states the terms. Keep the
copyright and licence notices when you reuse the code.

## Where do I report a bug or ask for a feature?

Open a GitHub issue using the templates in `.github/ISSUE_TEMPLATE/`.
Never paste secrets or personal data into an issue.
