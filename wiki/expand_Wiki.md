# SigmaOS-expand Component Wiki

Convert tabs to spaces with configurable tab stops (GNU expand-compatible)

## Overview

SigmaOS-expand is a SigmaOS component. **Language:** rust · **Tier:** 2 · **Stability:** beta

**Provides:** `expand`, `tab-expansion`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** Faithful port of GNU expand.c/expand-common.c: tab-stop engine (lists, /extend, +increment), getopt permutation, multi-error tab-spec diagnostics, quotef filename quoting, per-file error continuation, write-error handling. 16 integration tests; 300-case differential fuzz vs GNU expand 9.4: 0 diffs; option/error surface byte-identical

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Stream inputs incrementally to bound memory on huge files

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
