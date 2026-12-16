# Grok Bot

**Grok Bot can use `bwoc-mcp` only through an HTTPS address it can reach.** It runs
on a cloud computer, so it cannot start a server on your machine as a connector.
The token that `bwoc-mcp` uses is a sign-in method Grok Bot supports.

Grok Bot is not the Grok CLI. If you want Grok to work with a local workspace, use
[the CLI](#grok-cli-local). It needs no network exposure.

## Set up Grok Bot

Read [what remote access exposes](README.md#before-you-make-it-reachable-from-outside) first.

1. Run `bwoc-mcp` over HTTP on loopback, read-only, as shown in
   [Client setup](README.md#what-the-http-transport-accepts).
2. Put HTTPS in front of it, either on a tailnet that your Bots have joined or on
   a public address.
3. In the Grok Bot desktop app, open **Connect apps** and choose **Add a custom
   connector**.
4. Enter these values, then choose **Add plugin**:

| Field | Value |
|---|---|
| Name | `bwoc` |
| Type | **Remote HTTPS** |
| Server URL | `https://mcp.example.com/mcp` |
| HTTP header | `Authorization` = `Bearer <your token>` |
| Client ID | Leave empty |

**Do not choose the Command type for this.** A command runs on the Bot's cloud
computer, so it would look for the workspace there. It is also available to every
Bot on your account.

## Grok CLI (local)

```bash
grok mcp add bwoc -- /abs/path/to/bwoc-mcp \
  --workspace /abs/path/to/workspace --bwoc-bin /abs/path/to/bwoc
grok mcp doctor bwoc
```

This writes to `~/.grok/config.toml`:

```toml
[mcp_servers.bwoc]
command = "/abs/path/to/bwoc-mcp"
args = ["--workspace", "/abs/path/to/workspace", "--bwoc-bin", "/abs/path/to/bwoc"]
enabled = true
```

For a loopback HTTP server, keep the single quotes so that the variable name is
saved and not the token:

```bash
grok mcp add --transport http bwoc http://127.0.0.1:8765/mcp \
  --header 'Authorization: Bearer ${BWOC_MCP_TOKEN}'
```

## Evidence

**Tested here** (Grok CLI 1.0.50, temporary home folder, synthetic workspace)

- `grok mcp doctor` over stdio: handshake OK, 24 tools.
- The same over loopback HTTP with the header above: handshake OK, 24 tools.
- Over HTTP without the header: `401`, reported as a failed handshake.
- No model was called, so no tool call was made from Grok.
- Grok Bot itself was not tested.

**From official docs**

- [MCP support](https://docs.grok.com/grok-bot/mcp): Streamable HTTP, legacy SSE
  and stdio are supported. So are OAuth and "Static Bearer tokens & custom HTTP
  headers". A stdio command "Runs on the Bot's cloud computer and is available to
  every Bot on your account". Requests come from
  [published IP addresses](https://cursor.com/docs/ips.json).
- The same page says prompts are not exposed in Grok Bot and resources are not
  listed for the model. Expect the tools, not the `bwoc://` resources or prompts.
- [Use the computer and apps](https://docs.grok.com/grok-bot/computer-and-apps):
  the custom connector steps and fields used above.
- [Connect to private networks](https://docs.grok.com/grok-bot/private-networks):
  after a member connects Tailscale, "their Bots' MCP servers on the tailnet
  connect through that member's device".
- [Grok connectors](https://docs.grok.com/grok/connectors) describes connectors for
  Grok chat, a different product. It also needs a server on the public internet.
- [Grok CLI MCP servers](https://docs.grok.com/build/features/mcp-servers):
  `${VAR}` is expanded in `url`, `command`, `args`, `env` and `headers`.

**Third-party claims**

- [Composio](https://composio.dev/blog/how-to-add-mcp-servers-to-grok-bot) says
  servers are added by asking the Bot in chat and that there is no form. The
  official page describes a form in the desktop app.

**Unknown**

- Whether the connector works end to end with `bwoc-mcp`, on a public address or a
  tailnet.
- Whether a tailnet-only HTTPS certificate is accepted.
- Whether a Bot that is allowed to run commands on your own computer could call
  `bwoc` there. That would not go through MCP or through this server's limits.
