# Changelog

All notable changes to `bwoc-mcp` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- **An empty name is refused.** `bwoc_team_create` with `team: ""` reached `bwoc`, which wrote `.bwoc/teams/.toml` and a task file at the teams root. Agent, team and entry names must now contain something other than whitespace.
- **A `bwoc` command that exits non-zero is reported as a bad argument, not a server fault.** An unknown agent, a missing team or a task id that is not in the team used to arrive as MCP `internal_error` (-32603). It is now `invalid_params` (-32602); failing to spawn `bwoc` and non-JSON output stay internal errors.
- **The README tier table lists the tools that exist.** It named a `chat` tool and "note/doc writes", neither of which `tools/list` returns, and left out `peer list`, `team create` and `memory put`.
- **`docs/clients/` states the `Host` and `Origin` behaviour correctly.** `Host` is rewritten only when a token is set, and `Origin` is never checked, rather than both being "accepted when a token is set".

## [1.2.2] - 2026-12-16

### Security

- **A tool argument can no longer act as a `bwoc` option.** Client values were passed to `bwoc` as plain arguments, so one starting with `--` was read as an option. With `--allow-write`, `bwoc_send` and `bwoc_memory_put` could read any file the server's user can read (`--file=/path`). With no flags, `bwoc_status` returned agent details from another workspace (`--workspace=/path`), and `--all` returned every inbox or memory entry at once. Values now go after `--`, and agent, team, task and entry names that start with `-` are refused. A `bwoc_run` task that starts with `-` is refused too, because `bwoc` passes it on to the agent's backend. **Update if you serve over HTTP or let a model use the write tools.** If you relied on `--all` as an agent or entry name, call the tool once per name instead.
- **`bwoc_team_create` can no longer write outside the workspace.** With `--allow-write`, a team id such as `../../x` created a `.toml` file elsewhere. Agent, team and entry names that contain `/` or `\` (on Windows also `:`), or are `.` or `..`, are refused.
- **`bwoc` no longer receives the server's HTTP bearer token.** With `BWOC_MCP_TOKEN` set in the environment, every `bwoc` command inherited it, and so did agents started by `bwoc_run` (`--allow-exec`) and daemons started by `bwoc_start` (`--allow-dangerous`). If you used either over HTTP, restart those daemons and replace the token: an update does not clear the environment of a running process.
- **`bwoc-mcp --help` no longer prints the value of `BWOC_MCP_TOKEN`.**

### Fixed

- Messages, memory content and task titles that start with `-`, such as a Markdown list, are accepted.

### Added

- **Client setup pages** in `docs/clients/` for Grok Bot (and the Grok CLI), Claude Duet, Meta Muse, OpenBot and Mind. Each says what was tested, what comes from official docs and what is unknown. They also state what the HTTP transport exposes when it is read-only: every inbox and memory entry.

## [1.2.1] - 2026-10-14

### Security

- **`--http-insecure` keeps rmcp's DNS-rebinding guard.** The `Host` → `localhost` rewrite (for docker-bridge binds) now applies only when a bearer token is set; without one the guard is the only protection, so it stays in force.

## [1.2.0] - 2026-09-26

### Security

- **`rmcp` 1.7 → 3.4.** Clears three advisories against the MCP SDK: an unauthenticated, permanent session-table leak in the Streamable HTTP server (high), missing resource-field validation in OAuth protected-resource metadata discovery (high), and custom HTTP headers leaking to cross-origin redirect targets (medium). The HTTP ones matter to anyone serving `--transport http`. The code changes are the SDK's renames (`ContentBlock`, `Resource`, `Role`, `ServerConfig`, the `*Response` results); the tools, resources and prompts on the wire are unchanged, and older clients still negotiate `2025-06-18`.
- CI declares `permissions: contents: read` (code-scanning `actions/missing-workflow-permissions` ×3).

### Changed

- **`bwoc-core` pinned to the bwoc 3.x line (`v2026.9.25-1`, 3.11.0)** instead of `v2026.6.9-0` from 2.x. The only in-process use, the `parse_team_tasks` seam, reads 3.x task lines correctly on either pin today, so nothing changes at runtime. A new test with a task line written by bwoc 3.11 keeps the pin honest from here on.

## [1.1.2] - 2026-09-25

### Added

- **CLI contract test against a real `bwoc`.** `tests/cli_contract.rs` calls every tool and resource through the server with a stub that forwards each argv to the real CLI plus `--help` — clap rejects an unknown subcommand or flag, but nothing runs. CI installs the latest bwoc release for it and runs nightly, so a bwoc release that breaks a tool surfaces here. Skipped locally unless `BWOC_CONTRACT_BIN` is set.

### Fixed

- **`bwoc_fleet` and `bwoc://fleet` work on bwoc 3.x.** Both ran `bwoc fleet --json`; bare `bwoc fleet` is now the status overview and takes no `--json`, so the call failed. They now run `bwoc fleet health --json` — the seven governance signals their description promises.

## [1.1.1] - 2026-07-27

Docs-only retag of 1.1.0 (release retro note, README). The binary still reported `1.1.0` and the `.mcpb` manifest `1.0.1`; 1.1.2 brings all three version strings back in line.

## [1.1.0] - 2026-06-23

### Added

- **MCP tool annotations on every tool.** All 24 tools now declare the standard MCP behavior hints so a host (Claude Desktop, etc.) can show users which are safe vs mutating: the 13 read tools are `readOnlyHint: true`; writes are `readOnlyHint: false`; `run` (spawns an agent backend) adds `openWorldHint: true`; and the 4 lifecycle tools (`new`/`retire`/`start`/`stop`) add `destructiveHint: true`. This is also the per-tool annotation the Anthropic Connectors Directory requires.
- **One-click Claude Desktop extension (`.mcpb`).** New `mcpb/manifest.json` (MCP Bundle, `manifest_version` 0.3) + `scripts/build-mcpb.sh` package the compiled server as a desktop extension — double-click `bwoc-mcp.mcpb` and Claude Desktop installs it, prompting only for the workspace directory (read-only by default). Binary server with per-platform overrides (macOS universal / Linux x64 / Windows x64). The release workflow now builds + attaches `bwoc-mcp.mcpb` on each tag (macOS binaries `lipo`'d to universal2). Verified with `@anthropic-ai/mcpb validate`/`pack`.

## [1.0.1] - 2026-06-09

### Fixed

- `bwoc-core` is now a git dependency pinned to BWOC-Framework `v2026.6.9-0`
  instead of a sibling path dependency, so the crate builds from a fresh clone
  and via `cargo install --git` (v1.0.0 only built on a box that also checked
  out the framework).

### Added

- GitHub Actions **CI quality gate** — rustfmt + clippy, then build + test on
  Linux, macOS, and Windows for every push to `main` and pull request.
- GitHub Actions **release pipeline** — on a `v*` tag, build release binaries
  (linux x86_64/aarch64, macOS arm64/x86_64, windows x86_64) and attach them to
  the GitHub release.

## [1.0.0] - 2026-06-09

First public release — a Model Context Protocol server that exposes a BWOC
workspace to any MCP client.

### Added

- **Two transports**: stdio (default) and Streamable HTTP (`--features http`,
  `--transport http`) with a bearer-token gate that refuses to serve write/exec
  tiers unauthenticated.
- **Hybrid bridge**: links `bwoc-core` for in-process primitives and shells out
  to `bwoc <verb> --json` for verb-level surface — full coverage with no
  framework changes.
- **Full 24-tool catalog** across four tiers — read (always on), write, exec,
  and lifecycle/dangerous. Read-only by default; mutating tiers are opt-in via
  `--allow-write`, `--allow-exec`, and `--allow-dangerous`, enforced at call
  time.
- **MCP resources**: `bwoc://agents`, `bwoc://fleet`, `bwoc://info`.
- **MCP prompts**: `delegate` (delegate a task to an agent) and `fleet_review`.
- Workspace targeting via `--workspace` / `$BWOC_WORKSPACE`; configurable
  `bwoc` binary via `--bwoc-bin` / `$BWOC_BIN`.

### Notes

- `chat` is intentionally not exposed — it is interactive-only; `run` is the
  headless path.
- team/task tools route through shell-out (`bwoc task … --json`) by design, to
  keep this public adapter decoupled from the framework's on-disk layout.

[Unreleased]: https://github.com/bemindlabs/bwoc-mcp/compare/v1.2.2...HEAD
[1.2.2]: https://github.com/bemindlabs/bwoc-mcp/compare/v1.2.1...v1.2.2
[1.2.1]: https://github.com/bemindlabs/bwoc-mcp/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/bemindlabs/bwoc-mcp/releases/tag/v1.2.0
[1.1.2]: https://github.com/bemindlabs/bwoc-mcp/releases/tag/v1.1.2
[1.1.1]: https://github.com/bemindlabs/bwoc-mcp/releases/tag/v1.1.1
[1.1.0]: https://github.com/bemindlabs/bwoc-mcp/releases/tag/v1.1.0
[1.0.1]: https://github.com/bemindlabs/bwoc-mcp/releases/tag/v1.0.1
[1.0.0]: https://github.com/bemindlabs/bwoc-mcp/releases/tag/v1.0.0
