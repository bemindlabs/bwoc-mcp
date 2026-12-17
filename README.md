<h1 align="center">bwoc-mcp</h1>

<p align="center">
  <strong>BWOC → Model Context Protocol</strong> — expose a <a href="https://github.com/bemindlabs/BWOC-Framework">BWOC</a> agent workspace to any MCP client.
</p>

<p align="center">
  <img alt="License: MIT" src="https://img.shields.io/badge/License-MIT-yellow.svg">
  <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-dea584">
  <img alt="MCP" src="https://img.shields.io/badge/protocol-MCP-1f6feb">
  <img alt="Release" src="https://img.shields.io/badge/release-v1.2.2-brightgreen">
  <img alt="CI" src="https://github.com/bemindlabs/bwoc-mcp/actions/workflows/ci.yml/badge.svg">
  <img alt="Part of BWOC" src="https://img.shields.io/badge/part%20of-BWOC-6f42c1">
</p>

---

## Overview

`bwoc-mcp` is a public **MCP server** that puts a whole BWOC workspace behind the
Model Context Protocol. Point Claude Desktop, Cursor, or any MCP host at it and
they can list agents, read fleet health, send work, run headless tasks, and
drive teams — over **stdio** locally or **Streamable HTTP** when hosted.

It is the server counterpart to the BWOC harness's MCP *client*. Mechanism is
**Hybrid**: it links `bwoc-core` for in-process primitives and shells out to
`bwoc <verb> --json` for the rest, so the full verb surface is available without
changing the framework.

## What it exposes

| Tier | Tools | Default |
|---|---|---|
| Read | `ping` · `list` · `status` · `fleet` · `info` · `sessions` · `trust` · `peer list` · `team list` · `task list` · `memory list/show` · `inbox read` | ✅ on |
| Write | `send` · `task add/claim/complete` · `team create` · `memory put` | `--allow-write` |
| Exec | `run` (spawns an agent backend) | `--allow-exec` |
| Lifecycle | `new` · `retire` · `start` · `stop` | `--allow-dangerous` |

Read-only by default — mutating tiers are opt-in. See [`docs/PLAN.md`](docs/PLAN.md)
for the full catalog and security posture.

## Install

**From a release (no Rust toolchain needed).** Every [release](https://github.com/bemindlabs/bwoc-mcp/releases/latest) attaches a prebuilt binary per platform: `bwoc-mcp-<target>.tar.gz` for macOS (arm64, x86_64) and Linux (x86_64, aarch64), and a `.zip` for Windows. They're built with the HTTP transport included.

```bash
# e.g. Apple Silicon — pick your target from the release page
gh release download --repo bemindlabs/bwoc-mcp --pattern 'bwoc-mcp-aarch64-apple-darwin.tar.gz'
gh release view --repo bemindlabs/bwoc-mcp --json assets \
  -q '.assets[] | select(.name=="bwoc-mcp-aarch64-apple-darwin.tar.gz") | .digest | ltrimstr("sha256:")'   # compare with:
shasum -a 256 bwoc-mcp-aarch64-apple-darwin.tar.gz | cut -d' ' -f1
mkdir -p ~/.local/bin
tar xzf bwoc-mcp-aarch64-apple-darwin.tar.gz && install -m 755 bwoc-mcp ~/.local/bin/
~/.local/bin/bwoc-mcp --version
```

**Claude Code:** `claude mcp add --scope user bwoc -- ~/.local/bin/bwoc-mcp --workspace /abs/path/to/workspace`, then `claude mcp get bwoc` should show ✔ Connected.

**From source:** `cargo install --git https://github.com/bemindlabs/bwoc-mcp --tag v<version> --locked` (add `--features http` for the HTTP transport), or build a checkout as below.

## Quickstart

```bash
# build (stdio only; add --features http for the HTTP transport)
cargo build --release

# run against a workspace, read-only
./target/release/bwoc-mcp --workspace /path/to/bwoc-workspace

# enable writes + headless runs
./target/release/bwoc-mcp --workspace . --allow-write --allow-exec
```

### Claude Desktop — one-click (`.mcpb`)

The easiest path. Download `bwoc-mcp.mcpb` from the [latest release](https://github.com/bemindlabs/bwoc-mcp/releases/latest) (or build it: `./scripts/build-mcpb.sh`) and **double-click it** — Claude Desktop installs the bundled server and asks only for your **workspace directory**. It runs **read-only** by default.

`.mcpb` is the [MCP Bundle](https://github.com/anthropics/mcpb) format (one-click local MCP servers for desktop apps). The bundle ships the compiled `bwoc-mcp` binary, so there's nothing to compile and no config file to hand-edit.

### Claude Desktop — manual (`claude_desktop_config.json`)

Or wire it by hand (and the only way to enable the write/exec tiers today — add the `--allow-*` flags to `args`):

```jsonc
{
  "mcpServers": {
    "bwoc": {
      "command": "/abs/path/to/bwoc-mcp",
      "args": ["--workspace", "/abs/path/to/workspace"]
    }
  }
}
```

HTTP (public hosting) — requires `--features http` and a bearer token, read from `BWOC_MCP_TOKEN` so that it does not show in the process list:

```bash
bwoc-mcp --transport http --http-addr 127.0.0.1:8765
```

## Other clients

Setup pages with config samples, and what was and was not tested:

| Client | Works with `bwoc-mcp`? |
|---|---|
| [Grok Bot](docs/clients/grok-bot.md) | Over HTTPS only. The Grok CLI works locally over stdio |
| [Claude Duet](docs/clients/claude-duet.md) | Through Claude Code on the Mac (not tested from Duet), or a custom connector over public HTTPS |
| [Meta Muse](docs/clients/meta-muse.md) | Muse Code: yes by Meta's docs, not tested. Muse assistant: not confirmed |
| [OpenBot](docs/clients/openbot.md) | Over stdio by its app code, not tested |
| [Mind](docs/clients/mind.md) | No. The page has a proposed change for Mind |

> [!WARNING]
> Read-only is not private. Anyone with the HTTP token can read every agent inbox
> and every memory entry. See [before you make it reachable from outside](docs/clients/README.md#before-you-make-it-reachable-from-outside).

## Status

**v1.2.2.** Both transports (**stdio** + **Streamable HTTP** with bearer auth),
the **full 24-tool catalog** (read open; write / exec / lifecycle gated), and
MCP **resources** (`bwoc://agents|fleet|info`) + **prompts** (`delegate`,
`fleet_review`) are shipped and tested (clippy clean), and a nightly CLI
contract test checks every tool against the latest bwoc release.
v1.1.0 adds **per-tool MCP annotations** on every tool (read-only / destructive /
open-world hints for hosts + the Connectors Directory) and a **one-click Claude
Desktop extension** (`.mcpb` bundle, attached to each release). v1.1.2 made
`bwoc_fleet` / `bwoc://fleet` work on bwoc 3.x (`fleet health`); v1.2.0 moves to
rmcp 3.4, clearing three MCP SDK advisories (two high, on the HTTP transport). See the
[changelog](CHANGELOG.md) and [`docs/PLAN.md`](docs/PLAN.md).

## License

MIT © 2026 Bemind Technology.
