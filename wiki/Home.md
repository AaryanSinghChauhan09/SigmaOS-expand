# SigmaOS-expand

Convert tabs to spaces with configurable tab stops (GNU expand-compatible)

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `expand`, `sigmaos-expand`, `tab-expansion`
- **Depends on:** none declared
- **Test evidence:** `Faithful port of GNU expand.c/expand-common.c: tab-stop engine (lists, /extend, +increment), getopt permutation, multi-error tab-spec diagnostics, quotef filename quoting, per-file error continuation, write-error handling. 16 integration tests; 300-case differential fuzz vs GNU expand 9.4: 0 diffs; option/error surface byte-identical`
- **Next milestone:** Stream inputs incrementally to bound memory on huge files

## Overview

Convert tabs in each FILE to spaces, writing to standard output
(expand(1)-compatible).

- **Category:** system
- **Engine:** expand
- **Tier:** 2
- **Language:** Rust
- **Provides:** `expand`, `tab-expansion`

## Usage

```sh
expand [OPTION]... [FILE]...
```

Options:

- `-i, --initial` — do not convert tabs after non blanks
- `-t, --tabs=N` — have tabs N characters apart, not 8
- `-t, --tabs=LIST` — comma separated list of tab positions; the last
  position may be prefixed with `/` (tab size after the last stop) or
  `+` (increment aligned to the last stop)
- `--help`, `--version`

With no FILE, or when FILE is `-`, read standard input. Options may
appear after operands (getopt permutation). Output and diagnostics are
byte-identical to the reference implementation where applicable.

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Contract

This component declares its interface in `COMPONENT.toml`:

- `provides` — capabilities other components may depend on
- `depends_on` — component names this component requires

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## What's next

- Declared next milestone: Stream inputs incrementally to bound memory on huge files
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-expand)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
