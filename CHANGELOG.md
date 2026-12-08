# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Streamable HTTP transport: `--transport http` (or `ALPACARS_MCP_TRANSPORT=http`) serves MCP at `/mcp` on `--bind` / `ALPACARS_MCP_BIND` (default `127.0.0.1:8000`). stdio stays the default.
- `ALPACARS_MCP_HTTP_TOKEN` requires `Authorization: Bearer <token>` on every request. It is mandatory when binding a non-loopback address.
- `ALPACARS_MCP_ALLOWED_HOSTS` (default loopback only, against DNS rebinding) and `ALPACARS_MCP_ALLOWED_ORIGINS` (default none: requests with an `Origin` header are refused).
- `examples/langchain`: a LangChain agent on Claude that uses the server through `langchain-mcp-adapters` over stdio or Streamable HTTP, limited to read-only tools.

### Security
- `serde_json` 1.0.154 → 1.0.157 for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## [0.1.0] - 2026-12-05

### Added
- MCP server over stdio for Alpaca Markets, built on `alpacars` 0.10 and `rmcp` 3.12.
- 30 tools: Trading API (account, orders, positions, assets, clock, calendar, portfolio history, activities, watchlists, option contracts) and historical market data (stock/crypto bars, quotes and snapshots, option chains and snapshots, news, most actives, market movers).
- Event contract (prediction market) orders in `submit_order`: `event_outcome` (`yes` / `no`), and the `gtd` time in force with `expires_at`. Both are checked before the order is sent, and `replace_order` refuses `gtd`.
- Paper trading by default; `--live` / `ALPACARS_MCP_LIVE` to opt into live trading.
- `--read-only` / `ALPACARS_MCP_READ_ONLY` removes every order- and position-changing tool.
- Read-only and destructive tool annotations.
- Single-page bars, news and option-chain responses, each with `next_page_token`.
- Workspace split: `alpacars-mcp-core` (tool contract, no SDK dependency) and `alpacars-mcp` (binary + alpacars adapter).
- Disclaimers: a warning banner and expanded Disclaimer section in the README (risk of loss, AI and prompt-injection risk, not financial advice, data accuracy, no affiliation with Alpaca, no warranty or liability), a disclaimer in `--help`, and server instructions that tell the client to confirm every order-changing call and not to present results as financial advice, in paper as well as live.
- CI (lint, tests on Linux/macOS/Windows, MSRV 1.89, seam check), cargo-deny, a weekly alpacars compatibility job, Dependabot, and a tag-driven release workflow that publishes binaries.
