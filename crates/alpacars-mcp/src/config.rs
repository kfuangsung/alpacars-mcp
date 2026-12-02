//! Startup configuration from environment variables and command-line flags.

use alpacars_mcp_core::{params::StockFeed, Environment, ServerOptions};

pub const ENV_KEY: &str = "APCA_API_KEY_ID";
pub const ENV_SECRET: &str = "APCA_API_SECRET_KEY";
pub const ENV_LIVE: &str = "ALPACARS_MCP_LIVE";
pub const ENV_READ_ONLY: &str = "ALPACARS_MCP_READ_ONLY";
pub const ENV_DATA_FEED: &str = "ALPACARS_MCP_DATA_FEED";

pub const USAGE: &str = "\
alpacars-mcp: Model Context Protocol server for Alpaca Markets (stdio)

USAGE:
    alpacars-mcp [--read-only] [--live]

FLAGS:
    --read-only    Hide every tool that places, changes or cancels orders or closes positions
    --live         Trade against the LIVE account instead of paper (real money)
    -h, --help     Print this help
    -V, --version  Print the version

ENVIRONMENT:
    APCA_API_KEY_ID          Alpaca API key ID (required)
    APCA_API_SECRET_KEY      Alpaca API secret key (required)
    ALPACARS_MCP_LIVE        true to trade live (same as --live)
    ALPACARS_MCP_READ_ONLY   true for read-only mode (same as --read-only)
    ALPACARS_MCP_DATA_FEED   Default stock feed: iex (default), sip, delayed_sip, boats, overnight
    RUST_LOG                 Log filter for stderr, e.g. debug

DISCLAIMER:
    Unofficial; not affiliated with or endorsed by Alpaca. Not financial advice.
    Provided as is, without warranty. With trading enabled, an AI client can place,
    change and cancel orders on your account, and you are responsible for every one.
    Trading involves risk of loss. Start with paper keys and --read-only.";

#[derive(Debug, Clone)]
pub struct Config {
    pub key: String,
    pub secret: String,
    pub options: ServerOptions,
}

/// What the command line asked for.
#[derive(Debug)]
pub enum Command {
    Run(Config),
    Help,
    Version,
}

impl Config {
    /// Reads flags from `args` (without the program name) and settings from `env`.
    /// A flag can only turn a setting on: `--live` or `ALPACARS_MCP_LIVE=true` selects live.
    pub fn parse<I, F>(args: I, env: F) -> Result<Command, String>
    where
        I: IntoIterator<Item = String>,
        F: Fn(&str) -> Option<String>,
    {
        let mut live = false;
        let mut read_only = false;
        for arg in args {
            match arg.as_str() {
                "--live" => live = true,
                "--read-only" => read_only = true,
                "-h" | "--help" => return Ok(Command::Help),
                "-V" | "--version" => return Ok(Command::Version),
                other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
            }
        }
        live |= flag(&env, ENV_LIVE)?;
        read_only |= flag(&env, ENV_READ_ONLY)?;

        let default_stock_feed = match env(ENV_DATA_FEED).filter(|s| !s.trim().is_empty()) {
            None => StockFeed::Iex,
            Some(s) => serde_json::from_value(serde_json::Value::String(s.trim().to_lowercase()))
                .map_err(|_| {
                format!(
                    "{ENV_DATA_FEED}=`{s}` is not one of iex, sip, delayed_sip, boats, overnight"
                )
            })?,
        };

        let required = |name: &str| {
            env(name).filter(|v| !v.trim().is_empty()).ok_or_else(|| {
                format!(
                    "{name} is not set. Set {ENV_KEY} and {ENV_SECRET} to your Alpaca API keys."
                )
            })
        };

        Ok(Command::Run(Config {
            key: required(ENV_KEY)?,
            secret: required(ENV_SECRET)?,
            options: ServerOptions {
                environment: if live {
                    Environment::Live
                } else {
                    Environment::Paper
                },
                read_only,
                default_stock_feed,
            },
        }))
    }
}

fn flag(env: &impl Fn(&str) -> Option<String>, name: &str) -> Result<bool, String> {
    match env(name).map(|v| v.trim().to_ascii_lowercase()) {
        None => Ok(false),
        Some(v) => match v.as_str() {
            "" | "0" | "false" | "no" | "off" => Ok(false),
            "1" | "true" | "yes" | "on" => Ok(true),
            _ => Err(format!("{name}=`{v}` is not a boolean (use true or false)")),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn parse(args: &[&str], vars: &[(&str, &str)]) -> Result<Command, String> {
        let vars: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::parse(args.iter().map(|s| s.to_string()), |k| vars.get(k).cloned())
    }

    const KEYS: [(&str, &str); 2] = [(ENV_KEY, "k"), (ENV_SECRET, "s")];

    fn run(cmd: Command) -> Config {
        match cmd {
            Command::Run(c) => c,
            other => panic!("expected Run, got {other:?}"),
        }
    }

    #[test]
    fn defaults_to_paper_read_write_iex() {
        let c = run(parse(&[], &KEYS).unwrap());
        assert_eq!(c.options.environment, Environment::Paper);
        assert!(!c.options.read_only);
        assert_eq!(c.options.default_stock_feed, StockFeed::Iex);
    }

    #[test]
    fn live_needs_an_explicit_opt_in() {
        let mut vars = KEYS.to_vec();
        vars.push((ENV_LIVE, "true"));
        assert_eq!(
            run(parse(&[], &vars).unwrap()).options.environment,
            Environment::Live
        );
        assert_eq!(
            run(parse(&["--live"], &KEYS).unwrap()).options.environment,
            Environment::Live
        );
        let mut vars = KEYS.to_vec();
        vars.push((ENV_LIVE, "maybe"));
        assert!(parse(&[], &vars).is_err());
    }

    #[test]
    fn read_only_and_feed() {
        let mut vars = KEYS.to_vec();
        vars.push((ENV_READ_ONLY, "1"));
        vars.push((ENV_DATA_FEED, "SIP"));
        let c = run(parse(&[], &vars).unwrap());
        assert!(c.options.read_only);
        assert_eq!(c.options.default_stock_feed, StockFeed::Sip);
        assert!(
            run(parse(&["--read-only"], &KEYS).unwrap())
                .options
                .read_only
        );
    }

    #[test]
    fn missing_keys_and_unknown_flags_are_errors() {
        assert!(parse(&[], &[]).unwrap_err().contains(ENV_KEY));
        assert!(parse(&["--bogus"], &KEYS).is_err());
        assert!(matches!(parse(&["--help"], &[]), Ok(Command::Help)));
    }
}
