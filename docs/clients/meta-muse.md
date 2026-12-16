# Meta Muse

There are two products, with different answers:

- **Muse Code**, the terminal agent: Meta documents MCP servers, and `bwoc-mcp`
  fits over stdio.
- **The Muse assistant**, the app: no Meta page that could be read describes custom
  MCP servers. Other sites say it works but disagree on how.

Neither was tested. Muse Code was not installed on the test machine.

## Muse Code

Merge this into `~/.config/muse/settings.json`. If `XDG_CONFIG_HOME` is set, the
file is `$XDG_CONFIG_HOME/muse/settings.json`.

```json
{
  "schema_version": 1,
  "mcp_servers": {
    "bwoc": {
      "transport": "stdio",
      "command": "/abs/path/to/bwoc-mcp",
      "args": [
        "--workspace", "/abs/path/to/workspace",
        "--bwoc-bin", "/abs/path/to/bwoc"
      ],
      "mode": "optional"
    }
  }
}
```

Start a session and run `/mcp` to see the server and its tools.

- `"mode": "optional"` lets Muse Code start when the server is not available. The
  default, `required`, stops the whole run.
- Muse Code can run tools marked read-only without asking you. `bwoc-mcp` marks its
  read tools this way, inbox and memory included.

For an HTTP server, use `"transport": "streamable_http"` with `url` and `headers`.
Meta names these keys but shows no bearer token example.

## Muse assistant

There are no steps here, because none could be confirmed. If you try it, expect to
need HTTPS that Meta's cloud can reach, and read
[what remote access exposes](README.md#before-you-make-it-reachable-from-outside) first.
If Muse accepts only OAuth, `bwoc-mcp` will not work with it.

## Evidence

**Tested here**

- Nothing in a Muse product. The sample above was only checked to be valid JSON.

**From official docs**

- [Extending Muse Code](https://dev.meta.ai/docs/muse-code/extending#mcp): the
  `mcp_servers` block, its keys, `mode`, `${VAR}` in server configs, `/mcp`, and
  "MCP tools are not sandboxed".
- [Configuration](https://dev.meta.ai/docs/muse-code/configuration): the file path
  and the required `"schema_version": 1`.

**Third-party claims**

- [AnythingMCP](https://anythingmcp.com/guides/clients/muse): the assistant has
  **Settings → Connectors → Add custom connector**, and expects OAuth and public
  HTTPS.
- [Parallel](https://parallel.ai/articles/best-mcp-servers-for-meta-muse): there is
  no such menu. You ask Muse in chat, and it can use an API key as a bearer token.
- [claude-mem](https://docs.claude-mem.ai/muse-code-integration): the app has no
  official setting for this. It also says Muse Code uses the key `mcpServers`, as
  Parallel does. Meta's page says `mcp_servers`, which is used above.

**Unknown**

- Whether the Muse Code sample works in a running build.
- How the assistant adds a custom server, and which sign-in methods it accepts.
  [Meta's help page](https://www.meta.com/help/artificial-intelligence/1687253048996149/)
  returned only its title when fetched, so open it in a browser.
