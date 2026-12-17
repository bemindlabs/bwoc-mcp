# Client setup

How to use `bwoc-mcp` from specific MCP clients, and where that is not possible.
Checked on 2026-12-16 against `bwoc-mcp` 1.2.1; the
isolation facts below were rechecked against 1.2.2.

| Client | Can it use `bwoc-mcp`? | How | Tested here |
|---|---|---|---|
| [Grok Bot](grok-bot.md) | Yes, if the server has an HTTPS address the Bot can reach | Custom connector, type **Remote HTTPS**, with an `Authorization` header | No. Only the separate Grok CLI was tested |
| [Claude Duet](claude-duet.md) | Through a Claude Code session on the Mac, or a Claude custom connector | stdio in Claude Code, or public HTTPS with a request header | Claude Code: yes. Duet itself: no |
| [Meta Muse](meta-muse.md) | Muse Code (terminal): yes, by its docs. Muse assistant: not confirmed | `mcp_servers` in `settings.json` | No |
| [OpenBot](openbot.md) | Yes, by its app code | **Marketplace → Apps → Add custom**, stdio or HTTP | No. The app's code was read, the app was not run |
| [Mind](mind.md) | No | Mind has no setting for MCP servers | Source and CLI checked |

No client here needed a change in `bwoc-mcp`.

Each page sorts its facts under four headings: **Tested here**, **From official
docs**, **Third-party claims** and **Unknown**. OpenBot and Mind add a heading for
what was read in the program's own code.

## Pick a transport

- **The client runs programs on your machine** (Claude Code, Grok CLI, Muse Code,
  OpenBot): use stdio. There is no port and no token.
- **The client runs in a vendor's cloud** (Grok Bot, Claude connectors, probably
  the Muse assistant): it cannot reach `127.0.0.1` on your machine. It needs HTTPS.

Give `--workspace` and `--bwoc-bin` as absolute paths. Desktop apps often start
servers with a short `PATH`. Without `bwoc` on it, the client still connects and
lists every tool, then each call that needs `bwoc` fails with
``failed to spawn `bwoc` ``.

`tools/list` always returns all 24 tools, including those that are turned off. A
call to one that is off is refused with the name of the flag that enables it.

## What the HTTP transport accepts

| Question | Answer in 1.2.2 |
|---|---|
| Authentication | One fixed token, sent as `Authorization: Bearer <token>`. `Bearer` is case-sensitive |
| OAuth, `x-api-key`, a token in the URL | Not supported. A request without the right header gets `401` |
| Different tokens or rights per person | No. Everyone who has the token has the same access |
| Workspaces | One per process. Run one process, port and token for each workspace |
| TLS | None. It speaks plain HTTP, so HTTPS must come from a proxy in front |
| `Host` from a proxy | Rewritten so rmcp's rebinding guard accepts it, but only when a token is set. Without one, a proxied `Host` gets `403` |
| `Origin` | Not checked. `bwoc-mcp` never reads it, and rmcp 3.4.1 does not reject an empty origin allowlist |

HTTP is a build option. Release binaries include it. A plain `cargo build` does
not: build with `--features http`, or the command below stops with an error that
says so.

Start it on loopback, read-only, with the token in the environment so that it does
not show in the process list:

```bash
# BWOC_MCP_TOKEN must already be set, for example from your secret manager
bwoc-mcp --workspace /abs/path/to/workspace --bwoc-bin /abs/path/to/bwoc \
  --transport http --http-addr 127.0.0.1:8765
```

The endpoint is `/mcp`.

## Before you make it reachable from outside

**Read-only protects the workspace from changes. It does not keep it private.**
With no `--allow-*` flag, anyone who holds the token can still read:

- **Every agent's inbox.** `bwoc_inbox_read` takes any agent name in the workspace.
- **Every workspace memory entry**, through `bwoc_memory_list` and
  `bwoc_memory_show`.
- Team tasks, peers, agent details and absolute paths on your machine.
- **BWOC sessions on the whole machine**, not only this workspace: process id,
  backend, state and times, through `bwoc_sessions`.

Inboxes and memory often hold customer names, internal plans or pasted
credentials. With a cloud client, that text goes to the vendor and into chat
history there. There is no flag that turns off only inbox and memory.

There is a second risk: text in an inbox or memory entry can contain instructions
that the remote model follows. This matters more when the same assistant can also
send mail or edit files.

If you still want remote access:

1. Use 1.2.2 or later. In older versions a tool argument could act as a `bwoc`
   option, which reached other workspaces and, with `--allow-write`, other files.
2. Use a separate workspace with nothing private in it. This is not full
   isolation, as `bwoc_sessions` shows. For a real boundary, run the server as a
   separate OS user or in a container that cannot read your other files.
3. Do not add `--allow-write`, `--allow-exec` or `--allow-dangerous`.
   `--allow-exec` lets a token holder run agents on your machine.
   Those agents run as the same OS user as the server, so they can also read
   its token from the running process.
4. Use a long random token for each workspace. To revoke it, restart the server
   with a new one.
5. Prefer a private network to a public address. If it must be public, limit the
   proxy to the vendor's published IP ranges. `bwoc-mcp` has no rate limiting.
6. Do not use `--http-insecure` behind a proxy. It removes the token check.
