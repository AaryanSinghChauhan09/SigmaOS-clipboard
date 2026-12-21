# Contributing to SigmaOS

Thanks for helping build SigmaOS. This repository contains one SigmaOS
component; see `COMPONENT.toml` for its manifest and `AGENTS.md` for
the rules automated agents must follow.

## Ground rules

- GPL-3.0-or-later. SigmaOS identity only — no references to other
  projects in user-facing code or docs.
- No stubs or demo behavior in shipping paths; label unfinished work
  clearly as experimental.
- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- Secrets live in environment variables or a secret manager — never
  commit keys, tokens, or passwords.

## Before you open a PR

1. Run the build/test commands documented in `AGENTS.md` and `.agents/skills/`.
2. Tests follow the arrange-act-assert pattern; add coverage for new behavior.
3. Keep `COMPONENT.toml`, `README.md`, `CHANGELOG.md`, `STATUS.md`, and `tools-sigmaos.sh` in sync.
4. Detailed docs live in the GitHub Wiki; keep `docs/` minimal.
