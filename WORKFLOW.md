# Workflow

How Leash is built, reviewed, and released. Update this file when the process changes.

## Principles

1. Correctness before features. A smaller system that is verified beats a larger one that is claimed.
2. Every change is small, reviewable, and tested.
3. Docs are part of the change, not a follow-up.
4. Anything not verified from primary documentation is a risk, and is recorded as one.
5. Honest status. The README status table reflects reality at every commit.

## Branching

Trunk-based. `main` is always green and deployable to testnet. Work happens on short-lived branches named `type/short-description` (for example `feat/fixed-window-budget`) and merges by squash or rebase so history stays linear and readable.

## Commits

Conventional Commits, one logical change per commit.

```
type(scope): imperative summary under 72 characters

Optional body explaining why, not what. Wrap at 72 characters.
```

Types: `feat`, `fix`, `test`, `docs`, `refactor`, `perf`, `build`, `ci`, `chore`.
Scopes: `policy`, `oracle`, `sdk`, `cli`, `mcp`, `radar`, `demo`, `docs`, `repo`.

Rules:
- Each commit builds and passes tests on its own.
- Tests land with the code they test, in the same commit.
- No commit trailers that attribute authorship to tools or assistants. No `Co-authored-by` lines. The commit author is the person who owns the work.
- No "WIP", "fix", "update", or "misc" commits on `main`.
- A `commit-msg` hook rejects forbidden trailers and non-conforming subjects.

## Phases and exit criteria

Dates are targets for the hackathon window (deadline Dec 29, 21:00 UTC+1).

| Phase | Target | Output | Exit criteria |
|---|---|---|---|
| 0. Verify and design | Dec 16-17 | ADRs resolving every VERIFY item; tooling and CI skeleton | Each VERIFY item closed with cited docs; contract interface frozen; CI green on an empty build |
| 1. Policy core | Dec 17-20 | Policy contract: install, caps, allowlist, fixed-window budget, revoke | All branches unit-tested; every error code reachable in a test; builds reproducibly |
| 2. Safety layer | Dec 20-22 | Oracle guard, price-jump, velocity; fuzz and property tests; first testnet deploy | Invariants hold under fuzzing; contract ID recorded in README |
| 3. SDK and demo | Dec 22-24 | SDK, pre-flight engine, three demo scenarios on testnet | `pnpm demo` passes from a clean clone; tx hashes recorded |
| 4. Radar | Dec 24-26 | Indexer, API, dashboard, owner console | Idempotent restart verified; denials labeled by source |
| 5. Surface and hardening | Dec 26-27 | CLI plugin or MCP server (one, if time allows); threat-model pass; dependency audit | No open high-severity items; docs match behavior |
| 6. Release | Dec 28 | Tagged release, final README, clean-clone verification, submission | Fresh machine run succeeds using only the README |

If a phase slips, cut scope from the later phases, never from tests or docs. The CLI and MCP work is the first thing to drop.

## Definition of done

A change is done when:
- It builds and all tests pass locally and in CI.
- New behavior has tests, including failure paths.
- Lints and formatting pass with warnings denied.
- Docs and the README status table are updated if behavior changed.
- Any assumption about an external API is backed by a cited source in an ADR or code comment.
- The diff contains no dead code, debug output, stray TODOs without an issue, or secrets.

## Quality gates (CI)

- Rust: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, reproducible WASM build check.
- TypeScript: strict type-check, lint, unit tests, dependency audit.
- Dependency policy: `cargo deny check` (advisories, licenses) is configured in `deny.toml`. CI installs `cargo-deny`; when running manually, save output to `docs/evidence/cargo-deny.log`.
- Fuzz/property: deterministic differential property tests run in `cargo test`. A 60-second libFuzzer smoke (`cd fuzz && cargo +nightly fuzz run amount_to_usd -- -max_total_time=60`) is a manual pre-release check when `cargo-fuzz`/nightly are available; save output to `docs/evidence/fuzz-smoke.log`. Local run on 2026-12-29: `cargo-fuzz` not installed (`cargo +nightly fuzz --version` unavailable), so no smoke run was performed.
- Docs link check.

## Decision records

Any decision with real alternatives gets an ADR in `docs/adr/NNNN-title.md`: context, options considered, decision, consequences, sources. VERIFY items from the architecture are closed this way.

## Secrets and keys

No secrets in the repository, history, logs, or test fixtures. `.env.example` lists variable names only. Testnet keys are generated locally. Mainnet keys never touch development machines used with agents; deployment uses a hardware-backed or otherwise protected signer.

## Mainnet readiness gates

All must be met before a mainnet deployment is announced as more than an experimental canary:

1. Full test and fuzz suite green; no open high-severity issues.
2. Threat model reviewed and residual risks published.
3. Reproducible build verified and published to Stellar Registry.
4. External review or audit completed, or an explicit, documented decision to ship as capped beta without one.
5. Canary configuration: small value limits enforced by the deployment itself, owner-only, documented.
6. Monitoring and an incident procedure (how to pause, revoke, and communicate) written and rehearsed on testnet.
7. `SECURITY.md` with a working disclosure contact.

A mainnet canary before the hackathon deadline is optional and only if every gate except a completed audit is met, with the beta label and the caps in place.

## Releases

Semantic versioning. Tags are created from `main` after Phase gates pass. Release notes list behavior changes, error code changes, and deployment IDs.
