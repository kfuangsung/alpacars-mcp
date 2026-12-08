# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

An MCP server (stdio, or Streamable HTTP with `--transport http`) exposing Alpaca Markets through the user's `alpacars` SDK, built on `rmcp`. It covers the Trading API and historical market data. It does not cover the Broker API or live streams.

## The one rule: keep alpacars behind the seam

- `crates/alpacars-mcp-core` defines the tool contract: names, descriptions, input types (`params.rs`), validation, and the `TradingGateway` / `MarketDataGateway` traits. It **must not depend on `alpacars`**. CI (`seam` job) fails if it does, or if `alpacars::` appears anywhere outside `crates/alpacars-mcp/src/adapter/` and its tests.
- `crates/alpacars-mcp/src/adapter/` is the anti-corruption layer and the only place that changes when alpacars changes.
  - Return responses with `convert::json(...)`. Don't mirror response models.
  - Build requests with alpacars constructors or `..Default::default()`. Never use an exhaustive struct literal, which breaks whenever alpacars adds a field. That's why `clippy::needless_update` is allowed there.
  - Convert enums with `convert::wire` / `wire_str`, through Alpaca's wire strings. Never match on alpacars variant names.
- alpacars' typed data methods fetch **every page**. Bars, news and the option chain therefore go through alpacars' `RestClient` for a single page (`adapter/data.rs`). Don't switch them back to the typed methods unless alpacars gains a bounded fetch.

## Adding a tool

1. Add the input type to `alpacars-mcp-core/src/params.rs`, using plain types: decimal strings, RFC 3339 strings, wire-valued enums.
2. Add a gateway trait method in `gateway.rs`.
3. Add the `#[tool]` in `server/trading.rs` or `server/data.rs`. Put a read-only tool in a read router with `read_only_hint`. Put a mutating tool in `trading_write_router` with `destructive_hint`, and call `self.guard_write()` first.
4. Implement it in the adapter and add a wiremock test in `crates/alpacars-mcp/tests/adapter.rs`.
5. Update the fake in `crates/alpacars-mcp-core/tests/server.rs`, the tool count there, and the README tool table.

## Commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # wiremock + in-memory MCP client; no credentials
cargo deny check
```

On a machine without `libssl-dev`, `openssl-sys` fails to build. Install `pkg-config libssl-dev`, or point `OPENSSL_DIR` at another OpenSSL install.

stdout is the MCP protocol channel in stdio mode, so never print to it from the server. Logs go to stderr through `tracing`.

The HTTP transport lives in `crates/alpacars-mcp/src/http.rs` (axum + rmcp's `StreamableHttpService`). Keep its safe defaults: loopback bind, a token required for any other bind, loopback-only `Host`, and requests with an `Origin` header refused unless allowed. `tests/http.rs` covers them over a real socket.

## Releasing

Bump `[workspace.package] version`, add a `## [X.Y.Z] - DATE` section to `CHANGELOG.md`, then tag `vX.Y.Z` and push. `release.yml` checks both, builds five targets and creates the GitHub Release. Nothing is published to crates.io (`publish = false`).
