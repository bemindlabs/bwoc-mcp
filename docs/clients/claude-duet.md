# Claude Duet

**Duet has no documented setting for a local MCP server.** There are two routes:

| Route | Network exposure | State |
|---|---|---|
| **A.** Duet starts a Claude Code session on the Mac, which has `bwoc-mcp` | None | The Claude Code half was tested. The Duet half was not |
| **B.** A Claude custom connector, which Duet then uses | Public HTTPS | From official docs, not tested |

Try route A first.

## Route A: through Claude Code

1. Add the server to Claude Code at user scope, so that it is there in any folder:

   ```bash
   claude mcp add --scope user bwoc -- /abs/path/to/bwoc-mcp \
     --workspace /abs/path/to/workspace --bwoc-bin /abs/path/to/bwoc
   claude mcp get bwoc
   ```

   The status should be `✔ Connected`. If it says `Not checked (folder not
   trusted)`, run `claude` once in that folder and accept the trust question.
2. In Duet, ask it to start a Claude Code session on your Mac and to call
   `bwoc_ping`. The answer should be `pong:` and the path of your workspace.

If the session does not have the tool, it may be running in the cloud or may not
load your Claude Code settings.

## Route B: through a custom connector

Read [what remote access exposes](README.md#before-you-make-it-reachable-from-outside) first.
On Team and Enterprise plans an Owner adds the connector, and everyone in the
organization then uses the same token.

1. Run `bwoc-mcp` over HTTP on loopback, read-only, as shown in
   [Client setup](README.md#what-the-http-transport-accepts). Put public HTTPS on
   port 443 in front of it.
2. In Claude, add a custom connector with the URL `https://mcp.example.com/mcp`.
3. Enter the token in the way the dialog offers:
   - **API key**, with **Send as** set to **Authorization: Bearer**: enter the
     token alone.
   - **Request headers**: choose `authorization` and enter `Bearer <your token>`.

## Evidence

**Tested here** (Claude Code 2.1.348, temporary config folder, synthetic workspace)

- `claude mcp get` over stdio: `✔ Connected`.
- The same over loopback HTTP with an `Authorization` header: `✔ Connected`.
- No model was called. Duet was not opened.

**From official docs**

- [Get started with Claude Duet](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet):
  Duet runs on its own cloud computer. The connectors you set up in Claude are
  available in it, some with limited features. You can ask it to start a Claude
  Code session.
- [Claude Duet for Mac](https://support.claude.com/en/articles/18942477-install-and-use-claude-duet-for-mac):
  Team and Enterprise organizations must turn on Remote Control and Computer
  access before Duet can use the Mac.
- [Add a custom connector](https://claude.com/docs/connectors/custom/add-unlisted):
  the server must be reachable over the public internet. Request headers are
  available on all plans from Free to Enterprise.
- [Connector authentication](https://claude.com/docs/connectors/building/authentication):
  a fixed bearer token in a request header is supported for custom connectors.

**Third-party claims**

- None used.

**Unknown**

- Whether a Claude Code session that Duet starts on the Mac loads the MCP servers
  in your Claude Code settings.
- Whether Duet supports every custom connector. Its help page speaks of connectors
  in general and does not name custom ones.
- Whether Duet can use Claude Desktop extensions (`.mcpb`). The pages do not say.
