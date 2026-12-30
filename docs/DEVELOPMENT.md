# Development — tari-patungan

Patungan — group-buy escrow on Tari Ootle (Tari November Build Contest: MVP)

## Repository layout

Top-level entries in this repository:

- `.github`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CODE_OF_CONDUCT.md`
- `CONTRIBUTING.md`
- `FAQ.md`
- `LICENSE`
- `README.md`
- `SECURITY.md`
- `docs`
- `drafts`
- `template`
- `tests`

## Stack

- Python sources present
- Static HTML entry point present

## Checks

CI runs the following commands (taken from the workflow files in this repo):

```bash
python3 tests/smoke.py
```

Run the same checks locally before pushing. A pull request should only be merged when CI is green.

## Documentation

- [README](../README.md)
- [Architecture](ARCHITECTURE.md)
- [FAQ](../FAQ.md)
- [Agent guide](../AGENTS.md)
- [Changelog](../CHANGELOG.md)

## Safety

- Never commit secrets, tokens, private keys, or `.env` files.
- Keep changes small and describe how they were verified in the pull request.
