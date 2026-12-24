# SigmaOS-clipboard — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `Scaffold`

## 1. Current Working Status

- **Description:** Clipboard manager for SigmaOS — get/set/history/watch over the system clipboard with persistent capped history
- **Category / Domain:** `system` (CLI Utilities, Coreutils, Developer Tools & Libraries)
- **Primary Language:** `Rust` · **Source Files:** 1 (55 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** None declared
- **Depends On:** SigmaOS-system

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-clipboard-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Primary-selection support, image clipboard, picker TUI, wl-paste-event-driven watch instead of polling
- **Test evidence:** 7 AAA unit tests (history record/dedupe/order/cap, JSON roundtrip, corrupt-load, usage coverage); cargo clippy -D warnings clean; fmt clean; smoke-tested get/set on X11
- Declared next milestone: Primary-selection support, image clipboard, picker TUI, wl-paste-event-driven watch instead of polling
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
