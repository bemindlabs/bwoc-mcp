# OpenBot

**OpenBot can run `bwoc-mcp` on the same machine over stdio**, according to the
app's own code. The setup was not tried in the running app.

This page is about the desktop app with the bundle ID `app.openbot.desktop`,
version 0.86.1. Its update settings point to `nightly-labs/openbot` on GitHub.
Other projects have the same name.

## Set up

1. Open **Marketplace → Apps** and choose **Add custom**. The form is titled
   **Connect to a custom MCP**.
2. Fill in the form:

| Field | Value |
|---|---|
| Name | `bwoc` |
| Transport | STDIO |
| Command to launch | `/abs/path/to/bwoc-mcp` (the program only) |
| Argument 1 | `--workspace` |
| Argument 2 | `/abs/path/to/workspace` |
| Argument 3 | `--bwoc-bin` |
| Argument 4 | `/abs/path/to/bwoc` |
| Environment variables | Leave empty |
| Working directory | Leave empty |

3. Choose **Test connection**. It should report 24 tools. Then save.
4. Limit which agents can use the server. Its page has a list of agents.

Put each argument in its own row. If you set a working directory, only Claude and
Codex agents get the server.

OpenBot also takes an HTTP server: the URL `http://127.0.0.1:8765/mcp` and a header
`Authorization` = `Bearer <your token>`. On one machine, stdio is simpler and has
no token to store.

**Keep the server read-only here.** OpenBot's README says its agents run with full
access and without approval questions, so `--allow-*` flags may take effect with no
one asked first.

## Evidence

**Tested here**

- Nothing in the running app. Starting it could have changed live settings.

**Read in the app's code** (0.86.1)

- The form labels, the two transports, and the notes on arguments and working
  directory.
- A command given as an absolute path is used as it is. Other names are looked up
  on `PATH`.
- Claude sessions get only the servers that OpenBot passes in. Servers in your own
  Claude Code settings are not used there.

**From official docs**

- [Skills and plugins](https://github.com/openbot-hub/openbot/blob/main/docs/architecture/skills-and-plugins.md):
  OpenBot keeps one list of MCP servers for the whole computer and gives it to each
  provider when a session starts.
- [Integrations](https://github.com/openbot-hub/openbot/blob/main/docs/architecture/integrations.md):
  a server can be limited to chosen agents, but not to chosen tools.
- [README](https://github.com/openbot-hub/openbot): agents run with
  `danger-full-access` and `approvalPolicy: never`.

These pages follow the main branch and may differ from 0.86.1.

**Third-party claims**

- [openbot-mcp](https://lobehub.com/mcp/mevlabs-xyz-openbot-mcp) does the opposite:
  it lets other clients control OpenBot. It is not needed here.

**Unknown**

- Whether the test and a real agent call work with `bwoc-mcp`.
- Whether each provider asks before it calls a tool.
