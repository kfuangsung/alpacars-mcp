//! `alpacars-mcp`: an MCP server for Alpaca Markets.
//!
//! The tool contract lives in `alpacars-mcp-core`. This crate wires it to Alpaca through
//! [`adapter::AlpacarsGateway`], the only place that depends on the `alpacars` SDK.

pub mod adapter;
pub mod config;
pub mod http;
