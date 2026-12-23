# SigmaOS-expand — Current Working & Connection Status

## Component

- **Name:** SigmaOS-expand
- **Description:** Convert tabs to spaces with configurable tab stops (GNU expand-compatible)
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; where the component mirrors a standard Unix tool, output is verified byte-identical against the reference implementation.

## Contract

- Provides:  `expand`, `tab-expansion`
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-expand` converts tabs used by Debian-track text/formatting flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-expand`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] expand output byte-identical to Debian `coreutils` expand on trixie (tab stops, -i/-t, exit codes).

## Maintenance & R&D (Debian-like stability)

- Track Debian `coreutils` stable releases and backport safe tab-expansion semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every expand flag vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run expand tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible expand output for deterministic text-formatting fixtures.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Stream inputs incrementally to bound memory on huge files
- **Test evidence:** Faithful port of GNU expand.c/expand-common.c: tab-stop engine (lists, /extend, +increment), getopt permutation, multi-error tab-spec diagnostics, quotef filename quoting, per-file error continuation, write-error handling. 16 integration tests; 300-case differential fuzz vs GNU expand 9.4: 0 diffs; option/error surface byte-identical
- Declared next milestone: Stream inputs incrementally to bound memory on huge files
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
