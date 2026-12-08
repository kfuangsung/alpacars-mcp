# 🦙 alpacars-mcp

> A [Model Context Protocol](https://modelcontextprotocol.io) server for [Alpaca Markets](https://alpaca.markets): Claude and other MCP clients can read your account and market data, and place orders. Built on [alpacars](https://github.com/kfuangsung/alpacars) and the official Rust MCP SDK [rmcp](https://github.com/modelcontextprotocol/rust-sdk).

[![CI](https://github.com/kfuangsung/alpacars-mcp/actions/workflows/ci.yml/badge.svg)](https://github.com/kfuangsung/alpacars-mcp/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.89%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#-license)

> [!WARNING]
> **This server lets an AI place, change and cancel real orders on your brokerage account.** It is unofficial, not financial advice, and comes without warranty. You are responsible for every order it places. Read the [Disclaimer](#disclaimer) before you use live keys.

---

## ✨ Features

- **30 tools** across the Trading API (account, orders, positions, assets, clock, calendar, portfolio history, activities, watchlists, option contracts) and historical market data (stock, crypto and option bars, quotes, snapshots, option chains, news, screeners).
- **Paper trading by default.** Live trading needs an explicit `--live`.
- **Read-only mode** (`--read-only`) removes every tool that places, changes or cancels orders or closes positions.
- **Tool annotations** tell clients which tools are read-only and which are destructive, so they can ask before running the destructive ones.
- **Bounded responses.** Bars, news and option chains return one page plus a `next_page_token`, never an unbounded history.
- **stdio or Streamable HTTP.** stdio by default: the client starts the server on your machine, and your API keys never leave it. `--transport http` serves [Streamable HTTP](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports#streamable-http) at `/mcp`, bound to localhost by default, with an optional bearer token.

## 📦 Install

Each user runs the server locally, and their MCP client starts it. Install it either way:

**Prebuilt binary**: download the archive for your platform from [Releases](https://github.com/kfuangsung/alpacars-mcp/releases), extract it, and put `alpacars-mcp` on your `PATH`. Check the download against the `.sha256` file next to it.

> Linux binaries link the system OpenSSL 3 (`libssl3`, preinstalled on current Ubuntu/Debian/Fedora).

**From source** (needs Rust 1.89+; on Linux also `pkg-config` and `libssl-dev`):

```bash
cargo install --git https://github.com/kfuangsung/alpacars-mcp --locked alpacars-mcp
```

## 🔑 Configure

| Setting | Env var | Flag | Default |
|---|---|---|---|
| API key ID | `APCA_API_KEY_ID` | | *required* |
| API secret | `APCA_API_SECRET_KEY` | | *required* |
| Live trading | `ALPACARS_MCP_LIVE=true` | `--live` | paper |
| Read-only | `ALPACARS_MCP_READ_ONLY=true` | `--read-only` | off |
| Default stock feed | `ALPACARS_MCP_DATA_FEED` | | `iex` (`sip`, `delayed_sip`, `boats`, `overnight`) |
| Transport | `ALPACARS_MCP_TRANSPORT` | `--transport` | `stdio` (or `http`) |
| HTTP listen address | `ALPACARS_MCP_BIND` | `--bind` | `127.0.0.1:8000` |
| HTTP bearer token | `ALPACARS_MCP_HTTP_TOKEN` | | none; *required* for a non-loopback `--bind` |
| HTTP allowed `Host` values | `ALPACARS_MCP_ALLOWED_HOSTS` | | `localhost,127.0.0.1,::1` |
| HTTP allowed browser origins | `ALPACARS_MCP_ALLOWED_ORIGINS` | | none (requests with an `Origin` header are refused) |
| Log level (stderr) | `RUST_LOG` | | `info` |

Paper and live accounts have **different keys**. Use paper keys unless you pass `--live`.

### Claude Code

```bash
claude mcp add alpaca \
  -e APCA_API_KEY_ID=your-paper-key \
  -e APCA_API_SECRET_KEY=your-paper-secret \
  -- alpacars-mcp
```

Add `--read-only` after `alpacars-mcp` to explore without being able to trade.

### Claude Desktop (and other JSON-configured clients)

```json
{
  "mcpServers": {
    "alpaca": {
      "command": "alpacars-mcp",
      "args": ["--read-only"],
      "env": {
        "APCA_API_KEY_ID": "your-paper-key",
        "APCA_API_SECRET_KEY": "your-paper-secret"
      }
    }
  }
}
```

### Streamable HTTP

Run the server yourself and point clients at its URL:

```bash
export APCA_API_KEY_ID=your-paper-key APCA_API_SECRET_KEY=your-paper-secret
export ALPACARS_MCP_HTTP_TOKEN=$(openssl rand -hex 32)
alpacars-mcp --transport http            # http://127.0.0.1:8000/mcp

claude mcp add --transport http alpaca http://127.0.0.1:8000/mcp \
  --header "Authorization: Bearer $ALPACARS_MCP_HTTP_TOKEN"
```

One server process serves many clients and sessions with one set of Alpaca keys, so **everyone who can reach the port and holds the token acts on your account**. Keep these defaults unless you need otherwise:

- **Loopback only.** The default bind is `127.0.0.1`. Binding any other address requires `ALPACARS_MCP_HTTP_TOKEN`, and clients must then reach the server by a name listed in `ALPACARS_MCP_ALLOWED_HOSTS`.
- **Set a token even on localhost.** Without one, any program on the machine can call the tools.
- **No TLS.** The server speaks plain HTTP. To expose it beyond the machine, put it behind a reverse proxy that terminates TLS, so the token isn't sent in the clear.
- **Browsers are refused.** Requests carrying an `Origin` header are rejected, which keeps web pages you visit from calling the server. To use the browser-based MCP Inspector, allow its origin: `ALPACARS_MCP_ALLOWED_ORIGINS=http://localhost:6274`.

### LangChain

[`examples/langchain`](examples/langchain) is a LangChain agent on Claude that loads these tools with `langchain-mcp-adapters`, over stdio or Streamable HTTP, and keeps only the read-only ones.

## 🧰 Tools

| Area | Tools |
|---|---|
| Account | `get_account`, `get_portfolio_history`, `get_account_activities` |
| Orders | `get_orders`, `get_order`, **`submit_order`**, **`replace_order`**, **`cancel_order`**, **`cancel_all_orders`** |
| Positions | `get_positions`, `get_position`, **`close_position`**, **`close_all_positions`** |
| Market info | `get_asset`, `get_clock`, `get_calendar`, `get_watchlists`, `get_option_contracts` |
| Stocks | `get_stock_bars`, `get_stock_latest_quote`, `get_stock_latest_trade`, `get_stock_snapshot` |
| Crypto | `get_crypto_bars`, `get_crypto_latest_quote`, `get_crypto_snapshot` |
| Options | `get_option_chain`, `get_option_snapshot` |
| News & screeners | `get_news`, `get_most_actives`, `get_market_movers` |

**Bold** tools change your account. `--read-only` removes them. Quantities and prices are decimal strings (`"1.5"`), times are RFC 3339 and dates are `YYYY-MM-DD`. Responses are Alpaca's JSON.

## 🏗️ Design

The tool contract is kept separate from the SDK, so changes in `alpacars` have little effect here:

```
crates/
  alpacars-mcp-core/   tool names, input schemas, validation, gateway traits
                       (no alpacars dependency; CI enforces it)
  alpacars-mcp/        binary: config + src/adapter/, the ONLY code that uses alpacars
```

- **Responses aren't mirrored.** The adapter serializes alpacars models straight to JSON, so new or renamed response fields appear without code changes.
- **Inputs are owned here.** Tool parameters are this project's own types. The adapter maps them to alpacars requests using constructors and `..Default::default()`, and converts enums through Alpaca's wire strings rather than SDK variant names.
- **Upgrades are deliberate.** `alpacars = "0.10"` is pinned and `Cargo.lock` is committed. Dependabot opens a separate PR for alpacars bumps. A weekly [compatibility job](.github/workflows/compat.yml) builds against alpacars `main`, so breaking changes show up before they're released.

## 🧪 Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # mocked; no API keys needed
cargo deny check                # advisories, licenses, bans, sources
```

Try it with the [MCP Inspector](https://github.com/modelcontextprotocol/inspector):

```bash
APCA_API_KEY_ID=... APCA_API_SECRET_KEY=... npx @modelcontextprotocol/inspector cargo run -p alpacars-mcp
```

**Releasing:** bump `version` in the root `Cargo.toml`, add a `## [X.Y.Z]` section to [CHANGELOG.md](CHANGELOG.md), then tag `vX.Y.Z` and push the tag. The release workflow checks the tag against the version, builds binaries for Linux, macOS and Windows, and publishes a GitHub Release.

<a id="disclaimer"></a>

## ⚠️ Disclaimer

**Use at your own risk.** By running this software you accept the following:

- **Real money.** With `--live` and trading tools enabled, any MCP client connected to this server can place, replace and cancel orders and close positions on your Alpaca account. Filled orders cannot be undone. Trading stocks, options and crypto involves substantial risk of loss, and options can lose their entire value. Losses may exceed what you expected, and on margin they may exceed your deposit.
- **AI makes mistakes.** Language models misread prompts, hallucinate symbols, quantities and prices, mistake paper results for live ones, and can act on instructions hidden in tool output such as news articles (prompt injection). Destructive tools carry MCP annotations and the server tells the client to confirm each order, but this project cannot make a client honor either. Review every order before you approve it, and do not let an agent run trading tools unattended.
- **Not advice.** Nothing this software or a connected AI returns is financial, investment, tax or legal advice, or a recommendation to buy or sell any security. Consult a licensed professional before you make investment decisions.
- **Data may be wrong.** Market data, news and screeners come from Alpaca and may be delayed, incomplete or inaccurate. The default `iex` feed covers only part of the market. Do not rely on it for time-sensitive decisions.
- **Not affiliated.** This is an independent, unofficial project. It is not affiliated with, endorsed by or supported by Alpaca Markets or its affiliates, or by Anthropic. "Alpaca" is a trademark of its owner. Your use of Alpaca is governed by your agreements with Alpaca.
- **No warranty, no liability.** The software is provided "as is", without warranty of any kind, as stated in [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). The authors and contributors are not liable for any trading losses, missed trades, erroneous orders, data errors or other damages arising from its use.
- **Your keys, your responsibility.** Keep API keys out of shared configs and version control. Anyone who can start this server with your keys can trade your account, and so can anyone who can reach its HTTP endpoint when you run it with `--transport http`.

**Recommended:** start with paper keys and `--read-only`, move to paper trading, and only use `--live` once you have reviewed how your client asks for confirmation.

## 📄 License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
