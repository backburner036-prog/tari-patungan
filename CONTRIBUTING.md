# Contributing to Patungan

Thanks for looking. This is a small open project by AKAS (Aksara Labs).

## Ground rules

- Read `README.md` first; it is the source of truth for what this project is.
- Demo runs without a wallet. Never commit wallet keys or seed phrases; any on-chain use is at your own risk and needs your own review of the escrow template.
- Never commit secrets, tokens, keys, `.env` files, or personal data.
- Keep changes small and explain why in the pull request description.

## Before you open a pull request

Run the project check and make sure it passes:

```bash
node --test docs/app.test.js
```

CI runs the same smoke/test path on every pull request. A red CI means the
change is not ready to merge yet.
