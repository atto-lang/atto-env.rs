# atto-env.rs

Standalone Rust component for `atto env` (environment inspection), distinct from [`atto-venv.rs`](https://github.com/atto-lang/atto-venv.rs), which owns virtual environment lifecycle.

The current [CLI specification](https://github.com/atto-lang/atto-cli-spec.md/blob/main/spec/commands-v1.md) still associates `env` with the virtual-environment component. This repository establishes a separate candidate as requested by the owner; do not replace the existing legacy `atto-env` executable or register a managed release until the naming and compatibility migration is qualified. Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).

Initial bootstrap; no executable or release qualification is asserted by this commit.
