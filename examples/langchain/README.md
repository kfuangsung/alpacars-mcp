# LangChain example

A [LangChain](https://docs.langchain.com) agent on Claude that uses `alpacars-mcp`'s tools through [`langchain-mcp-adapters`](https://github.com/langchain-ai/langchain-mcp-adapters).

The agent gets **only the read-only tools**. It keeps the tools whose MCP `readOnlyHint` annotation is set, so it can't place, change or cancel orders, even when the server was started without `--read-only`. An agent that runs without a human approving each call should not trade (see the [Disclaimer](../../README.md#disclaimer)).

## Setup

```bash
cd examples/langchain
python -m venv .venv && . .venv/bin/activate
pip install -r requirements.txt

export APCA_API_KEY_ID=your-paper-key APCA_API_SECRET_KEY=your-paper-secret
ant auth login        # or: export ANTHROPIC_API_KEY=...
```

`alpacars-mcp` must be on your `PATH`, or point `ALPACARS_MCP_BIN` at the binary.

## Run over stdio

The script starts `alpacars-mcp --read-only` itself and forwards your Alpaca keys to it:

```bash
python agent.py "Is the market open? What are today's top stock movers?"
```

## Run over Streamable HTTP

Start the server in one terminal:

```bash
export ALPACARS_MCP_HTTP_TOKEN=$(openssl rand -hex 32)
alpacars-mcp --transport http --read-only
```

Then point the agent at it, with the same token, in another:

```bash
export ALPACARS_MCP_URL=http://127.0.0.1:8000/mcp
export ALPACARS_MCP_HTTP_TOKEN=...   # same value as the server
python agent.py "Summarize my account and open positions."
```

When the run ends, the MCP Python SDK may log `Session termination failed: 202`. The server accepted the session close, and the warning is harmless.

## What's in `agent.py`

- `MultiServerMCPClient` with a `streamable_http` connection (URL + `Authorization` header) or a `stdio` one (command, args, env).
- `client.session(...)` keeps one MCP session for the whole run. Without it, the adapter opens a new session for every tool call, and over stdio that starts a new server process each time.
- `ChatAnthropic(model="claude-opus-5-5", effort="high")` with server-side refusal fallback (`betas=["server-side-fallback-2026-07-01"]`, `fallbacks: "default"`).
- `create_agent(model, tools, system_prompt=...)` from LangChain 1.x.

To let an agent trade, don't just remove the filter. Add a human approval step, for example LangChain's `HumanInTheLoopMiddleware` on the tools whose `destructiveHint` is set, and use paper keys.
