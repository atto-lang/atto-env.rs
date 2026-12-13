# atto-env.rs

Candidate Rust component for `atto env`: read-only inspection of Atto developer-tool configuration. Distinct from [atto-venv.rs](https://github.com/atto-lang/atto-venv.rs), which owns virtual environment lifecycle. This component does not activate, create, install or modify virtual environments.

The current [CLI spec](https://github.com/atto-lang/atto-cli-spec.md/blob/main/spec/commands-v1.md) still associates env with the virtual environment component, whose existing binary is named atto-env. Do not install both binaries into the same prefix or replace the existing launcher route. Separate command ownership, legacy compatibility and launcher-mediated qualification require coordinated changes before registration.

## Candidate interface

    atto-env list
    atto-env list --json
    atto-env get ATTO_COMPILER
    atto-env get ATTO_COMPILER --json
    atto-env --help
    atto-env --version

The initial allowlist covers ATTO_COMPILER, ATTO_COVERAGE_CLI, ATTO_DEBUGGER_CLI, ATTO_INDEX_CLI and ATTO_TOPOLOGY_CLI, all documented launcher settings. list reports presence only (including empty values); get returns one explicitly selected UTF-8 value. Other names, including token settings, are rejected. Human value output rejects Unicode control characters without echoing the value; use JSON for such values and machine consumption. JSON get reports present=true with value on success or present=false without value on absence. JSON schema_version is 1. No dotenv loading, project writes, global environment mutations or subprocess invocation. A private temporary directory supplies the embedded parser contract. Non-UTF-8 operands or values are rejected rather than silently transformed. Exit 0 success, 1 absent requested setting, 2 malformed invocation or operational failure; diagnostics on stderr.

## Layout and verification

Root virtual workspace, cli/Cargo.toml, cli/src/main.rs and .atto.cli.toml implement the candidate v1 layout and package descriptor. Uses bundled flags2env from the canonical upstream Git repository at an exact revision. The direct process tests are not yet executed. CI resolves a candidate Cargo.lock, then runs offline locked tests/build/install on three hosts. Commit a reviewed lock before release; the first candidate is not reproducibly qualified across dependency resolutions. Direct/launcher parity, full CLI spec reconciliation, release catalog admission and formal evidence remain pending. No backend guest verification claimed.

Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang environment configuration CLI.

### Responsibilities

Inspect, configure and validate environment variables and process configuration.

### Command-line interface

Target launcher interface:

```bash
atto env --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-env.rs |
| Language | Rust |
| Category | environment |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, environment |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
