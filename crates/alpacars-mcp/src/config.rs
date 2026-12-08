//! Startup configuration from environment variables and command-line flags.

use std::net::SocketAddr;

use alpacars_mcp_core::{params::StockFeed, Environment, ServerOptions};

pub const ENV_KEY: &str = "APCA_API_KEY_ID";
pub const ENV_SECRET: &str = "APCA_API_SECRET_KEY";
pub const ENV_LIVE: &str = "ALPACARS_MCP_LIVE";
pub const ENV_READ_ONLY: &str = "ALPACARS_MCP_READ_ONLY";
pub const ENV_DATA_FEED: &str = "ALPACARS_MCP_DATA_FEED";
pub const ENV_TRANSPORT: &str = "ALPACARS_MCP_TRANSPORT";
pub const ENV_BIND: &str = "ALPACARS_MCP_BIND";
pub const ENV_HTTP_TOKEN: &str = "ALPACARS_MCP_HTTP_TOKEN";
pub const ENV_ALLOWED_HOSTS: &str = "ALPACARS_MCP_ALLOWED_HOSTS";
pub const ENV_ALLOWED_ORIGINS: &str = "ALPACARS_MCP_ALLOWED_ORIGINS";

/// Where the HTTP transport listens when no address is given.
pub const DEFAULT_BIND: &str = "127.0.0.1:8000";
/// `Host` values the HTTP transport accepts by default: loopback only, which blocks DNS
/// rebinding against a server on this machine.
pub const DEFAULT_ALLOWED_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

pub const USAGE: &str = "\
alpacars-mcp: Model Context Protocol server for Alpaca Markets (stdio or Streamable HTTP)

USAGE:
    alpacars-mcp [--read-only] [--live] [--transport stdio|http] [--bind ADDR]

FLAGS:
    --read-only         Hide every tool that places, changes or cancels orders or closes positions
    --live              Trade against the LIVE account instead of paper (real money)
    --transport KIND    stdio (default) or http (Streamable HTTP, served at /mcp)
    --bind ADDR         Address for --transport http (default 127.0.0.1:8000)
    -h, --help          Print this help
    -V, --version       Print the version

ENVIRONMENT:
    APCA_API_KEY_ID          Alpaca API key ID (required)
    APCA_API_SECRET_KEY      Alpaca API secret key (required)
    ALPACARS_MCP_LIVE        true to trade live (same as --live)
    ALPACARS_MCP_READ_ONLY   true for read-only mode (same as --read-only)
    ALPACARS_MCP_DATA_FEED   Default stock feed: iex (default), sip, delayed_sip, boats, overnight
    ALPACARS_MCP_TRANSPORT   stdio or http (same as --transport)
    ALPACARS_MCP_BIND        Address for the http transport (same as --bind)
    ALPACARS_MCP_HTTP_TOKEN  Bearer token clients must send to the http transport. Required
                             when --bind is not a loopback address
    ALPACARS_MCP_ALLOWED_HOSTS    Comma-separated Host values the http transport accepts
                                  (default localhost,127.0.0.1,::1)
    ALPACARS_MCP_ALLOWED_ORIGINS  Comma-separated browser origins the http transport accepts,
                                  e.g. http://localhost:6274 (default: none; requests that
                                  carry an Origin header are refused)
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
    pub transport: Transport,
}

/// How MCP clients connect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transport {
    /// The client starts the server and talks over stdin/stdout.
    Stdio,
    /// Streamable HTTP at `/mcp`.
    Http(HttpConfig),
}

#[derive(Clone, PartialEq, Eq)]
pub struct HttpConfig {
    pub bind: SocketAddr,
    /// Bearer token every request must carry, if set.
    pub token: Option<String>,
    /// Accepted `Host` header values, with or without a port.
    pub allowed_hosts: Vec<String>,
    /// Accepted `Origin` header values. Empty refuses every request that sends one.
    pub allowed_origins: Vec<String>,
}

impl std::fmt::Debug for HttpConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpConfig")
            .field("bind", &self.bind)
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .field("allowed_hosts", &self.allowed_hosts)
            .field("allowed_origins", &self.allowed_origins)
            .finish()
    }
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
        let mut transport = None;
        let mut bind = None;
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            // `--flag value` and `--flag=value` both work for flags that take a value.
            let (name, inline) = match arg.split_once('=') {
                Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(v.to_string())),
                _ => (arg.clone(), None),
            };
            let mut value = |flag: &str| {
                inline
                    .clone()
                    .or_else(|| args.next())
                    .ok_or_else(|| format!("{flag} needs a value\n\n{USAGE}"))
            };
            match name.as_str() {
                "--live" if inline.is_none() => live = true,
                "--read-only" if inline.is_none() => read_only = true,
                "--transport" => transport = Some(value("--transport")?),
                "--bind" => bind = Some(value("--bind")?),
                "-h" | "--help" => return Ok(Command::Help),
                "-V" | "--version" => return Ok(Command::Version),
                _ => return Err(format!("unknown argument `{arg}`\n\n{USAGE}")),
            }
        }
        live |= flag(&env, ENV_LIVE)?;
        read_only |= flag(&env, ENV_READ_ONLY)?;
        let transport = parse_transport(
            &env,
            transport.or_else(|| non_empty(&env, ENV_TRANSPORT)),
            bind.or_else(|| non_empty(&env, ENV_BIND)),
        )?;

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
            transport,
        }))
    }
}

fn non_empty(env: &impl Fn(&str) -> Option<String>, name: &str) -> Option<String> {
    env(name)
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn list(env: &impl Fn(&str) -> Option<String>, name: &str) -> Option<Vec<String>> {
    non_empty(env, name).map(|v| {
        v.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    })
}

fn parse_transport(
    env: &impl Fn(&str) -> Option<String>,
    kind: Option<String>,
    bind: Option<String>,
) -> Result<Transport, String> {
    let http = match kind.as_deref().map(|k| k.trim().to_ascii_lowercase()) {
        None => false,
        Some(k) => match k.as_str() {
            "stdio" => false,
            "http" | "streamable-http" | "streamable_http" => true,
            _ => return Err(format!("transport `{k}` is not one of stdio, http")),
        },
    };
    if !http {
        return match bind {
            None => Ok(Transport::Stdio),
            Some(_) => Err(format!(
                "--bind / {ENV_BIND} only applies to the http transport; add --transport http"
            )),
        };
    }

    let bind = bind.as_deref().unwrap_or(DEFAULT_BIND);
    let bind: SocketAddr = bind
        .parse()
        .map_err(|_| format!("bind address `{bind}` is not an IP:port, e.g. {DEFAULT_BIND}"))?;
    let token = non_empty(env, ENV_HTTP_TOKEN);
    if token.is_none() && !bind.ip().is_loopback() {
        return Err(format!(
            "{bind} is reachable from other machines, so set {ENV_HTTP_TOKEN} to a long random \
             secret. Anyone who can reach this port could otherwise trade on your account."
        ));
    }
    Ok(Transport::Http(HttpConfig {
        bind,
        token,
        allowed_hosts: list(env, ENV_ALLOWED_HOSTS)
            .unwrap_or_else(|| DEFAULT_ALLOWED_HOSTS.map(String::from).to_vec()),
        allowed_origins: list(env, ENV_ALLOWED_ORIGINS).unwrap_or_default(),
    }))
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
        assert!(parse(&["--live=true"], &KEYS).is_err());
    }

    fn http(c: Config) -> HttpConfig {
        match c.transport {
            Transport::Http(h) => h,
            other => panic!("expected http, got {other:?}"),
        }
    }

    #[test]
    fn stdio_is_the_default_transport() {
        assert_eq!(run(parse(&[], &KEYS).unwrap()).transport, Transport::Stdio);
        assert_eq!(
            run(parse(&["--transport", "stdio"], &KEYS).unwrap()).transport,
            Transport::Stdio
        );
    }

    #[test]
    fn http_defaults_to_loopback_without_token() {
        let h = http(run(parse(&["--transport", "http"], &KEYS).unwrap()));
        assert_eq!(h.bind, DEFAULT_BIND.parse().unwrap());
        assert_eq!(h.token, None);
        assert_eq!(h.allowed_hosts, DEFAULT_ALLOWED_HOSTS.to_vec());
        assert!(h.allowed_origins.is_empty());

        for kind in ["streamable-http", "streamable_http", "HTTP"] {
            http(run(parse(&[&format!("--transport={kind}")], &KEYS).unwrap()));
        }
        let mut vars = KEYS.to_vec();
        vars.push((ENV_TRANSPORT, "http"));
        vars.push((ENV_BIND, "[::1]:9000"));
        assert_eq!(
            http(run(parse(&[], &vars).unwrap())).bind,
            "[::1]:9000".parse().unwrap()
        );
    }

    #[test]
    fn http_on_a_public_address_needs_a_token() {
        let args = ["--transport", "http", "--bind", "0.0.0.0:8000"];
        assert!(parse(&args, &KEYS).unwrap_err().contains(ENV_HTTP_TOKEN));

        let mut vars = KEYS.to_vec();
        vars.push((ENV_HTTP_TOKEN, "t0ken"));
        vars.push((ENV_ALLOWED_HOSTS, "mcp.example.com, 10.0.0.5:8000"));
        vars.push((ENV_ALLOWED_ORIGINS, "http://localhost:6274"));
        let h = http(run(parse(&args, &vars).unwrap()));
        assert_eq!(h.token.as_deref(), Some("t0ken"));
        assert_eq!(h.allowed_hosts, ["mcp.example.com", "10.0.0.5:8000"]);
        assert_eq!(h.allowed_origins, ["http://localhost:6274"]);
        assert!(!format!("{h:?}").contains("t0ken"));
    }

    #[test]
    fn bad_transport_settings_are_errors() {
        assert!(parse(&["--transport", "ws"], &KEYS).is_err());
        assert!(parse(&["--transport"], &KEYS).is_err());
        assert!(parse(&["--bind", "127.0.0.1:1"], &KEYS).is_err());
        assert!(parse(&["--transport", "http", "--bind", "localhost"], &KEYS).is_err());
    }
}
