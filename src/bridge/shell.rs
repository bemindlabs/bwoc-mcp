//! Shell-out path: invoke `bwoc <verb> [args] --json` and parse the result.
//!
//! Every read/write verb whose logic lives in the `bwoc` binary is reached this
//! way. Almost all of them carry a `--json` twin (verified against bwoc-cli:
//! status, fleet, info, memory, inbox, sessions, trust, run, list, team, task,
//! doctor, new, retire, start, stop, …), so the output deserializes straight
//! into an MCP structured result.

use super::Bridge;
use serde_json::Value;
use tokio::process::Command;

#[derive(Debug, thiserror::Error)]
pub enum ShellError {
    #[error("failed to spawn `{bin}`: {source}")]
    Spawn {
        bin: String,
        #[source]
        source: std::io::Error,
    },
    #[error("`bwoc {verb}` exited with {code}: {stderr}")]
    NonZero {
        verb: String,
        code: i32,
        stderr: String,
    },
    #[error("`bwoc {verb}` emitted non-JSON output: {source}\n{raw}")]
    Json {
        verb: String,
        #[source]
        source: serde_json::Error,
        raw: String,
    },
}

/// Build the argv for one `bwoc` call.
///
/// `operands` are values that came from the MCP client. They go after `--`, so
/// `bwoc` can never read one as an option: without it, `--workspace=/other` or
/// `--file=/etc/hosts` in a tool argument changes what the command does.
fn argv<'a>(args: &[&'a str], json: bool, operands: &[&'a str]) -> Vec<&'a str> {
    let mut argv = args.to_vec();
    if json {
        argv.push("--json");
    }
    if !operands.is_empty() {
        argv.push("--");
        argv.extend_from_slice(operands);
    }
    argv
}

impl Bridge {
    /// Run `bwoc <args...> --json [-- <operands...>]` in the workspace and parse
    /// stdout as JSON. Client-supplied values belong in `operands`.
    pub async fn json(&self, args: &[&str], operands: &[&str]) -> Result<Value, ShellError> {
        let raw = self.run(args, true, operands).await?;
        serde_json::from_str(&raw).map_err(|source| ShellError::Json {
            verb: args.first().copied().unwrap_or("").to_string(),
            source,
            raw,
        })
    }

    /// Run `bwoc <args...> [-- <operands...>]` for verbs without a `--json`
    /// twin; return stdout. Client-supplied values belong in `operands`.
    pub async fn text(&self, args: &[&str], operands: &[&str]) -> Result<String, ShellError> {
        self.run(args, false, operands).await
    }

    async fn run(
        &self,
        args: &[&str],
        json: bool,
        operands: &[&str],
    ) -> Result<String, ShellError> {
        let out = Command::new(&self.bwoc_bin)
            .current_dir(&self.workspace)
            .args(argv(args, json, operands))
            // Keep the workspace explicit so the child never guesses.
            .env("BWOC_WORKSPACE", &self.workspace)
            // The HTTP bearer token is for this server only. `bwoc run` starts
            // agents that can read and print their environment.
            .env_remove("BWOC_MCP_TOKEN")
            .output()
            .await
            .map_err(|source| ShellError::Spawn {
                bin: self.bwoc_bin.clone(),
                source,
            })?;

        if !out.status.success() {
            return Err(ShellError::NonZero {
                verb: args.first().copied().unwrap_or("").to_string(),
                code: out.status.code().unwrap_or(-1),
                stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
            });
        }
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }
}
