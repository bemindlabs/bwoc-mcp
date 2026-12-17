# Mind

**Mind cannot use `bwoc-mcp` today.** It has no command or setting to add an MCP
server, and it blocks them on purpose for its main backends. The missing part is in
Mind, so nothing in `bwoc-mcp` can fix it.

Checked in Mind 0.11.5 and its source at commit `7b6b44f`
([bemindlabs/mind](https://github.com/bemindlabs/mind)).

## Why

Mind runs other CLIs, such as Claude Code, to do each turn. It controls which tools
they get:

- **Claude backends** always run with `--strict-mcp-config`, which ignores every MCP
  server the owner has set up. The reason given in the code is that such servers
  are "a way out of the machine" that Mind's autonomy levels do not cover.
- **Grok backends** run with the tools that reach MCP servers removed.
- **One exception:** Mind can give a turn its own browser server, named
  `mind-browser`. The name and address are fixed in the code, and only the Claude
  backends get it.

For the other backends, Mind's code says that MCP servers in the vendor's own
settings can still reach a turn. It describes this as a gap and not as a feature.
Do not build on it.

## What you can do now

Use `bwoc-mcp` from Claude Code or the [Grok CLI](grok-bot.md#grok-cli-local)
directly, outside Mind.

## Proposed change in Mind

This is a proposal. It has not been sent to the project or built.

**Goal:** an owner can name MCP servers that an agent may use, and Mind passes only
those to a turn.

1. **A list per agent**, outside the agent's git repository because it holds local
   paths. Each entry has a name, a command with arguments, and the tools that are
   allowed. Start with stdio only.

   ```json
   {
     "servers": {
       "bwoc": {
         "command": "/abs/path/to/bwoc-mcp",
         "args": ["--workspace", "/abs/path/to/workspace", "--bwoc-bin", "/abs/path/to/bwoc"],
         "tools": ["bwoc_ping", "bwoc_list", "bwoc_status", "bwoc_fleet"]
       }
     }
   }
   ```

2. **Commands** to manage it: `mind mcp add`, `list`, `remove` and `check`.
3. **Claude backends first.** Write the list to a config file that Mind owns and
   pass it with `--mcp-config`. Keep `--strict-mcp-config`, so that only named
   servers load. `src/browser/mcp-config.ts` already does this for the browser and
   can be extended.
4. **Allow tools by name**, as `mcp__bwoc__bwoc_list`. Do not allow a whole server.
   Leaving out `bwoc_inbox_read` and `bwoc_memory_show` keeps that text out of the
   turn.
5. **Refuse other backends with a clear message** until each one can be limited to
   the named servers.
6. **Tests:** a named server loads, a server in the owner's settings does not, a
   tool outside the list is refused, and an unsupported backend is refused.

**For Mind's maintainers to decide:** this relaxes decision D-047, which turns MCP
off for Claude turns. They also need to choose which autonomy level covers MCP
tools. An MCP server runs outside the limits Mind sets on the turn, and its output
can reach a cloud model.

## Evidence

**Tested here**

- `mind mcp` answers `unknown command "mcp"`.
- `mind browser mcp-config` exists, but only for the browser of a Mind task.

**Read in the source**

- `src/exec/registry.ts`: `--strict-mcp-config` for Claude, the removed Grok tools,
  and the note about other backends.
- `src/browser/mcp-config.ts`: the single browser server and the backends that get it.

**From official docs**

- The [README](https://github.com/bemindlabs/mind#readme) mentions MCP only for the
  browser.

**Third-party claims**

- None found.

**Unknown**

- Whether a later Mind version plans support for other MCP servers.
