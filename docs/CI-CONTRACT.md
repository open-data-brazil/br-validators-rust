# CI Contract — `main` must stay green

> **Rule:** nothing reaches `main` unless every required CI job is green.
> Prefer PRs from branches; never push with a red CI.

## Required checks

| Check (workflow job) | Workflow | Local equivalent |
|----------------------|----------|------------------|
| `lint` | `.github/workflows/ci.yml` | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo doc --workspace --no-deps --all-features` |
| `test (ubuntu-latest)` / `test (macos-latest)` / `test (windows-latest)` | `.github/workflows/ci.yml` | `cargo test --workspace --all-features` + `cargo test -p br-validators --no-default-features` |
| `coverage` | `.github/workflows/ci.yml` | `cargo llvm-cov -p br-validators --all-features --summary-only --fail-under-lines 85` |
| `bench` | `.github/workflows/ci.yml` | `cargo bench -p br-validators --bench validators --all-features -- --test` |
| `msrv` | `.github/workflows/ci.yml` | `cargo check -p br-validators --all-features` on Rust 1.88 |
| `deny` | `.github/workflows/ci.yml` | `cargo deny check` |
| `semver` (PR only) | `.github/workflows/ci.yml` | `cargo semver-checks` against base SHA |

Datasets are also guarded by the monthly manual-source workflow
(`.github/workflows/data-refresh-manual.yml`) and the weekly parity workflow
(`.github/workflows/parity.yml`).

## Mandatory local gate before pushing to `main`

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p br-validators --no-default-features
```

Install the local hook once:

```bash
git config core.hooksPath .githooks
```

`.githooks/pre-push` runs the canonical verification commands when a push targets
`refs/heads/main` (skip only in an emergency with `SKIP_CI_CONTRACT=1`).

## Why this exists

A playground URL-state regression once passed `test` on the TypeScript project while
`E2E / playground smoke` failed on `main`; the TypeScript repository now requires
`test`, `docs` and `playground smoke` and documents its contract in `docs/CI-CONTRACT.md`.
This file keeps the Rust port's required checks and local gate explicit too.

## Ownership

- Maintainers keep `main` branch protection aligned with the table above.
- Any new required CI job must be added here and to branch protection in the same PR.
