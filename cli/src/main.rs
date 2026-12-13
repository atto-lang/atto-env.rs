use flags2env::BundledFlags2Env;
use serde_json::json;
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

const CONTRACT: &str = include_str!("../.cli-flags.toml");
const HELP: &str = "Usage: atto-env list [--json]\n       atto-env get NAME [--json]\n       atto-env --help | --version\n\nRead-only inspection of recognized Atto configuration.\nNo virtual environment operations. list never prints values.\n";

// Deliberately bounded inventory, not a dump of process secrets.
const NAMES: &[&str] = &[
    "ATTO_COMPILER",
    "ATTO_COVERAGE_CLI",
    "ATTO_DEBUGGER_CLI",
    "ATTO_INDEX_CLI",
    "ATTO_TOPOLOGY_CLI",
];

fn human_value(value: &str) -> Result<&str, &'static str> {
    if value.chars().any(char::is_control) {
        return Err("setting contains control characters; use --json");
    }
    Ok(value)
}

fn run() -> Result<u8, &'static str> {
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "non-UTF-8 argument"))
        .collect::<Result<_, _>>()?;
    let mut out = io::stdout().lock();
    if args.is_empty() || args == ["--help"] || args == ["-h"] {
        out.write_all(HELP.as_bytes()).map_err(|_| "stdout write failed")?;
        return Ok(0);
    }
    if args == ["--version"] {
        writeln!(out, "atto-env {}", env!("CARGO_PKG_VERSION"))
            .map_err(|_| "stdout write failed")?;
        return Ok(0);
    }
    // The public grammar is intentionally narrow. Reject upstream parser
    // meta-options, repeated options, and unknown operands before parsing.
    let (command, name, json_flag) = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["list"] => ("list", None, false),
        ["list", "--json"] => ("list", None, true),
        ["get", name] if NAMES.contains(name) => ("get", Some(*name), false),
        ["get", name, "--json"] if NAMES.contains(name) => ("get", Some(*name), true),
        ["list", "--help"] | ["get", "--help"] => {
            out.write_all(HELP.as_bytes()).map_err(|_| "stdout write failed")?;
            return Ok(0);
        }
        _ => return Err("invalid command, option, or setting name; see --help"),
    };

    // Bundle the trusted schema; never discover configuration in the caller's
    // working directory. A private temporary directory owns the contract.
    let dir = tempfile::tempdir().map_err(|_| "cannot create parser directory")?;
    let path = dir.path().join(".cli-flags.toml");
    std::fs::write(&path, CONTRACT).map_err(|_| "cannot write parser contract")?;
    let path = path.to_str().ok_or("non-UTF-8 parser path")?;
    let parser = BundledFlags2Env::new();
    parser.audit_config(path).map_err(|_| "invalid embedded parser contract")?;
    let mut argv = vec!["atto-env".to_owned()];
    argv.extend(args.iter().cloned());
    let parsed = parser.parse_structured(&argv, Some(path))
        .map_err(|_| "argument parser failed")?;
    if !parsed.errors.is_empty() || !parsed.unknown_options.is_empty()
        || parsed.command != command
        || parsed.extras.iter().map(String::as_str).collect::<Vec<_>>() != name.into_iter().collect::<Vec<_>>()
    {
        return Err("argument parser rejected invocation");
    }
    // Only argv-provided flags select the output mode, never ambient values.
    let structured = parsed.provided_flags.get("ATTO_ENV_JSON").map(String::as_str) == Some("true");
    if structured != json_flag {
        return Err("argument parser disagrees with output option");
    }

    if let Some(name) = name {
        match env::var(name) {
            Ok(value) => {
                if structured {
                    writeln!(out, "{}", json!({"schema_version": 1, "name": name, "present": true, "value": value}))
                } else {
                    writeln!(out, "{}", human_value(&value)?)
                }.map_err(|_| "stdout write failed")?;
            }
            Err(env::VarError::NotPresent) => {
                if structured {
                    writeln!(out, "{}", json!({"schema_version": 1, "name": name, "present": false}))
                        .map_err(|_| "stdout write failed")?;
                } else {
                    eprintln!("atto-env: setting is not present");
                }
                return Ok(1);
            }
            Err(env::VarError::NotUnicode(_)) => return Err("setting is not UTF-8"),
        }
    } else if structured {
        let entries: Vec<_> = NAMES.iter().map(|name| {
            json!({"name": name, "present": env::var_os(name).is_some()})
        }).collect();
        writeln!(out, "{}", json!({"schema_version": 1, "settings": entries}))
            .map_err(|_| "stdout write failed")?;
    } else {
        for name in NAMES {
            let status = if env::var_os(name).is_some() { "set" } else { "unset" };
            writeln!(out, "{name}\t{status}").map_err(|_| "stdout write failed")?;
        }
    }
    Ok(0)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("atto-env: {message}");
            ExitCode::from(2)
        }
    }
}
