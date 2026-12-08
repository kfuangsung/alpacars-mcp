"""A LangChain agent on Claude that uses alpacars-mcp through langchain-mcp-adapters.

Connects over Streamable HTTP when ALPACARS_MCP_URL is set, otherwise starts
`alpacars-mcp` itself over stdio. Only read-only tools are given to the agent: an
unattended agent must not place orders (see the Disclaimer in the top-level README).

    pip install -r requirements.txt
    python agent.py "How is my paper portfolio doing, and is the market open?"
"""

from __future__ import annotations

import asyncio
import os
import sys

from langchain.agents import create_agent
from langchain_anthropic import ChatAnthropic
from langchain_mcp_adapters.client import MultiServerMCPClient
from langchain_mcp_adapters.tools import load_mcp_tools

DEFAULT_QUESTION = (
    "Is the market open right now? Summarize my account and open positions."
)


def connection() -> dict:
    """Streamable HTTP if ALPACARS_MCP_URL is set, otherwise stdio."""
    url = os.environ.get("ALPACARS_MCP_URL")
    if url:
        # Server side: alpacars-mcp --transport http [--read-only]
        token = os.environ.get("ALPACARS_MCP_HTTP_TOKEN")
        return {
            "transport": "streamable_http",
            "url": url,
            "headers": {"Authorization": f"Bearer {token}"} if token else None,
        }
    # The MCP SDK passes only a safe subset of the environment (PATH, HOME, ...) to the
    # child, so forward the Alpaca keys and alpacars-mcp settings explicitly.
    return {
        "transport": "stdio",
        "command": os.environ.get("ALPACARS_MCP_BIN", "alpacars-mcp"),
        "args": ["--read-only"],
        "env": {
            k: v
            for k, v in os.environ.items()
            if k.startswith(("APCA_", "ALPACARS_MCP_", "RUST_LOG"))
        },
    }


def model() -> ChatAnthropic:
    return ChatAnthropic(
        model="claude-opus-5-5",
        max_tokens=16000,
        effort="high",
        # If Claude declines a request, retry it server-side on a fallback model.
        betas=["server-side-fallback-2026-07-01"],
        model_kwargs={"fallbacks": "default"},
    )


async def main(question: str) -> None:
    client = MultiServerMCPClient({"alpaca": connection()})
    # One session for the whole run: without it, every tool call opens a new one
    # (and, over stdio, starts a new server process).
    async with client.session("alpaca") as session:
        tools = await load_mcp_tools(session)
        # alpacars-mcp marks every tool with MCP annotations. Keep the read-only ones,
        # so this agent cannot trade even if the server was started without --read-only.
        read_only = [t for t in tools if (t.metadata or {}).get("readOnlyHint")]
        print(f"{len(read_only)} of {len(tools)} tools are read-only", file=sys.stderr)

        agent = create_agent(
            model(),
            read_only,
            system_prompt=(
                "You answer questions about the user's Alpaca account and the markets "
                "using the tools. Say whether the account is paper or live. Report data; "
                "do not give financial advice."
            ),
        )
        result = await agent.ainvoke(
            {"messages": [{"role": "user", "content": question}]}
        )
        print(result["messages"][-1].text)


if __name__ == "__main__":
    asyncio.run(main(" ".join(sys.argv[1:]) or DEFAULT_QUESTION))
