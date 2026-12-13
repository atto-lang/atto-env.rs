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
