# 🦙 alpacars-mcp

> A [Model Context Protocol](https://modelcontextprotocol.io) server for [Alpaca Markets](https://alpaca.markets): Claude and other MCP clients can read your account and market data, and place orders. Built on [alpacars](https://github.com/kfuangsung/alpacars) and the official Rust MCP SDK [rmcp](https://github.com/modelcontextprotocol/rust-sdk).

[![CI](https://github.com/kfuangsung/alpacars-mcp/actions/workflows/ci.yml/badge.svg)](https://github.com/kfuangsung/alpacars-mcp/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.89%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#-license)

---

## ✨ Features

- **30 tools** across the Trading API (account, orders, positions, assets, clock, calendar, portfolio history, activities, watchlists, option contracts) and historical market data (stock, crypto and option bars, quotes, snapshots, option chains, news, screeners).
- **Paper trading by default.** Live trading needs an explicit `--live`.
- **Read-only mode** (`--read-only`) removes every tool that places, changes or cancels orders or closes positions.
- **Tool annotations** tell clients which tools are read-only and which are destructive, so they can ask before running the destructive ones.
- **Bounded responses.** Bars, news and option chains return one page plus a `next_page_token`, never an unbounded history.
- **stdio transport.** Runs locally on your machine, and your API keys never leave it.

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
- **Upgrades are deliberate.** `alpacars = "0.9"` is pinned and `Cargo.lock` is committed. Dependabot opens a separate PR for alpacars bumps. A weekly [compatibility job](.github/workflows/compat.yml) builds against alpacars `main`, so breaking changes show up before they're released.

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

## ⚠️ Disclaimer

This software can place real trades. It is provided as is, without warranty. You are responsible for every order it places on your account. Start with paper trading and `--read-only`.

## 📄 License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
