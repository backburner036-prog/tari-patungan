# Architecture — tari-patungan

**Docs:** [FAQ](FAQ.md) · [AGENTS.md](AGENTS.md) · [CHANGELOG](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

## Layout

Top-level entries: `.github`, `.gitignore`, `AGENTS.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `FAQ.md`, `LICENSE`, `README.md`, `SECURITY.md`, `docs`, `drafts`, `template`.

Key files:

- `AGENTS.md`
- `CHANGELOG.md`
- `CODE_OF_CONDUCT.md`
- `CONTRIBUTING.md`
- `FAQ.md`
- `README.md`
- `SECURITY.md`
- `docs/app.js`
- `docs/app.test.js`
- `docs/config.js`
- `docs/index.html`
- `docs/package.json`
- `docs/sim.js`
- `drafts/announcement.md`
- `drafts/council-question.md`
- `drafts/forum-reply.md`

## Notes for contributors

- Keep changes small and covered by the existing CI smoke/test workflow.
- Never commit secrets, tokens, or personal data; use environment variables.
- Update `CHANGELOG.md` and the README Docs links when behaviour or layout changes.
- See `AGENTS.md` for agent-specific guardrails and `FAQ.md` for common questions.
