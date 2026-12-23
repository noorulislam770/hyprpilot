//! System-Interactive Agent Mode engine for HyprPilot.
//!
//! Enables HyprPilot's shared daemon (`hyprpilotd`) to execute local filesystem inspection,
//! safe shell queries, remote SSH reads/commands (with interactive password prompts when a
//! host is not configured for passwordless auth), file creation, and local-vs-remote unified
//! diffs on behalf of the user, while enforcing a strict 3-tier safety policy:
//!
//! - **Hard-Blocked (`CommandRisk::Blocked`)**: Catastrophic commands (`rm -rf /`, `mkfs`,
//!   `dd of=/dev/*`, fork bombs, `shutdown`/`reboot`, etc.) are never executed and never
//!   offered for approval.
//! - **Auto-Allowed (`CommandRisk::AutoAllow`)**: Pure read-only tools/commands (`read_file`,
//!   `list_dir`, `find_largest_files`, `diff_files`, `ssh_read_file`, safe read-only shell
//!   pipelines) and creating brand-new files (`write_new_file` when target does not exist).
//! - **Interactive Approval (`CommandRisk::NeedsApproval`)**: Any command or tool that can
//!   modify or delete existing files, change permissions, run `sudo`, or mutate remote state.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};

/// Maximum bytes of stdout/stderr returned from a single tool call.
const MAX_TOOL_OUTPUT_BYTES: usize = 24 * 1024;

/// Default timeout for a single shell or SSH tool invocation.
const COMMAND_TIMEOUT_SECS: u64 = 30;

/// Kind of interactive user prompt emitted by the agent runtime to GUI/TUI clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentPromptKind {
    /// Permission request before running a mutating or destructive-capable command.
    Approval,
    /// Masked password prompt when an SSH host is not configured for passwordless login.
    SshPassword,
}

/// Wire payload broadcast by `hyprpilotd` whenever the agent pauses for user interaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentPromptRequest {
    pub request_id: u64,
    pub conversation_id: i64,
    #[serde(default)]
    pub conversation_title: String,
    pub kind: AgentPromptKind,
    pub title: String,
    pub detail: String,
    pub command: String,
}

/// Risk classification for a shell or tool action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandRisk {
    /// Never permitted under any circumstances.
    Blocked(String),
    /// Safe to execute automatically (read-only or creating a brand-new file).
    AutoAllow,
    /// Requires explicit user approval before running.
    NeedsApproval(String),
}

/// A parsed tool invocation emitted by the LLM inside `<tool_call>...</tool_call>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub tool: String,
    #[serde(default)]
    pub args: Value,
    #[serde(default)]
    pub purpose: Option<String>,
}

/// User-facing lifecycle and telemetry node for one tool invocation in the Tactical Holotable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ToolTraceNode {
    pub step: usize,
    pub tool: String,
    pub summary: String,
    pub purpose: String,
    pub status: String,
    #[serde(default)]
    pub turn: usize,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub risk: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub args_preview: String,
    #[serde(default)]
    pub output_preview: String,
    #[serde(default)]
    pub output_bytes: usize,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default)]
    pub started_at_ms: u64,
    #[serde(default)]
    pub duration_ms: Option<u64>,
}

const MAX_TRACE_ARGS_CHARS: usize = 800;
const MAX_TRACE_OUTPUT_CHARS: usize = 8_000;

/// Classifies a tool invocation into a canonical Holotable domain (`sys`, `ssh`, `web`, `fs`, `diff`, `mcp`).
pub fn classify_tool_domain(tool: &str, args: &Value) -> &'static str {
    if crate::mcp::is_mcp_tool(tool) {
        return "mcp";
    }
    match tool {
        "ssh_run" | "ssh_read_file" => "ssh",
        "diff_files" => {
            let has_remote_host = ["host", "remote_host", "target", "hostname"]
                .iter()
                .any(|k| args.get(*k).and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty()));
            let has_remote_spec = ["other_path", "local_path"]
                .iter()
                .filter_map(|k| args.get(*k).and_then(Value::as_str))
                .any(|s| s.contains('@') && s.contains(':'));
            if has_remote_host || has_remote_spec {
                "ssh"
            } else {
                "diff"
            }
        }
        "get_weather" | "web_search" | "web_fetch" => "web",
        "analyze_dir" | "find_largest_files" | "list_dir" | "read_file" | "write_new_file" => "fs",
        "run_shell" => "sys",
        _ => "sys",
    }
}

/// Returns the normalized domain for `node`, falling back to `node.tool` inference for legacy v0.31.0 JSON.
pub fn effective_domain(node: &ToolTraceNode) -> &str {
    let d = node.domain.trim();
    if !d.is_empty() {
        return d;
    }
    match node.tool.as_str() {
        "ssh_run" | "ssh_read_file" => "ssh",
        "diff_files" => {
            if node.summary.contains('@') && node.summary.contains(':') {
                "ssh"
            } else {
                "diff"
            }
        }
        "get_weather" | "web_search" | "web_fetch" => "web",
        "analyze_dir" | "find_largest_files" | "list_dir" | "read_file" | "write_new_file" => "fs",
        _ => "sys",
    }
}

fn cap_chars(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i >= max_chars {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

/// Extracts a short execution target (`localhost`, `user@host`, URL host, query, or path) capped at 80 chars.
pub fn extract_tool_target(tool: &str, args: &Value) -> String {
    let raw = match tool {
        "ssh_run" | "ssh_read_file" => {
            let h = arg_str(args, &["host", "target", "hostname"]);
            if h.is_empty() {
                "ssh-remote".to_string()
            } else {
                h.to_string()
            }
        }
        "diff_files" => {
            let remote = arg_str(args, &["remote_host", "host"]);
            if !remote.is_empty() {
                remote.to_string()
            } else {
                let other = arg_str(args, &["other_path", "local_path"]);
                if other.is_empty() {
                    "localhost".to_string()
                } else {
                    other.to_string()
                }
            }
        }
        "get_weather" => {
            let loc = arg_str(args, &["location", "city"]);
            if loc.is_empty() {
                "wttr.in · local".to_string()
            } else {
                format!("wttr.in · {loc}")
            }
        }
        "web_search" => {
            let q = arg_str(args, &["query", "q"]);
            if q.is_empty() {
                "duckduckgo".to_string()
            } else {
                q.to_string()
            }
        }
        "web_fetch" => {
            let url_str = arg_str(args, &["url"]);
            reqwest::Url::parse(url_str)
                .ok()
                .and_then(|u| u.host_str().map(str::to_string))
                .filter(|h| !h.is_empty())
                .unwrap_or_else(|| {
                    if url_str.is_empty() {
                        "web".to_string()
                    } else {
                        url_str.to_string()
                    }
                })
        }
        "analyze_dir" | "find_largest_files" | "list_dir" | "read_file" | "write_new_file" => {
            let p = arg_str(args, &["path", "dir", "directory"]);
            if p.is_empty() {
                ".".to_string()
            } else {
                p.to_string()
            }
        }
        "run_shell" => {
            let cwd = arg_str(args, &["cwd"]);
            if cwd.is_empty() {
                "localhost".to_string()
            } else {
                format!("localhost ({cwd})")
            }
        }
        _ => "localhost".to_string(),
    };
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    cap_chars(&collapsed, 80)
}

fn redact_value_for_trace(val: &Value) -> Value {
    match val {
        Value::Object(map) => {
            let mut out = serde_json::Map::with_capacity(map.len());
            for (k, v) in map {
                let lower = k.to_ascii_lowercase();
                if lower.contains("pass")
                    || lower.contains("secret")
                    || lower.contains("token")
                    || lower.contains("key")
                    || lower.contains("auth")
                {
                    out.insert(k.clone(), Value::String("[REDACTED]".to_string()));
                } else {
                    out.insert(k.clone(), redact_value_for_trace(v));
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(redact_value_for_trace).collect()),
        other => other.clone(),
    }
}

/// Formats sanitized compact JSON arguments (redacting secrets) capped at 800 UTF-8 chars.
pub fn format_args_preview(args: &Value) -> String {
    if args.is_null() || args.as_object().is_some_and(|m| m.is_empty()) {
        return String::new();
    }
    let redacted = redact_value_for_trace(args);
    let raw = serde_json::to_string_pretty(&redacted).unwrap_or_default();
    if raw.chars().count() <= MAX_TRACE_ARGS_CHARS {
        return raw;
    }
    let mut clipped = String::with_capacity(MAX_TRACE_ARGS_CHARS + 16);
    for (i, ch) in raw.chars().enumerate() {
        if i >= MAX_TRACE_ARGS_CHARS {
            break;
        }
        clipped.push(ch);
    }
    clipped.push_str("\n…[truncated]");
    clipped
}

/// Caps raw tool output for instant Holotable inspection and reports total byte count.
pub fn truncate_trace_output_preview(raw: &str) -> (String, usize, bool) {
    let total_bytes = raw.len();
    let trimmed = raw.trim_end();
    let char_count = trimmed.chars().count();
    if char_count <= MAX_TRACE_OUTPUT_CHARS {
        return (trimmed.to_string(), total_bytes, false);
    }
    let mut out = String::with_capacity(MAX_TRACE_OUTPUT_CHARS + 32);
    for (i, ch) in trimmed.chars().enumerate() {
        if i >= MAX_TRACE_OUTPUT_CHARS {
            break;
        }
        out.push(ch);
    }
    out.push_str("\n…[truncated]");
    (out, total_bytes, true)
}

/// Returns `true` when a Holotable trace node is actively preparing, executing, or waiting on input.
pub fn is_trace_node_active(status: &str) -> bool {
    matches!(
        status,
        "preparing" | "running" | "awaiting_approval" | "awaiting_password"
    )
}

/// Extracts all parsed `ToolTraceNode` vectors from fenced ```` ```hyprpilot-trace ```` blocks in `text`.
pub fn parse_tool_trace_blocks(text: &str) -> Vec<ToolTraceNode> {
    let mut nodes = Vec::new();
    let mut in_trace = false;
    let mut buf = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if in_trace {
            if trimmed == "```" {
                in_trace = false;
                if let Ok(parsed) = serde_json::from_str::<Vec<ToolTraceNode>>(&buf) {
                    nodes.extend(parsed);
                }
                buf.clear();
            } else {
                buf.push_str(line);
                buf.push('\n');
            }
        } else if line.trim_start().starts_with("```hyprpilot-trace") {
            in_trace = true;
            buf.clear();
        }
    }
    nodes
}

/// Formats persisted execution metadata as a private-to-the-UI Markdown block.
pub fn format_tool_trace_block(nodes: &[ToolTraceNode]) -> Option<String> {
    if nodes.is_empty() {
        return None;
    }
    let json = serde_json::to_string_pretty(nodes).ok()?;
    Some(format!("\n\n```hyprpilot-trace\n{json}\n```\n"))
}

/// Removes rendered execution metadata before conversation history is sent to a model.
pub fn strip_tool_trace_blocks(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut in_trace = false;
    let mut found_trace = false;
    for line in text.split_inclusive('\n') {
        if in_trace {
            if line.trim() == "```" {
                in_trace = false;
            }
        } else if line.trim_start().starts_with("```hyprpilot-trace") {
            in_trace = true;
            found_trace = true;
        } else {
            output.push_str(line);
        }
    }
    if found_trace {
        output.trim().to_string()
    } else {
        text.to_string()
    }
}

/// Result of attempting to run a tool before or after interactive prompts.
#[derive(Debug, Clone)]
pub enum ToolOutcome {
    /// Tool completed (succeeded or failed gracefully) with text to feed back to the model.
    Completed { ok: bool, output: String },
    /// SSH host requires an interactive password before retrying.
    NeedsSshPassword {
        host: String,
        prompt_key: String,
        retry: bool,
        prompt: String,
    },
}

/// Returns `true` when `tool_name` is one of the built-in read-only live web tools.
pub fn is_web_tool(tool_name: &str) -> bool {
    matches!(tool_name, "get_weather" | "web_search" | "web_fetch")
}

struct BuiltinToolSpec {
    name: &'static str,
    description: &'static str,
    properties: Value,
    required: &'static [&'static str],
}

fn build_tool_schema(properties: Value, required: &[&str]) -> Value {
    let mut schema = serde_json::json!({
        "type": "object",
        "properties": properties,
    });
    if !required.is_empty() {
        schema["required"] = serde_json::json!(required);
    }
    schema
}

fn builtin_tool_specs(allow_system: bool, allow_web: bool) -> Vec<BuiltinToolSpec> {
    let mut specs = Vec::new();
    if allow_web {
        specs.push(BuiltinToolSpec {
            name: "get_weather",
            description: "Fetch current weather and forecast for a city (or leave empty for local IP weather).",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "location": { "type": "string", "description": "City or place name; empty for local weather." }
            }),
            required: &[],
        });
        specs.push(BuiltinToolSpec {
            name: "web_search",
            description: "Search the web for real-time news, releases, and documentation.",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "query": { "type": "string", "description": "Search query." },
                "max_results": { "type": "integer", "description": "Maximum number of results to return." }
            }),
            required: &["query"],
        });
        specs.push(BuiltinToolSpec {
            name: "web_fetch",
            description: "Fetch and extract readable text from a public HTTP(S) webpage.",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "url": { "type": "string", "description": "Public HTTP(S) URL to fetch." },
                "max_chars": { "type": "integer", "description": "Maximum characters to return." }
            }),
            required: &["url"],
        });
    }
    if allow_system {
        specs.push(BuiltinToolSpec {
            name: "analyze_dir",
            description: "Fast recursive directory inventory with file counts, sizes, type breakdown, date ranges, and largest files.",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "path": { "type": "string", "description": "Directory path (defaults to current directory)." },
                "recursive": { "type": "boolean", "description": "Scan subdirectories recursively." },
                "top_files": { "type": "integer", "description": "Number of largest files to list." }
            }),
            required: &[],
        });
        specs.push(BuiltinToolSpec {
            name: "find_largest_files",
            description: "Fast native scan for the largest files under a directory.",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "path": { "type": "string", "description": "Directory path (defaults to ~)." },
                "limit": { "type": "integer", "description": "Maximum number of files to return." }
            }),
            required: &[],
        });
        specs.push(BuiltinToolSpec {
            name: "list_dir",
            description: "List directory entries with sizes and modified dates.",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "path": { "type": "string", "description": "Directory path (defaults to current directory)." },
                "max_entries": { "type": "integer", "description": "Maximum entries to list." }
            }),
            required: &[],
        });
        specs.push(BuiltinToolSpec {
            name: "read_file",
            description: "Read a slice of lines from a local text file.",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "path": { "type": "string", "description": "Path to the local file." },
                "start_line": { "type": "integer", "description": "1-based starting line number." },
                "max_lines": { "type": "integer", "description": "Maximum number of lines to read." }
            }),
            required: &["path"],
        });
        specs.push(BuiltinToolSpec {
            name: "write_new_file",
            description: "Write a new local file (overwriting an existing file requires user approval).",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "path": { "type": "string", "description": "Destination file path." },
                "content": { "type": "string", "description": "Full file content to write." }
            }),
            required: &["path", "content"],
        });
        specs.push(BuiltinToolSpec {
            name: "diff_files",
            description: "Compute a unified diff between two local files or a local file and a remote SSH file.",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "local_path": { "type": "string", "description": "Path to the local file." },
                "other_path": { "type": "string", "description": "Path to the second local or remote file." },
                "remote_host": { "type": "string", "description": "Optional SSH user@host for the second file." }
            }),
            required: &["local_path", "other_path"],
        });
        specs.push(BuiltinToolSpec {
            name: "ssh_read_file",
            description: "Read a file on a remote host over SSH.",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "host": { "type": "string", "description": "SSH target (user@host)." },
                "remote_path": { "type": "string", "description": "Remote file path." }
            }),
            required: &["host", "remote_path"],
        });
        specs.push(BuiltinToolSpec {
            name: "ssh_run",
            description: "Execute a shell command on a remote host over SSH (mutating commands require user approval).",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "host": { "type": "string", "description": "SSH target (user@host)." },
                "command": { "type": "string", "description": "Shell command to run remotely." }
            }),
            required: &["host", "command"],
        });
        specs.push(BuiltinToolSpec {
            name: "run_shell",
            description: "Execute a local shell command (mutating commands require user approval).",
            properties: serde_json::json!({
                "purpose": { "type": "string", "description": "Short user-facing task description." },
                "command": { "type": "string", "description": "Shell command to execute." },
                "cwd": { "type": "string", "description": "Optional working directory." }
            }),
            required: &["command"],
        });
    }
    specs
}

/// Returns OpenAI-compatible `tools` definitions for the currently enabled tool policy.
pub fn openai_tool_definitions(allow_system: bool, allow_web: bool) -> Vec<Value> {
    openai_tool_definitions_with_mcp(allow_system, allow_web, &[])
}

/// Returns OpenAI-compatible `tools` definitions including connected MCP tools.
pub fn openai_tool_definitions_with_mcp(
    allow_system: bool,
    allow_web: bool,
    mcp_tools: &[crate::mcp::McpToolInfo],
) -> Vec<Value> {
    let mut tools: Vec<Value> = builtin_tool_specs(allow_system, allow_web)
        .into_iter()
        .map(|spec| {
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": spec.name,
                    "description": spec.description,
                    "parameters": build_tool_schema(spec.properties, spec.required),
                }
            })
        })
        .collect();
    for m in mcp_tools {
        tools.push(serde_json::json!({
            "type": "function",
            "function": {
                "name": m.qualified_name,
                "description": m.description,
                "parameters": crate::mcp::normalize_input_schema(Some(m.input_schema.clone())),
            }
        }));
    }
    tools
}

/// Returns Anthropic `tools` definitions (`input_schema`) for the currently enabled tool policy.
pub fn anthropic_tool_definitions(allow_system: bool, allow_web: bool) -> Vec<Value> {
    anthropic_tool_definitions_with_mcp(allow_system, allow_web, &[])
}

/// Returns Anthropic `tools` definitions (`input_schema`) including connected MCP tools.
pub fn anthropic_tool_definitions_with_mcp(
    allow_system: bool,
    allow_web: bool,
    mcp_tools: &[crate::mcp::McpToolInfo],
) -> Vec<Value> {
    let mut tools: Vec<Value> = builtin_tool_specs(allow_system, allow_web)
        .into_iter()
        .map(|spec| {
            serde_json::json!({
                "name": spec.name,
                "description": spec.description,
                "input_schema": build_tool_schema(spec.properties, spec.required),
            })
        })
        .collect();
    for m in mcp_tools {
        tools.push(serde_json::json!({
            "name": m.qualified_name,
            "description": m.description,
            "input_schema": crate::mcp::normalize_input_schema(Some(m.input_schema.clone())),
        }));
    }
    tools
}

/// Returns Gemini `functionDeclarations` items (`parameters`) for the currently enabled tool policy.
pub fn gemini_tool_definitions(allow_system: bool, allow_web: bool) -> Vec<Value> {
    gemini_tool_definitions_with_mcp(allow_system, allow_web, &[])
}

/// Returns Gemini `functionDeclarations` items (`parameters`) including connected MCP tools.
pub fn gemini_tool_definitions_with_mcp(
    allow_system: bool,
    allow_web: bool,
    mcp_tools: &[crate::mcp::McpToolInfo],
) -> Vec<Value> {
    let mut tools: Vec<Value> = builtin_tool_specs(allow_system, allow_web)
        .into_iter()
        .map(|spec| {
            serde_json::json!({
                "name": spec.name,
                "description": spec.description,
                "parameters": build_tool_schema(spec.properties, spec.required),
            })
        })
        .collect();
    for m in mcp_tools {
        tools.push(serde_json::json!({
            "name": m.qualified_name,
            "description": m.description,
            "parameters": crate::mcp::normalize_input_schema(Some(m.input_schema.clone())),
        }));
    }
    tools
}

/// Formats a native function call into canonical HyprPilot `<tool_call>` XML, lifting any
/// top-level `"purpose"` argument out of `"args"` so trace metadata stays separate.
pub fn format_canonical_tool_call_xml(name: &str, args: &Value) -> String {
    let mut purpose: Option<String> = None;
    let clean_args = match args {
        Value::Object(map) => {
            let mut copy = map.clone();
            if let Some(p) = copy
                .remove("purpose")
                .and_then(|v| v.as_str().map(str::to_string))
            {
                let trimmed = p.trim();
                if !trimmed.is_empty() {
                    purpose = Some(trimmed.chars().take(180).collect());
                }
            }
            Value::Object(copy)
        }
        other => other.clone(),
    };
    let mut payload = serde_json::Map::new();
    payload.insert("tool".to_string(), Value::String(name.trim().to_string()));
    if let Some(p) = purpose {
        payload.insert("purpose".to_string(), Value::String(p));
    }
    payload.insert("args".to_string(), clean_args);
    let json = serde_json::to_string(&Value::Object(payload)).unwrap_or_else(|_| "{}".into());
    format!("\n<tool_call>\n{json}\n</tool_call>\n")
}

/// System prompt instructions for live Web Browsing (`get_weather`, `web_search`, `web_fetch`).
pub fn web_tools_system_prompt() -> String {
    "You have live, read-only web tools to look up real-time information.\n\
     When the user asks for current weather, forecasts, news, live prices, recent releases, \
     or a public webpage (`https://...`), emit ONE `<tool_call>` block containing valid JSON, \
     then STOP and wait for `<tool_result>`:\n\
     <tool_call>\n\
     {\"tool\": \"get_weather\", \"args\": {\"location\": \"Lahore\"}}\n\
     </tool_call>\n\n\
     Live web tools:\n\
     1. `get_weather` — `{\"location\": \"city or empty for local IP weather\"}`\n\
     2. `web_search` — `{\"query\": \"latest Hyprland release\", \"max_results\": 5}`\n\
     3. `web_fetch` — `{\"url\": \"https://example.com/article\", \"max_chars\": 8000}`\n\n\
     Rules:\n\
     - Include a short user-facing `purpose` string with each tool call; describe the task, not hidden reasoning.\n\
     - If native function/tool calling is provided by the API, you may call the declared tools directly instead of XML tags.\n\
     - Never say you lack internet access or guess real-time weather/facts when these tools are available.\n\
     - Cite sources cleanly when summarizing fetched results, and state honestly if a web call fails.\n\
     - Unless System Agent Mode instructions are also present below, ONLY these 3 web tools exist — never call `run_shell`, `read_file`, `list_dir`, or `ssh_run` when System Agent Mode is off (instead give the user a copyable command or ask them to enable Agent Mode with Alt+A)."
        .to_string()
}

/// System prompt appended when **Agent Mode** is enabled, tailored to the detected OS.
pub fn agent_system_prompt() -> String {
    agent_system_prompt_for(crate::context::detect_environment())
}

/// OS-specialized System Agent Mode prompt.
pub fn agent_system_prompt_for(env: &crate::context::RuntimeEnvironment) -> String {
    let home = dirs::home_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "~".to_string());
    let (shell_example, diff_example, shell_desc) = match env.os_family {
        "windows" => (
            "Get-Process | Sort-Object WorkingSet64 -Descending | Select-Object -First 10 Name,Id",
            "~/Downloads/app.conf",
            "Windows PowerShell (`run_shell` executes PowerShell commands cleanly)",
        ),
        "macos" => (
            "sw_vers && df -h ~",
            "~/Downloads/app.conf",
            "macOS shell (`zsh`/`bash`)",
        ),
        _ => (
            "wg show; ip -br link show",
            "~/Downloads/voipmonitor.conf",
            "Linux shell (`bash`)",
        ),
    };
    format!(
        "You are running inside HyprPilot **System Agent Mode** on `{}` ({}, desktop: `{}`, home: `{home}`).\n\
         You have real tools to inspect the local system via {shell_desc}, find large files, read/create files, \
         run shell commands, and inspect or diff files over SSH.\n\n\
         When you need live system data or want to perform an action, output ONE tool call wrapped \
         in exact `<tool_call>` tags containing valid JSON, then STOP and wait for `<tool_result>`:\n\
         <tool_call>\n\
         {{\"tool\": \"TOOL_NAME\", \"args\": {{ ... }}}}\n\
         </tool_call>\n\n\
         Available tools:\n\
         1. `find_largest_files` — `{{\"path\": \"~\", \"limit\": 20}}` (fast native cross-platform scan for largest files)\n\
         2. `analyze_dir` — `{{\"path\": \"~/Downloads\", \"recursive\": true, \"top_files\": 10}}` (fast native inventory: total files/sizes, per-file-type breakdown, date ranges, and largest files)\n\
         3. `list_dir` — `{{\"path\": \"~/Downloads\", \"max_entries\": 100}}` (lists items with sizes and dates)\n\
         4. `read_file` — `{{\"path\": \"{diff_example}\", \"start_line\": 1, \"max_lines\": 250}}`\n\
         5. `write_new_file` — `{{\"path\": \"~/notes.txt\", \"content\": \"...\"}}` (auto-runs for new files; asks approval to overwrite)\n\
         6. `ssh_read_file` — `{{\"host\": \"user@host\", \"remote_path\": \"~/config.conf\"}}`\n\
         7. `diff_files` — `{{\"local_path\": \"{diff_example}\", \"other_path\": \"~/other.conf\", \"remote_host\": \"user@host\"}}` (omit `remote_host` for two local files)\n\
         8. `ssh_run` — `{{\"host\": \"user@host\", \"command\": \"uname -a\"}}`\n\
         9. `run_shell` — `{{\"command\": \"{shell_example}\", \"cwd\": \"~\"}}`\n\n\
         Rules:\n\
         - Include a short user-facing `purpose` string with each tool call; describe the task, not hidden reasoning.\n\
         - If native function/tool calling is provided by the API, you may call the declared tools directly instead of XML tags.\n\
         - Always put arguments inside the `\"args\"` object.\n\
         - Never tell the user to run a command themselves when a tool can do it for you.\n\
         - Prefer dedicated tools (`analyze_dir`, `find_largest_files`, `diff_files`, `ssh_read_file`, `read_file`) over raw `run_shell` when they fit. For directory summaries by file type, counts, sizes, and date ranges, always call `analyze_dir`.\n\
         - NEVER invent, guess, or fabricate command results! If a tool was blocked, rejected, or returned an error, tell the user honestly what failed instead of claiming a result.\n\
         - For diffs, present the result cleanly in a ```diff fenced code block plus a concise summary of key differences.\n\
         - After receiving `<tool_result>`, either call another tool if needed or give the final answer.",
        env.os_pretty, env.arch, env.desktop
    )
}

fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize> {
    let hb = haystack.as_bytes();
    let nb = needle_lower.as_bytes();
    if nb.is_empty() || hb.len() < nb.len() {
        return None;
    }
    for i in 0..=hb.len() - nb.len() {
        if hb[i..i + nb.len()].eq_ignore_ascii_case(nb) {
            return Some(i);
        }
    }
    None
}

fn find_next_tool_call_span(text: &str) -> Option<(usize, usize, usize, bool)> {
    // Returns (block_start, body_start, block_end, has_close) for `<tool_call...>...` or fenced ```tool_call.
    let mut best: Option<(usize, usize, usize, bool)> = None;

    let mut scan_offset = 0usize;
    while scan_offset < text.len() {
        let slice = &text[scan_offset..];
        let Some(rel_start) = find_ci(slice, "<tool_call") else {
            break;
        };
        let abs_start = scan_offset + rel_start;
        let after_tag = &text[abs_start + "<tool_call".len()..];
        let next_ch = after_tag.chars().next();
        if !matches!(next_ch, Some('>') | Some(' ') | Some('\t') | Some('\n') | Some('\r')) {
            scan_offset = abs_start + "<tool_call".len();
            continue;
        }
        let Some(open_end) = after_tag.find('>') else {
            break;
        };
        let body_start = abs_start + "<tool_call".len() + open_end + 1;
        let after_open = &text[body_start..];
        if let Some(close_rel) = find_ci(after_open, "</tool_call>") {
            best = Some((
                abs_start,
                body_start,
                body_start + close_rel + "</tool_call>".len(),
                true,
            ));
        } else {
            best = Some((abs_start, body_start, text.len(), false));
        }
        break;
    }

    if let Some(f_rel) = find_ci(text, "```tool_call") {
        let after_f = &text[f_rel + "```tool_call".len()..];
        let body_rel = after_f
            .find('\n')
            .map(|nl| nl + 1)
            .unwrap_or(0);
        let body_start = f_rel + "```tool_call".len() + body_rel;
        let after_body = &text[body_start..];
        let candidate = if let Some(end_rel) = after_body.find("```") {
            (f_rel, body_start, body_start + end_rel + 3, true)
        } else {
            (f_rel, body_start, text.len(), false)
        };
        if best.is_none_or(|b| candidate.0 < b.0) {
            best = Some(candidate);
        }
    }

    best
}

fn parse_tool_json_body(raw: &str) -> Option<ToolCall> {
    let trimmed = raw.trim();
    let cleaned = if trimmed.starts_with("```") {
        let after_open = trimmed.trim_start_matches('`');
        let body = after_open
            .find('\n')
            .map(|nl| &after_open[nl + 1..])
            .unwrap_or(after_open);
        body.trim().trim_end_matches("```").trim()
    } else {
        trimmed
    };
    let Value::Object(obj) = serde_json::from_str::<Value>(cleaned).ok()? else {
        return None;
    };
    let tool = obj
        .get("tool")
        .or_else(|| obj.get("name"))
        .or_else(|| obj.get("function"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if tool.is_empty() {
        return None;
    }
    let purpose = obj
        .get("purpose")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .map(|s| s.chars().take(180).collect::<String>());
    let mut merged = serde_json::Map::new();
    if let Some(a) = obj
        .get("args")
        .or_else(|| obj.get("arguments"))
        .or_else(|| obj.get("parameters"))
    {
        match a {
            Value::Object(m) => {
                for (k, v) in m {
                    merged.insert(k.clone(), v.clone());
                }
            }
            Value::String(s) => {
                if let Ok(Value::Object(m)) = serde_json::from_str::<Value>(s) {
                    for (k, v) in m {
                        merged.insert(k, v);
                    }
                } else if !s.trim().is_empty() {
                    merged.insert("command".to_string(), Value::String(s.clone()));
                }
            }
            _ => {}
        }
    }
    for (k, v) in &obj {
        if !matches!(
            k.as_str(),
            "tool" | "name" | "function" | "args" | "arguments" | "parameters" | "purpose" | "reason"
        ) {
            merged.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    Some(ToolCall {
        tool,
        args: Value::Object(merged),
        purpose,
    })
}

/// Extracts all `<tool_call>...</tool_call>` (and fenced ```` ```tool_call ````) JSON blocks
/// from an assistant response.
///
/// Tolerates common LLM formatting variations:
/// - `tool`, `name`, or `function` for the tool identifier
/// - `args`, `arguments`, or `parameters` as an object (or stringified JSON)
/// - `<tool_call ...>` attributes, case-insensitive tags, or unclosed trailing `<tool_call>` at EOF
/// - top-level arguments placed next to `tool` (e.g. `{"tool": "run_shell", "command": "wg show"}`)
pub fn parse_tool_calls(text: &str) -> Vec<ToolCall> {
    let mut calls = Vec::new();
    let mut offset = 0usize;
    while offset < text.len() {
        let Some((_start, body_start, block_end, has_close)) =
            find_next_tool_call_span(&text[offset..])
        else {
            break;
        };
        let abs_body_start = offset + body_start;
        let abs_block_end = offset + block_end;
        let body_end = if has_close {
            let slice = &text[abs_body_start..abs_block_end];
            if let Some(close_rel) = find_ci(slice, "</tool_call>") {
                abs_body_start + close_rel
            } else {
                abs_block_end.saturating_sub(3)
            }
        } else {
            abs_block_end
        };
        if let Some(call) = parse_tool_json_body(&text[abs_body_start..body_end]) {
            calls.push(call);
        }
        if !has_close || abs_block_end <= offset {
            break;
        }
        offset = abs_block_end;
    }
    calls
}

/// Extracts a string argument trying multiple common key aliases.
fn arg_str<'a>(args: &'a Value, keys: &[&str]) -> &'a str {
    for k in keys {
        if let Some(s) = args.get(*k).and_then(|v| v.as_str()) {
            if !s.trim().is_empty() {
                return s;
            }
        }
    }
    ""
}

/// Formats a compact, Claude-style Markdown summary of a completed tool call and its output
/// so the user can see exactly what ran and what the system returned.
pub fn format_tool_card_markdown(call: &ToolCall, status: &str, output: &str) -> String {
    let summary = summarize_tool_call(call).replace('`', "'");
    let (icon, label) = match status {
        "ok" => ("✓", "Ran"),
        "blocked" => ("⛔", "Blocked"),
        "rejected" => ("✕", "Rejected"),
        _ => ("✕", "Failed"),
    };
    let max_lines = if matches!(
        call.tool.as_str(),
        "diff_files" | "find_largest_files" | "get_weather" | "web_search" | "web_fetch"
    ) {
        24
    } else if call.tool == "analyze_dir" {
        28
    } else {
        10
    };
    let clean_out = output.trim();
    if clean_out.is_empty() {
        return format!("\n\n**{icon} {label}** · `{summary}`\n> *(no output)*\n");
    }
    let all_lines: Vec<&str> = clean_out.lines().collect();
    let total = all_lines.len();
    let mut preview = all_lines
        .iter()
        .take(max_lines)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    if preview.len() > 900 {
        let mut cut = 900;
        while cut > 0 && !preview.is_char_boundary(cut) {
            cut -= 1;
        }
        preview.truncate(cut);
        preview.push_str("…");
    }
    if total > max_lines {
        preview.push_str(&format!("\n… (+{} more lines)", total - max_lines));
    }
    let fence_lang = if call.tool == "diff_files" && preview.contains("@@") {
        "diff"
    } else {
        "text"
    };
    let fence = if preview.contains("```") { "````" } else { "```" };
    format!("\n\n**{icon} {label}** · `{summary}`\n{fence}{fence_lang}\n{preview}\n{fence}\n")
}

/// Removes `<tool_call>...</tool_call>` (and fenced ```` ```tool_call ````) blocks when
/// presenting clean assistant prose.
pub fn strip_tool_calls(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut offset = 0usize;
    while offset < text.len() {
        let Some((rel_start, _body_start, rel_end, has_close)) =
            find_next_tool_call_span(&text[offset..])
        else {
            out.push_str(&text[offset..]);
            break;
        };
        out.push_str(&text[offset..offset + rel_start]);
        if !has_close {
            break;
        }
        offset += rel_end;
    }
    out.trim().to_string()
}

/// Expands a leading `~` or `~/` to the user's home directory.
pub fn expand_local_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if trimmed == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    }
    if let Some(rest) = trimmed.strip_prefix("~/").or_else(|| trimmed.strip_prefix("~\\")) {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(trimmed)
}

/// Classifies a shell command into [`CommandRisk::Blocked`], [`CommandRisk::AutoAllow`],
/// or [`CommandRisk::NeedsApproval`] using default local context.
pub fn classify_shell_command(cmd: &str) -> CommandRisk {
    classify_shell_command_in(cmd, None, false)
}

/// Context-aware shell command classifier.
///
/// Tracks `cd` across chained segments so local new-file creation (`echo hi > new.txt`,
/// `cat <<'EOF' > new.txt ...`, `mkdir`, `touch`) auto-allows when creating brand-new
/// files/directories outside protected system or sensitive user-config locations, while
/// still requiring approval for overwrites, mutations, shell substitutions, and remote writes.
pub fn classify_shell_command_in(
    cmd: &str,
    base_cwd: Option<&Path>,
    is_remote: bool,
) -> CommandRisk {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return CommandRisk::Blocked("Empty command".into());
    }
    let lower = trimmed.to_lowercase();
    let normalized = lower.split_whitespace().collect::<Vec<_>>().join(" ");

    // 1. Hard-blocked catastrophic commands — NEVER run, NEVER offer approval.
    if normalized.contains(":(){ :|:& };:") || normalized.contains("format c:") {
        return CommandRisk::Blocked("Destructive system command is permanently blocked".into());
    }
    if normalized.contains("dd ") && normalized.contains("of=/dev/") {
        return CommandRisk::Blocked("Raw block device writes via dd are permanently blocked".into());
    }
    if normalized.contains(">/dev/sd")
        || normalized.contains("> /dev/sd")
        || normalized.contains(">/dev/nvme")
        || normalized.contains("> /dev/nvme")
        || normalized.contains(">/dev/vd")
        || normalized.contains("> /dev/vd")
    {
        return CommandRisk::Blocked("Direct writes to block devices are permanently blocked".into());
    }
    if is_catastrophic_rm(&lower) {
        return CommandRisk::Blocked(
            "Catastrophic recursive deletion targeting `/`, `/*`, or `~` is permanently blocked"
                .into(),
        );
    }
    if normalized.contains("chmod") && normalized.contains("-r") && normalized.contains(" 777 /") {
        return CommandRisk::Blocked("Recursive `chmod 777 /` is permanently blocked".into());
    }

    // Check every raw command segment (including inside `$(...)`, backticks, newlines, `&`)
    // for hard-blocked system binaries before stripping heredocs or checking allowlists.
    let raw_segments = split_shell_segments(trimmed);
    for seg in &raw_segments {
        if let Some(reason) = hard_blocked_binary_in_segment(seg) {
            return CommandRisk::Blocked(reason);
        }
    }

    // 2. Strip simple heredocs cleanly so file body lines are not evaluated as shell commands.
    let cmd_for_analysis = match strip_safe_heredocs(trimmed) {
        Ok(s) => s,
        Err(reason) => return CommandRisk::NeedsApproval(reason.into()),
    };

    // 3. Command/process substitution or backticks outside single quotes never auto-allow.
    if contains_shell_substitution(&cmd_for_analysis) {
        return CommandRisk::NeedsApproval(
            "Command contains shell substitution (`$(...)` / backticks / `<(...)`)".into(),
        );
    }

    let segments = split_shell_segments(&cmd_for_analysis);
    if segments.is_empty() {
        return CommandRisk::NeedsApproval("Could not parse command segments safely".into());
    }

    let mut effective_cwd = base_cwd
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));

    for seg in &segments {
        let cleaned_seg = match strip_and_check_redirections(seg, &effective_cwd, is_remote) {
            Ok(s) => s,
            Err(risk) => return risk,
        };
        let risk = classify_single_segment_in(&cleaned_seg, &effective_cwd, is_remote);
        if risk != CommandRisk::AutoAllow {
            return risk;
        }
        // Track directory changes across `&&`/`;` segments so relative new-file targets resolve accurately.
        let tokens = tokenize_shell_segment(&cleaned_seg);
        if tokens.first().is_some_and(|t| t.eq_ignore_ascii_case("cd")) {
            let target = tokens.get(1).map(|s| s.as_str()).unwrap_or("~");
            if !target.starts_with('-') && !has_unexpanded_shell_expr(target) {
                let expanded = expand_local_path(target);
                effective_cwd = if expanded.is_absolute() {
                    expanded
                } else {
                    effective_cwd.join(expanded)
                };
            }
        }
    }

    CommandRisk::AutoAllow
}

/// Returns `true` when an auto-allowed tool call can create or alter filesystem state
/// (used by the daemon to reset read-only duplicate detection after mutations).
pub fn tool_call_may_mutate_state(call: &ToolCall) -> bool {
    match call.tool.as_str() {
        "write_new_file" => true,
        "run_shell" | "ssh_run" => {
            let cmd = arg_str(&call.args, &["command", "cmd", "shell_command"]);
            if cmd.trim().is_empty() {
                return false;
            }
            if contains_output_redirection(cmd) {
                return true;
            }
            for seg in split_shell_segments(cmd) {
                let tokens = tokenize_shell_segment(&seg);
                let mut idx = 0;
                while idx < tokens.len()
                    && tokens[idx].contains('=')
                    && !tokens[idx].starts_with('-')
                {
                    idx += 1;
                }
                if let Some(prog_raw) = tokens.get(idx) {
                    let prog = Path::new(prog_raw)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(prog_raw)
                        .to_lowercase();
                    if matches!(prog.as_str(), "mkdir" | "touch") {
                        return true;
                    }
                }
            }
            false
        }
        _ => false,
    }
}

fn normalize_lexical_path(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push(comp.as_os_str());
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        out
    }
}

fn is_protected_system_path(path: &Path) -> bool {
    let abs = if path.is_absolute() {
        normalize_lexical_path(path)
    } else {
        let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        normalize_lexical_path(&base.join(path))
    };

    #[cfg(unix)]
    {
        const PROTECTED_PREFIXES: &[&str] = &[
            "/etc",
            "/usr",
            "/bin",
            "/sbin",
            "/boot",
            "/lib",
            "/lib64",
            "/sys",
            "/proc",
            "/dev",
            "/root",
            "/var/lib",
            "/var/spool",
            "/opt",
        ];
        if PROTECTED_PREFIXES
            .iter()
            .any(|p| abs.starts_with(Path::new(p)))
        {
            return true;
        }
    }
    #[cfg(windows)]
    {
        let lower = abs.to_string_lossy().to_ascii_lowercase().replace('/', "\\");
        const WIN_PREFIXES: &[&str] = &[
            "c:\\windows",
            "c:\\program files",
            "c:\\program files (x86)",
            "c:\\programdata",
        ];
        if WIN_PREFIXES.iter().any(|p| lower.starts_with(p)) {
            return true;
        }
    }

    if let Some(home) = dirs::home_dir() {
        let home_norm = normalize_lexical_path(&home);
        const SENSITIVE_HOME_REL: &[&str] = &[
            ".ssh",
            ".gnupg",
            ".bashrc",
            ".zshrc",
            ".profile",
            ".bash_profile",
            ".zprofile",
        ];
        for rel in SENSITIVE_HOME_REL {
            if abs.starts_with(home_norm.join(rel)) {
                return true;
            }
        }
    }
    false
}

fn has_unexpanded_shell_expr(s: &str) -> bool {
    s.contains('$') || s.contains('*') || s.contains('?') || s.contains('[')
}

fn strip_safe_heredocs(cmd: &str) -> std::result::Result<String, &'static str> {
    let mut out_lines: Vec<String> = Vec::new();
    let mut lines = cmd.lines();
    while let Some(line) = lines.next() {
        let Some((cleaned_header, delim, quoted, strip_tabs)) = parse_line_heredoc(line) else {
            out_lines.push(line.to_string());
            continue;
        };
        out_lines.push(cleaned_header);
        let mut closed = false;
        for body_line in lines.by_ref() {
            let candidate = if strip_tabs {
                body_line.trim_start_matches('\t')
            } else {
                body_line
            };
            if candidate == delim {
                closed = true;
                break;
            }
            if !quoted && (body_line.contains("$(") || body_line.contains('`')) {
                return Err("Unquoted heredoc body contains shell substitution");
            }
        }
        if !closed {
            return Err("Unclosed heredoc in command");
        }
    }
    Ok(out_lines.join("\n"))
}

fn parse_line_heredoc(line: &str) -> Option<(String, String, bool, bool)> {
    let bytes = line.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        #[cfg(unix)]
        if b == b'\\' && !in_single {
            i += 2;
            continue;
        }
        match b {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'<' if !in_single && !in_double && bytes.get(i + 1) == Some(&b'<') => {
                // Skip bash here-strings (`<<<`).
                if bytes.get(i + 2) == Some(&b'<') {
                    i += 3;
                    continue;
                }
                let mut pos = i + 2;
                let mut strip_tabs = false;
                if bytes.get(pos) == Some(&b'-') {
                    strip_tabs = true;
                    pos += 1;
                }
                while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
                    pos += 1;
                }
                if pos >= bytes.len() {
                    return None;
                }
                let (delim, quoted, end_pos) =
                    if bytes[pos] == b'\'' || bytes[pos] == b'"' {
                        let q = bytes[pos];
                        let start = pos + 1;
                        let mut end = start;
                        while end < bytes.len() && bytes[end] != q {
                            end += 1;
                        }
                        if end >= bytes.len() || end == start {
                            return None;
                        }
                        (line[start..end].to_string(), true, end + 1)
                    } else {
                        let start = pos;
                        let mut end = start;
                        while end < bytes.len()
                            && !bytes[end].is_ascii_whitespace()
                            && !matches!(bytes[end], b';' | b'|' | b'&' | b'>' | b'<')
                        {
                            end += 1;
                        }
                        if end == start {
                            return None;
                        }
                        (line[start..end].to_string(), false, end)
                    };
                let mut header = String::with_capacity(line.len());
                header.push_str(line[..i].trim_end());
                let rest = line[end_pos..].trim_start();
                if !rest.is_empty() {
                    if !header.is_empty() {
                        header.push(' ');
                    }
                    header.push_str(rest);
                }
                return Some((header, delim, quoted, strip_tabs));
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn tokenize_shell_segment(seg: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut in_tok = false;
    let mut chars = seg.chars().peekable();
    while let Some(c) = chars.next() {
        #[cfg(unix)]
        if c == '\\' && !in_single {
            if let Some(next) = chars.next() {
                cur.push(next);
                in_tok = true;
                continue;
            }
        }
        match c {
            '\'' if !in_double => {
                in_single = !in_single;
                in_tok = true;
            }
            '"' if !in_single => {
                in_double = !in_double;
                in_tok = true;
            }
            ch if ch.is_ascii_whitespace() && !in_single && !in_double => {
                if in_tok {
                    tokens.push(std::mem::take(&mut cur));
                    in_tok = false;
                }
            }
            ch => {
                cur.push(ch);
                in_tok = true;
            }
        }
    }
    if in_tok {
        tokens.push(cur);
    }
    tokens
}

fn strip_and_check_redirections(
    seg: &str,
    effective_cwd: &Path,
    is_remote: bool,
) -> std::result::Result<String, CommandRisk> {
    let mut out = String::with_capacity(seg.len());
    let chars: Vec<char> = seg.chars().collect();
    let mut in_single = false;
    let mut in_double = false;
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        #[cfg(unix)]
        if c == '\\' && !in_single {
            out.push(c);
            if let Some(&next) = chars.get(i + 1) {
                out.push(next);
                i += 2;
                continue;
            }
        }
        match c {
            '\'' if !in_double => {
                in_single = !in_single;
                out.push(c);
                i += 1;
            }
            '"' if !in_single => {
                in_double = !in_double;
                out.push(c);
                i += 1;
            }
            '>' if !in_single && !in_double => {
                // Check optional fd prefix (`1>`, `2>`, `&>`) already pushed into `out`.
                let fd_prefix = if out.ends_with('&')
                    && (out.len() == 1
                        || out.as_bytes()[out.len() - 2].is_ascii_whitespace())
                {
                    out.pop();
                    true
                } else if (out.ends_with('1') || out.ends_with('2'))
                    && (out.len() == 1
                        || out.as_bytes()[out.len() - 2].is_ascii_whitespace())
                {
                    out.pop();
                    true
                } else {
                    false
                };
                let _ = fd_prefix;

                // Handle `>>` append redirection.
                if chars.get(i + 1) == Some(&'>') {
                    i += 2;
                } else {
                    i += 1;
                }
                while i < chars.len() && chars[i].is_ascii_whitespace() {
                    i += 1;
                }
                let mut target = String::new();
                let mut t_single = false;
                let mut t_double = false;
                while i < chars.len() {
                    let tc = chars[i];
                    #[cfg(unix)]
                    if tc == '\\' && !t_single {
                        if let Some(&next) = chars.get(i + 1) {
                            target.push(next);
                            i += 2;
                            continue;
                        }
                    }
                    if tc == '\'' && !t_double {
                        t_single = !t_single;
                        i += 1;
                        continue;
                    }
                    if tc == '"' && !t_single {
                        t_double = !t_double;
                        i += 1;
                        continue;
                    }
                    if tc.is_ascii_whitespace() && !t_single && !t_double {
                        break;
                    }
                    target.push(tc);
                    i += 1;
                }

                // Harmless redirections (`>/dev/null`, `2>/dev/null`, `2>&1`, `1>&2`).
                if matches!(target.as_str(), "/dev/null" | "&1" | "&2") {
                    continue;
                }
                if is_remote {
                    return Err(CommandRisk::NeedsApproval(
                        "Remote output redirection may modify or overwrite remote files".into(),
                    ));
                }
                if target.is_empty() || has_unexpanded_shell_expr(&target) {
                    return Err(CommandRisk::NeedsApproval(
                        "Command redirects output to a dynamic or ambiguous target".into(),
                    ));
                }
                let expanded = expand_local_path(&target);
                let resolved = if expanded.is_absolute() {
                    expanded
                } else {
                    effective_cwd.join(expanded)
                };
                if is_protected_system_path(&resolved) {
                    return Err(CommandRisk::NeedsApproval(format!(
                        "Redirecting output to protected path `{}` requires approval",
                        resolved.display()
                    )));
                }
                if resolved.exists() {
                    return Err(CommandRisk::NeedsApproval(format!(
                        "Redirecting output overwrites existing file `{}`",
                        resolved.display()
                    )));
                }
                out.push(' ');
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }

    Ok(out.trim().to_string())
}

fn hard_blocked_binary_in_segment(seg: &str) -> Option<String> {
    let tokens: Vec<&str> = seg.split_whitespace().collect();
    let mut idx = 0;
    while idx < tokens.len() {
        let t = tokens[idx];
        if t.contains('=') && !t.starts_with('-') {
            idx += 1;
            continue;
        }
        let base = Path::new(t.trim_start_matches('\\'))
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(t)
            .to_lowercase();
        if matches!(base.as_str(), "sudo" | "command" | "env" | "nohup" | "time") {
            idx += 1;
            // Skip flags belonging to sudo/env (e.g. `sudo -u root`)
            while idx < tokens.len() && tokens[idx].starts_with('-') {
                let flag = tokens[idx];
                idx += 1;
                if matches!(flag, "-u" | "-g" | "-C") && idx < tokens.len() {
                    idx += 1;
                }
            }
            continue;
        }
        if base == "mkfs" || base.starts_with("mkfs.") {
            return Some("Filesystem formatting (mkfs) is permanently blocked".into());
        }
        return match base.as_str() {
            "wipefs" => Some("Disk signature wiping (wipefs) is permanently blocked".into()),
            "fdisk" | "parted" | "sfdisk" => {
                Some("Disk partitioning is permanently blocked".into())
            }
            "shred" => Some("Destructive file shredding is permanently blocked".into()),
            "shutdown" | "poweroff" | "halt" => {
                Some("System shutdown/halt is permanently blocked".into())
            }
            "reboot" => Some("System reboot is permanently blocked".into()),
            "init" if matches!(tokens.get(idx + 1).copied(), Some("0" | "6")) => {
                Some("System halt/reboot via init is permanently blocked".into())
            }
            _ => None,
        };
    }
    None
}

fn contains_shell_substitution(cmd: &str) -> bool {
    let mut in_single = false;
    let bytes = cmd.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' && !in_single {
            i += 2;
            continue;
        }
        if b == b'\'' {
            in_single = !in_single;
            i += 1;
            continue;
        }
        if !in_single {
            if b == b'`' {
                return true;
            }
            if (b == b'$' || b == b'<' || b == b'>') && bytes.get(i + 1) == Some(&b'(') {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn is_catastrophic_rm(normalized: &str) -> bool {
    // Also inspect inside $(...) / backticks by normalizing substitution wrappers into separators
    let flattened = normalized
        .replace("$(", ";")
        .replace(')', ";")
        .replace('`', ";");
    for seg in split_shell_segments(&flattened) {
        let tokens: Vec<&str> = seg.split_whitespace().collect();
        let mut idx = 0;
        while idx < tokens.len() {
            let t = tokens[idx];
            if t.contains('=') && !t.starts_with('-') {
                idx += 1;
                continue;
            }
            let base = Path::new(t.trim_start_matches('\\'))
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(t);
            if matches!(base, "sudo" | "command" | "env") {
                idx += 1;
                while idx < tokens.len() && tokens[idx].starts_with('-') {
                    let flag = tokens[idx];
                    idx += 1;
                    if matches!(flag, "-u" | "-g") && idx < tokens.len() {
                        idx += 1;
                    }
                }
                continue;
            }
            break;
        }
        let Some(&prog_raw) = tokens.get(idx) else {
            continue;
        };
        let prog = Path::new(prog_raw.trim_start_matches('\\'))
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(prog_raw);
        if prog != "rm" {
            continue;
        }
        let mut has_recursive = false;
        let mut targets = Vec::new();
        for tok in &tokens[idx + 1..] {
            if tok.starts_with('-') {
                if tok.contains('r') || *tok == "--recursive" {
                    has_recursive = true;
                }
            } else {
                targets.push(*tok);
            }
        }
        if has_recursive {
            for t in targets {
                let clean = t.trim_matches(|c| c == '"' || c == '\'');
                let collapsed = if clean.chars().all(|c| c == '/') && !clean.is_empty() {
                    "/"
                } else {
                    clean
                };
                if matches!(
                    collapsed,
                    "/" | "/*" | "~" | "~/" | "~/*" | "$home" | "$home/" | "$home/*" | "${home}" | "${home}/*" | "." | ".." | "*"
                ) {
                    return true;
                }
            }
        }
    }
    false
}

fn contains_output_redirection(cmd: &str) -> bool {
    let mut in_single = false;
    let mut in_double = false;
    let bytes = cmd.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        #[cfg(unix)]
        if b == b'\\' && !in_single {
            i += 2;
            continue;
        }
        match b {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'>' if !in_single && !in_double => {
                // Allow harmless `2>/dev/null` or `2>&1`
                let rest = cmd[i + 1..].trim_start();
                let is_stderr_null = i > 0
                    && bytes[i - 1] == b'2'
                    && (rest.starts_with("/dev/null") || rest.starts_with("&1"));
                if !is_stderr_null {
                    return true;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

fn split_shell_segments(cmd: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let chars: Vec<char> = cmd.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        #[cfg(unix)]
        if c == '\\' && !in_single {
            cur.push(c);
            if let Some(&next) = chars.get(i + 1) {
                cur.push(next);
                i += 2;
                continue;
            }
        }
        match c {
            '\'' if !in_double => {
                in_single = !in_single;
                cur.push(c);
            }
            '"' if !in_single => {
                in_double = !in_double;
                cur.push(c);
            }
            '|' | ';' | '\n' | '\r' if !in_single && !in_double => {
                if c == '|' && chars.get(i + 1) == Some(&'|') {
                    i += 1;
                }
                let t = cur.trim().to_string();
                if !t.is_empty() {
                    segments.push(t);
                }
                cur.clear();
            }
            '&' if !in_single && !in_double => {
                // Do not split `2>&1` redirection
                let prev_gt = i > 0 && chars[i - 1] == '>';
                if prev_gt {
                    cur.push(c);
                } else {
                    if chars.get(i + 1) == Some(&'&') {
                        i += 1;
                    }
                    let t = cur.trim().to_string();
                    if !t.is_empty() {
                        segments.push(t);
                    }
                    cur.clear();
                }
            }
            _ => cur.push(c),
        }
        i += 1;
    }
    let t = cur.trim().to_string();
    if !t.is_empty() {
        segments.push(t);
    }
    segments
}

fn classify_single_segment_in(seg: &str, effective_cwd: &Path, is_remote: bool) -> CommandRisk {
    let tokens = tokenize_shell_segment(seg);
    if tokens.is_empty() {
        return CommandRisk::AutoAllow;
    }
    // Skip leading env assignments like `LC_ALL=C` and harmless wrappers (`command`, `time`).
    let mut idx = 0;
    while idx < tokens.len() {
        let tok = tokens[idx].as_str();
        if tok.contains('=') && !tok.starts_with('-') {
            idx += 1;
            continue;
        }
        let base = Path::new(tok)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(tok)
            .to_lowercase();
        if matches!(base.as_str(), "command" | "time") {
            idx += 1;
            while idx < tokens.len() && tokens[idx].starts_with('-') {
                idx += 1;
            }
            continue;
        }
        break;
    }
    let Some(prog_raw) = tokens.get(idx).map(|s| s.as_str()) else {
        return CommandRisk::NeedsApproval("Unsupported shell expression".into());
    };
    let prog = Path::new(prog_raw)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(prog_raw)
        .to_lowercase();
    let args: Vec<&str> = tokens[idx + 1..].iter().map(|s| s.as_str()).collect();

    // `env` with no command arguments simply prints environment variables; `env rm ...` checks `rm`.
    if prog == "env" {
        if args.is_empty() || args.iter().all(|a| a.contains('=')) {
            return CommandRisk::AutoAllow;
        }
        return CommandRisk::NeedsApproval("`env` invokes another command".into());
    }

    // Simple local directory/file creation (non-protected paths only).
    if matches!(prog.as_str(), "mkdir" | "touch") {
        if is_remote {
            return CommandRisk::NeedsApproval(format!(
                "Remote `{prog_raw}` modifies the remote filesystem"
            ));
        }
        let targets: Vec<&str> = args
            .iter()
            .copied()
            .filter(|a| !a.starts_with('-'))
            .collect();
        if targets.is_empty() {
            return CommandRisk::NeedsApproval(format!("`{prog_raw}` has no target path"));
        }
        for t in targets {
            if has_unexpanded_shell_expr(t) {
                return CommandRisk::NeedsApproval(format!(
                    "`{prog_raw}` uses a dynamic or glob target `{t}`"
                ));
            }
            let expanded = expand_local_path(t);
            let resolved = if expanded.is_absolute() {
                expanded
            } else {
                effective_cwd.join(expanded)
            };
            if is_protected_system_path(&resolved) {
                return CommandRisk::NeedsApproval(format!(
                    "`{prog_raw}` targets protected path `{}`",
                    resolved.display()
                ));
            }
        }
        return CommandRisk::AutoAllow;
    }

    // Safe read-only `awk` / `gawk` / `mawk` (rejects inplace flags, `system`, `getline`, `>`, `|`).
    if matches!(prog.as_str(), "awk" | "gawk" | "mawk") {
        for a in &args {
            let lower_a = a.to_lowercase();
            if *a == "-i"
                || lower_a.starts_with("--include")
                || lower_a.contains("inplace")
                || lower_a.contains("system")
                || lower_a.contains("getline")
                || a.contains('>')
                || a.contains('|')
            {
                return CommandRisk::NeedsApproval(
                    "`awk` expression may execute commands or write files".into(),
                );
            }
        }
        return CommandRisk::AutoAllow;
    }

    // Check sub-commands that mutate even for otherwise read-only tools.
    if prog == "find" {
        for a in &args {
            if matches!(*a, "-delete" | "-exec" | "-execdir" | "-ok" | "-okdir") {
                return CommandRisk::NeedsApproval(format!("`find {a}` can modify or delete files"));
            }
        }
        return CommandRisk::AutoAllow;
    }
    if prog == "sed" {
        for a in &args {
            let clean = a.trim_matches(|c| c == '\'' || c == '"');
            if *a == "--in-place"
                || (a.starts_with('-') && !a.starts_with("--") && a.contains('i'))
                || clean.starts_with("w ")
                || clean.contains(";w ")
            {
                return CommandRisk::NeedsApproval("`sed` with in-place or write flag modifies files".into());
            }
        }
        return CommandRisk::AutoAllow;
    }
    if prog == "sort" {
        for a in &args {
            if *a == "-o" || a.starts_with("-o") || *a == "--output" || a.starts_with("--output=") {
                return CommandRisk::NeedsApproval("`sort -o` overwrites a file".into());
            }
        }
        return CommandRisk::AutoAllow;
    }
    if prog == "git" {
        let sub = args.first().copied().unwrap_or("");
        let rest = if args.is_empty() { &[][..] } else { &args[1..] };
        if matches!(
            sub,
            "status"
                | "diff"
                | "log"
                | "show"
                | "rev-parse"
                | "ls-files"
                | "blame"
                | "describe"
                | "rev-list"
                | "ls-tree"
                | "cat-file"
                | "shortlog"
                | "reflog"
        ) {
            return CommandRisk::AutoAllow;
        }
        if sub == "remote"
            && (rest.is_empty()
                || matches!(rest.first().copied(), Some("-v" | "--verbose" | "show")))
        {
            return CommandRisk::AutoAllow;
        }
        if sub == "branch"
            && (rest.is_empty()
                || rest.iter().all(|a| {
                    matches!(
                        *a,
                        "-a" | "--all"
                            | "-r"
                            | "--remotes"
                            | "-v"
                            | "-vv"
                            | "--list"
                            | "-l"
                            | "--show-current"
                            | "--merged"
                            | "--no-merged"
                    )
                }))
        {
            return CommandRisk::AutoAllow;
        }
        if sub == "tag"
            && (rest.is_empty() || matches!(rest.first().copied(), Some("-l" | "--list")))
        {
            return CommandRisk::AutoAllow;
        }
        return CommandRisk::NeedsApproval(format!("`git {sub}` may modify repository state"));
    }
    if prog == "tar" {
        let is_list = args.iter().any(|a| {
            *a == "--list"
                || (a.starts_with('-') && !a.starts_with("--") && a.contains('t'))
        });
        let is_mut = args.iter().any(|a| {
            matches!(*a, "--extract" | "--create" | "--append" | "--update" | "--delete")
                || (a.starts_with('-')
                    && !a.starts_with("--")
                    && (a.contains('x') || a.contains('c') || a.contains('r') || a.contains('u')))
        });
        if is_list && !is_mut {
            return CommandRisk::AutoAllow;
        }
        return CommandRisk::NeedsApproval("`tar` modifies or extracts files".into());
    }
    if prog == "unzip" {
        if args.iter().any(|a| *a == "-l" || *a == "-Z") {
            return CommandRisk::AutoAllow;
        }
        return CommandRisk::NeedsApproval("`unzip` extracts files".into());
    }
    if prog == "systemctl" {
        let sub = args.first().copied().unwrap_or("");
        if matches!(sub, "status" | "list-units" | "list-timers" | "is-active" | "is-enabled" | "cat") {
            return CommandRisk::AutoAllow;
        }
        return CommandRisk::NeedsApproval(format!("`systemctl {sub}` modifies system services"));
    }
    if prog == "wg" {
        let sub = args.first().copied().unwrap_or("show");
        if matches!(sub, "show" | "showconf") {
            return CommandRisk::AutoAllow;
        }
        return CommandRisk::NeedsApproval(format!("`wg {sub}` modifies WireGuard interfaces"));
    }
    if prog == "ip" {
        // Allow read-only `ip` queries (e.g. `ip addr`, `ip link show`, `ip -br a`, `ip route`)
        // while rejecting any mutating verbs (`add`, `del`, `set`, `change`, `replace`, `flush`).
        let mutating = args.iter().any(|a| {
            matches!(
                a.to_lowercase().as_str(),
                "add" | "del" | "delete" | "set" | "change" | "replace" | "flush" | "append" | "prepend"
            )
        });
        if !mutating {
            return CommandRisk::AutoAllow;
        }
        return CommandRisk::NeedsApproval("`ip` command modifies network configuration".into());
    }
    if prog == "nmcli" {
        let mutating = args.iter().any(|a| {
            matches!(
                a.to_lowercase().as_str(),
                "up" | "down" | "add" | "delete" | "modify" | "connect" | "disconnect" | "on" | "off" | "reload"
            )
        });
        if !mutating {
            return CommandRisk::AutoAllow;
        }
        return CommandRisk::NeedsApproval("`nmcli` command modifies network connections".into());
    }

    const READ_ONLY_BINS: &[&str] = &[
        "cd", "pushd", "popd", "true", "false", "test", "[", "[[", "export",
        "ls", "ll", "la", "dir", "pwd", "whoami", "id", "hostname", "uname", "uptime", "date",
        "cal", "cat", "tac", "rev", "head", "tail", "less", "more", "nl", "wc", "cut", "uniq",
        "tr", "paste", "join", "fold", "fmt", "column", "expand", "unexpand", "seq",
        "grep", "egrep", "fgrep", "rg", "ag", "zcat", "bzcat", "xzcat", "zgrep", "bzgrep",
        "xzgrep", "diff", "colordiff", "cmp", "comm",
        "du", "df", "free", "lsblk", "lscpu", "lspci", "lsusb", "lsmod", "lsattr", "lsof",
        "stat", "file", "which", "whereis", "type", "readlink", "realpath", "basename",
        "dirname", "tree", "fd", "bat", "jq", "yq", "ps", "pgrep", "ss", "netstat", "dig",
        "nslookup", "ping", "traceroute", "printenv", "echo", "printf", "journalctl", "dmesg",
        "md5sum", "sha256sum", "sha1sum", "b2sum", "cksum", "strings", "hexdump", "xxd", "od",
        "nproc", "arch", "groups", "getent", "ldd", "readelf", "nm", "objdump", "pkg-config",
        "hostnamectl", "timedatectl", "localectl", "lsb_release", "vmstat", "iostat", "zipinfo",
        "get-childitem", "get-content", "select-object", "sort-object", "measure-object",
        "where-object", "format-table", "get-process", "get-service", "get-netipaddress",
        "get-volume", "get-computerinfo", "ipconfig", "systeminfo", "tasklist",
        "sw_vers", "sysctl", "diskutil",
    ];
    if READ_ONLY_BINS.contains(&prog.as_str()) {
        return CommandRisk::AutoAllow;
    }

    CommandRisk::NeedsApproval(format!("`{prog_raw}` may modify or delete system state"))
}

/// Evaluates [`ToolCall`] risk respecting explicit feature policies (`allow_system`, `allow_web`).
pub fn classify_tool_call_with_policy(
    call: &ToolCall,
    allow_system: bool,
    allow_web: bool,
) -> CommandRisk {
    if is_web_tool(&call.tool) {
        if !allow_web {
            return CommandRisk::Blocked(
                "Live web browsing is disabled — enable Web Search (`Alt+W`) to allow live lookups"
                    .into(),
            );
        }
        return match call.tool.as_str() {
            "get_weather" => CommandRisk::AutoAllow,
            "web_search" => {
                let q = arg_str(&call.args, &["query", "q", "search"]);
                if q.trim().is_empty() {
                    CommandRisk::Blocked("Missing `query` argument for web_search".into())
                } else {
                    CommandRisk::AutoAllow
                }
            }
            "web_fetch" => {
                let u = arg_str(&call.args, &["url", "uri", "href"]);
                if let Err(e) = crate::web::validate_public_url(u) {
                    CommandRisk::Blocked(format!("Blocked URL: {e}"))
                } else {
                    CommandRisk::AutoAllow
                }
            }
            _ => CommandRisk::AutoAllow,
        };
    }
    if !allow_system {
        return CommandRisk::Blocked(
            "System Agent Mode is disabled — toggle Agent Mode (`Alt+A`) to run local/SSH tools"
                .into(),
        );
    }
    classify_tool_call(call)
}

/// Evaluates the risk of a [`ToolCall`] before executing it.
pub fn classify_tool_call(call: &ToolCall) -> CommandRisk {
    match call.tool.as_str() {
        "find_largest_files"
        | "analyze_dir"
        | "list_dir"
        | "read_file"
        | "ssh_read_file"
        | "diff_files" => CommandRisk::AutoAllow,
        "write_new_file" => {
            let raw = arg_str(&call.args, &["path", "file", "file_path"]);
            if raw.trim().is_empty() {
                return CommandRisk::Blocked("Missing `path` argument for write_new_file".into());
            }
            let path = expand_local_path(raw);
            if is_protected_system_path(&path) {
                CommandRisk::NeedsApproval(format!(
                    "File `{}` is inside a protected system or sensitive config path — approve to write it",
                    path.display()
                ))
            } else if path.exists() {
                CommandRisk::NeedsApproval(format!(
                    "File `{}` already exists — approve to overwrite it",
                    path.display()
                ))
            } else {
                CommandRisk::AutoAllow
            }
        }
        "run_shell" => {
            let cmd = arg_str(&call.args, &["command", "cmd", "shell_command"]);
            let cwd_raw = arg_str(&call.args, &["cwd", "working_dir", "dir"]);
            let cwd = if cwd_raw.trim().is_empty() {
                None
            } else {
                Some(expand_local_path(cwd_raw))
            };
            classify_shell_command_in(cmd, cwd.as_deref(), false)
        }
        "ssh_run" => {
            let cmd = arg_str(&call.args, &["command", "cmd", "shell_command"]);
            classify_shell_command_in(cmd, None, true)
        }
        other => CommandRisk::Blocked(format!("Unknown agent tool `{other}`")),
    }
}

/// Produces a concise human-readable summary of a tool call for UI banners and logs.
pub fn summarize_tool_call(call: &ToolCall) -> String {
    match call.tool.as_str() {
        "find_largest_files" => {
            let path = call.args.get("path").and_then(|v| v.as_str()).unwrap_or("~");
            let limit = call.args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20);
            format!("Scan top {limit} largest files in {path}")
        }
        "analyze_dir" => {
            let path = arg_str(&call.args, &["path", "dir", "directory"]);
            let target = if path.is_empty() { "." } else { path };
            format!("Analyze directory {target}")
        }
        "list_dir" => {
            let path = call.args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            format!("List directory {path}")
        }
        "read_file" => {
            let path = call.args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            format!("Read {path}")
        }
        "write_new_file" => {
            let path = call.args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            format!("Write file {path}")
        }
        "ssh_read_file" => {
            let host = call.args.get("host").and_then(|v| v.as_str()).unwrap_or("");
            let rp = call
                .args
                .get("remote_path")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            format!("SSH read {host}:{rp}")
        }
        "diff_files" => {
            let lp = call
                .args
                .get("local_path")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let op = call
                .args
                .get("other_path")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if let Some(host) = call
                .args
                .get("remote_host")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
            {
                format!("Diff {lp} vs {host}:{op}")
            } else {
                format!("Diff {lp} vs {op}")
            }
        }
        "ssh_run" => {
            let host = arg_str(&call.args, &["host", "target", "hostname"]);
            let cmd = arg_str(&call.args, &["command", "cmd", "shell_command"]);
            format!("SSH {host}: {cmd}")
        }
        "run_shell" => {
            let cmd = arg_str(&call.args, &["command", "cmd", "shell_command"]);
            cmd.to_string()
        }
        "get_weather" => {
            let loc = arg_str(&call.args, &["location", "city", "place"]);
            if loc.is_empty() {
                "Weather (local)".to_string()
            } else {
                format!("Weather in {loc}")
            }
        }
        "web_search" => {
            let q = arg_str(&call.args, &["query", "q", "search"]);
            format!("Search web: {q}")
        }
        "web_fetch" => {
            let u = arg_str(&call.args, &["url", "uri", "href"]);
            format!("Fetch {u}")
        }
        other if crate::mcp::is_mcp_tool(other) => {
            let preview = format_args_preview(&call.args);
            if preview.is_empty() || preview == "{}" {
                format!("MCP {other}")
            } else {
                format!("MCP {other} ({preview})")
            }
        }
        other => format!("Tool `{other}`"),
    }
}

/// Executes a [`ToolCall`] asynchronously. When `ssh_password` is `Some`, it is passed to SSH
/// via a secure one-shot `SSH_ASKPASS` helper without ever persisting it to disk.
pub async fn execute_tool_call(call: &ToolCall, ssh_password: Option<&str>) -> ToolOutcome {
    let mut passwords = std::collections::BTreeMap::new();
    if let Some(pass) = ssh_password {
        passwords.insert(String::new(), pass.to_string());
    }
    execute_tool_call_with_ssh_passwords(call, &passwords).await
}

/// Executes a [`ToolCall`] asynchronously with per-hop SSH passwords keyed by exact prompt text
/// (empty key acts as a fallback default for single-hop prompts).
pub async fn execute_tool_call_with_ssh_passwords(
    call: &ToolCall,
    ssh_passwords: &std::collections::BTreeMap<String, String>,
) -> ToolOutcome {
    match call.tool.as_str() {
        "find_largest_files" => {
            let path = expand_local_path(
                call.args.get("path").and_then(|v| v.as_str()).unwrap_or("~"),
            );
            let limit = call
                .args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(20)
                .clamp(1, 100) as usize;
            let res = run_blocking_with_timeout(move || find_largest_files_sync(&path, limit)).await;
            match res {
                Ok(out) => ToolOutcome::Completed { ok: true, output: out },
                Err(e) => ToolOutcome::Completed {
                    ok: false,
                    output: format!("Error: {e}"),
                },
            }
        }
        "analyze_dir" => {
            let raw = arg_str(&call.args, &["path", "dir", "directory"]);
            let path = expand_local_path(if raw.is_empty() { "." } else { raw });
            let recursive = call
                .args
                .get("recursive")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let top_files = call
                .args
                .get("top_files")
                .and_then(|v| v.as_u64())
                .unwrap_or(10)
                .clamp(1, 50) as usize;
            let res = run_blocking_with_timeout(move || {
                analyze_dir_sync(&path, recursive, top_files)
            })
            .await;
            match res {
                Ok(out) => ToolOutcome::Completed { ok: true, output: out },
                Err(e) => ToolOutcome::Completed {
                    ok: false,
                    output: format!("Error: {e}"),
                },
            }
        }
        "list_dir" => {
            let path = expand_local_path(
                call.args.get("path").and_then(|v| v.as_str()).unwrap_or("."),
            );
            let max_entries = call
                .args
                .get("max_entries")
                .and_then(|v| v.as_u64())
                .unwrap_or(100)
                .clamp(1, 500) as usize;
            match run_blocking_with_timeout(move || list_dir_sync(&path, max_entries)).await {
                Ok(out) => ToolOutcome::Completed { ok: true, output: out },
                Err(e) => ToolOutcome::Completed {
                    ok: false,
                    output: format!("Error: {e}"),
                },
            }
        }
        "read_file" => {
            let path = expand_local_path(
                call.args.get("path").and_then(|v| v.as_str()).unwrap_or(""),
            );
            let start_line = call
                .args
                .get("start_line")
                .and_then(|v| v.as_u64())
                .unwrap_or(1)
                .max(1) as usize;
            let max_lines = call
                .args
                .get("max_lines")
                .and_then(|v| v.as_u64())
                .unwrap_or(250)
                .clamp(1, 1000) as usize;
            match run_blocking_with_timeout(move || read_file_sync(&path, start_line, max_lines))
                .await
            {
                Ok(out) => ToolOutcome::Completed { ok: true, output: out },
                Err(e) => ToolOutcome::Completed {
                    ok: false,
                    output: format!("Error: {e}"),
                },
            }
        }
        "write_new_file" => {
            let path = expand_local_path(
                call.args.get("path").and_then(|v| v.as_str()).unwrap_or(""),
            );
            let content = call
                .args
                .get("content")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            match std::fs::write(&path, content) {
                Ok(()) => ToolOutcome::Completed {
                    ok: true,
                    output: format!("Wrote {} bytes to {}", content.len(), path.display()),
                },
                Err(e) => ToolOutcome::Completed {
                    ok: false,
                    output: format!("Failed to write {}: {e}", path.display()),
                },
            }
        }
        "ssh_read_file" => {
            let host = call.args.get("host").and_then(|v| v.as_str()).unwrap_or("").trim();
            let remote_path = call
                .args
                .get("remote_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if host.is_empty() || remote_path.is_empty() {
                return ToolOutcome::Completed {
                    ok: false,
                    output: "Error: `host` and `remote_path` are required".into(),
                };
            }
            let cmd = build_remote_cat_cmd(remote_path);
            run_ssh_command(host, &cmd, ssh_passwords).await
        }
        "ssh_run" => {
            let host = arg_str(&call.args, &["host", "target", "hostname"]).trim();
            let cmd = arg_str(&call.args, &["command", "cmd", "shell_command"]).trim();
            if host.is_empty() || cmd.is_empty() {
                return ToolOutcome::Completed {
                    ok: false,
                    output: "Error: `host` and `command` are required".into(),
                };
            }
            run_ssh_command(host, cmd, ssh_passwords).await
        }
        "diff_files" => {
            let local_raw = call
                .args
                .get("local_path")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let other_raw = call
                .args
                .get("other_path")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let remote_host = call
                .args
                .get("remote_host")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());

            let local_path = expand_local_path(local_raw);
            let local_text = match std::fs::read_to_string(&local_path) {
                Ok(t) => t,
                Err(e) => {
                    return ToolOutcome::Completed {
                        ok: false,
                        output: format!("Failed to read local file `{}`: {e}", local_path.display()),
                    };
                }
            };

            let (other_label, other_text) = if let Some(host) = remote_host {
                let cmd = build_remote_cat_cmd(other_raw);
                match run_ssh_command(host, &cmd, ssh_passwords).await {
                    ToolOutcome::NeedsSshPassword {
                        host,
                        prompt_key,
                        retry,
                        prompt,
                    } => {
                        return ToolOutcome::NeedsSshPassword {
                            host,
                            prompt_key,
                            retry,
                            prompt,
                        };
                    }
                    ToolOutcome::Completed { ok: false, output } => {
                        return ToolOutcome::Completed {
                            ok: false,
                            output: format!("Failed to read `{host}:{other_raw}`: {output}"),
                        };
                    }
                    ToolOutcome::Completed { ok: true, output } => {
                        (format!("{host}:{other_raw}"), output)
                    }
                }
            } else {
                let other_path = expand_local_path(other_raw);
                match std::fs::read_to_string(&other_path) {
                    Ok(t) => (other_path.display().to_string(), t),
                    Err(e) => {
                        return ToolOutcome::Completed {
                            ok: false,
                            output: format!("Failed to read `{}`: {e}", other_path.display()),
                        };
                    }
                }
            };

            let diff = compute_unified_diff(
                &local_path.display().to_string(),
                &local_text,
                &other_label,
                &other_text,
            );
            ToolOutcome::Completed {
                ok: true,
                output: truncate_output(diff),
            }
        }
        "run_shell" => {
            let cmd = arg_str(&call.args, &["command", "cmd", "shell_command"]);
            let cwd = call
                .args
                .get("cwd")
                .and_then(|v| v.as_str())
                .map(expand_local_path);
            run_local_shell(cmd, cwd.as_deref()).await
        }
        "get_weather" => {
            let loc = arg_str(&call.args, &["location", "city", "place"]);
            let client = reqwest::Client::new();
            let arg = if loc.is_empty() { None } else { Some(loc) };
            match crate::web::get_weather(&client, arg).await {
                Ok(out) => ToolOutcome::Completed {
                    ok: true,
                    output: truncate_output(out),
                },
                Err(e) => ToolOutcome::Completed {
                    ok: false,
                    output: format!("Weather error: {e:#}"),
                },
            }
        }
        "web_search" => {
            let q = arg_str(&call.args, &["query", "q", "search"]);
            let max_results = call
                .args
                .get("max_results")
                .and_then(|v| v.as_u64())
                .unwrap_or(5) as usize;
            let client = reqwest::Client::new();
            match crate::web::web_search(&client, q, max_results).await {
                Ok(out) => ToolOutcome::Completed {
                    ok: true,
                    output: truncate_output(out),
                },
                Err(e) => ToolOutcome::Completed {
                    ok: false,
                    output: format!("Search error: {e:#}"),
                },
            }
        }
        "web_fetch" => {
            let url = arg_str(&call.args, &["url", "uri", "href"]);
            let max_chars = call
                .args
                .get("max_chars")
                .and_then(|v| v.as_u64())
                .unwrap_or(8000) as usize;
            match crate::web::web_fetch(url, max_chars).await {
                Ok(out) => ToolOutcome::Completed {
                    ok: true,
                    output: truncate_output(out),
                },
                Err(e) => ToolOutcome::Completed {
                    ok: false,
                    output: format!("Fetch error: {e:#}"),
                },
            }
        }
        other => ToolOutcome::Completed {
            ok: false,
            output: format!("Unknown tool `{other}`"),
        },
    }
}

fn build_remote_cat_cmd(remote_path: &str) -> String {
    if let Some(rest) = remote_path.strip_prefix("~/") {
        format!("cat ~/{}", shell_single_quote(rest))
    } else if remote_path == "~" {
        "ls -la ~".to_string()
    } else {
        format!("cat {}", shell_single_quote(remote_path))
    }
}

fn shell_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

async fn run_blocking_with_timeout<F>(f: F) -> Result<String>
where
    F: FnOnce() -> Result<String> + Send + 'static,
{
    match tokio::time::timeout(
        Duration::from_secs(COMMAND_TIMEOUT_SECS),
        tokio::task::spawn_blocking(f),
    )
    .await
    {
        Ok(Ok(res)) => res,
        Ok(Err(e)) => Err(anyhow::anyhow!("blocking tool task failed: {e}")),
        Err(_) => Err(anyhow::anyhow!(
            "Filesystem operation timed out after {COMMAND_TIMEOUT_SECS}s"
        )),
    }
}

fn format_sys_time_date(t: std::time::SystemTime) -> (i64, String) {
    let dt: chrono::DateTime<chrono::Local> = t.into();
    (dt.timestamp(), dt.format("%Y-%m-%d").to_string())
}

fn find_largest_files_sync(root: &Path, limit: usize) -> Result<String> {
    if !root.exists() {
        anyhow::bail!("Path `{}` does not exist", root.display());
    }
    let started = std::time::Instant::now();
    let deadline = Duration::from_secs(15);
    let mut stack = vec![root.to_path_buf()];
    let mut files: Vec<(u64, PathBuf)> = Vec::new();
    let mut scanned = 0usize;
    let mut truncated = false;
    const MAX_ENTRIES_SCANNED: usize = 250_000;

    'walk: while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            scanned += 1;
            if scanned > MAX_ENTRIES_SCANNED || started.elapsed() >= deadline {
                truncated = true;
                break 'walk;
            }
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let p = entry.path();
            if ft.is_dir() {
                // Skip virtual/pseudo filesystems if scanning near `/`
                if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                    if matches!(name, "proc" | "sys" | "dev" | "run") && dir == Path::new("/") {
                        continue;
                    }
                }
                stack.push(p);
            } else if ft.is_file() {
                if let Ok(meta) = entry.metadata() {
                    files.push((meta.len(), p));
                }
            }
        }
    }

    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.truncate(limit);

    let note = if truncated { " (partial scan cap reached)" } else { "" };
    let mut out = format!(
        "Top {} largest files under {} (scanned {} entries{}):\n",
        files.len(),
        root.display(),
        scanned,
        note
    );
    for (idx, (size, path)) in files.iter().enumerate() {
        out.push_str(&format!(
            "{:>2}. {:>10}  {}\n",
            idx + 1,
            human_bytes(*size),
            path.display()
        ));
    }
    Ok(out)
}

#[derive(Default)]
struct TypeBucket {
    count: usize,
    total_bytes: u64,
    min_date: Option<(i64, String)>,
    max_date: Option<(i64, String)>,
}

fn update_date_bounds(
    min_slot: &mut Option<(i64, String)>,
    max_slot: &mut Option<(i64, String)>,
    ts: i64,
    label: &str,
) {
    if min_slot.as_ref().is_none_or(|(m, _)| ts < *m) {
        *min_slot = Some((ts, label.to_string()));
    }
    if max_slot.as_ref().is_none_or(|(m, _)| ts > *m) {
        *max_slot = Some((ts, label.to_string()));
    }
}

fn analyze_dir_sync(root: &Path, recursive: bool, top_files: usize) -> Result<String> {
    if !root.exists() {
        anyhow::bail!("Path `{}` does not exist", root.display());
    }
    if !root.is_dir() {
        anyhow::bail!("Path `{}` is not a directory", root.display());
    }

    let started = std::time::Instant::now();
    let deadline = Duration::from_secs(15);
    const MAX_ENTRIES_SCANNED: usize = 250_000;

    let mut stack = vec![root.to_path_buf()];
    let mut visited_dirs = 0usize;
    let mut total_dirs = 0usize;
    let mut total_files = 0usize;
    let mut total_bytes: u64 = 0;
    let mut scanned = 0usize;
    let mut partial = false;
    let mut global_min_created: Option<(i64, String)> = None;
    let mut global_max_created: Option<(i64, String)> = None;
    let mut global_min_modified: Option<(i64, String)> = None;
    let mut global_max_modified: Option<(i64, String)> = None;
    let mut buckets: std::collections::HashMap<String, TypeBucket> =
        std::collections::HashMap::new();
    let mut file_records: Vec<(u64, String, PathBuf)> = Vec::new();

    'walk: while let Some(dir) = stack.pop() {
        visited_dirs += 1;
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            scanned += 1;
            if scanned > MAX_ENTRIES_SCANNED || started.elapsed() >= deadline {
                partial = true;
                break 'walk;
            }
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let p = entry.path();
            if ft.is_dir() {
                total_dirs += 1;
                if recursive {
                    if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                        if matches!(name, "proc" | "sys" | "dev" | "run") && dir == Path::new("/") {
                            continue;
                        }
                    }
                    stack.push(p);
                }
            } else if ft.is_file() {
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                let size = meta.len();
                total_files += 1;
                total_bytes = total_bytes.saturating_add(size);

                let mod_pair = meta.modified().ok().map(format_sys_time_date);
                let cre_pair = meta
                    .created()
                    .ok()
                    .map(format_sys_time_date)
                    .or_else(|| mod_pair.clone());

                if let Some((ts, ref lbl)) = cre_pair {
                    update_date_bounds(&mut global_min_created, &mut global_max_created, ts, lbl);
                }
                if let Some((ts, ref lbl)) = mod_pair {
                    update_date_bounds(
                        &mut global_min_modified,
                        &mut global_max_modified,
                        ts,
                        lbl,
                    );
                }

                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| format!(".{}", s.to_ascii_lowercase()))
                    .unwrap_or_else(|| "(no ext)".to_string());
                let bucket = buckets.entry(ext).or_default();
                bucket.count += 1;
                bucket.total_bytes = bucket.total_bytes.saturating_add(size);
                let rep_date = cre_pair.or(mod_pair);
                let date_lbl = rep_date
                    .as_ref()
                    .map(|(_, l)| l.clone())
                    .unwrap_or_else(|| "unknown".to_string());
                if let Some((ts, ref lbl)) = rep_date {
                    update_date_bounds(&mut bucket.min_date, &mut bucket.max_date, ts, lbl);
                }
                file_records.push((size, date_lbl, p));
            }
        }
    }

    let mut sorted_types: Vec<(String, TypeBucket)> = buckets.into_iter().collect();
    sorted_types.sort_by(|a, b| {
        b.1.total_bytes
            .cmp(&a.1.total_bytes)
            .then_with(|| b.1.count.cmp(&a.1.count))
            .then_with(|| a.0.cmp(&b.0))
    });

    let fmt_range = |min_s: &Option<(i64, String)>, max_s: &Option<(i64, String)>| -> String {
        match (min_s, max_s) {
            (Some((_, a)), Some((_, b))) if a == b => a.clone(),
            (Some((_, a)), Some((_, b))) => format!("{a} to {b}"),
            _ => "unknown".to_string(),
        }
    };

    let mut out = format!(
        "Directory Analysis: {} ({})\n",
        root.display(),
        if recursive { "recursive" } else { "top-level only" }
    );
    out.push_str(&format!(
        "Totals: {} files across {} subdirectories (visited {}), {} total\n",
        total_files,
        total_dirs,
        visited_dirs,
        human_bytes(total_bytes)
    ));
    out.push_str(&format!(
        "Created range: {} | Modified range: {}\n",
        fmt_range(&global_min_created, &global_max_created),
        fmt_range(&global_min_modified, &global_max_modified)
    ));
    if partial {
        out.push_str("Note: Partial scan (entry cap or 15s scan budget reached).\n");
    }

    if !sorted_types.is_empty() {
        out.push_str("\nFile types (sorted by total size):\n");
        let show_types = 40usize;
        for (ext, b) in sorted_types.iter().take(show_types) {
            let pct = if total_bytes > 0 {
                (b.total_bytes as f64 / total_bytes as f64) * 100.0
            } else {
                0.0
            };
            out.push_str(&format!(
                "  {:<12} {:>6} files  {:>10} ({:>5.1}%)  dates: {}\n",
                ext,
                b.count,
                human_bytes(b.total_bytes),
                pct,
                fmt_range(&b.min_date, &b.max_date)
            ));
        }
        if sorted_types.len() > show_types {
            let rest = &sorted_types[show_types..];
            let rem_files: usize = rest.iter().map(|(_, b)| b.count).sum();
            let rem_bytes: u64 = rest.iter().map(|(_, b)| b.total_bytes).sum();
            out.push_str(&format!(
                "  ... +{} other types ({} files, {})\n",
                rest.len(),
                rem_files,
                human_bytes(rem_bytes)
            ));
        }
    }

    file_records.sort_by(|a, b| b.0.cmp(&a.0));
    file_records.truncate(top_files);
    if !file_records.is_empty() {
        out.push_str(&format!("\nTop {} largest files:\n", file_records.len()));
        for (idx, (size, date_lbl, path)) in file_records.iter().enumerate() {
            let rel = path
                .strip_prefix(root)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| path.display().to_string());
            out.push_str(&format!(
                "  {:>2}. {:>10}  {}  {}\n",
                idx + 1,
                human_bytes(*size),
                date_lbl,
                rel
            ));
        }
    }

    Ok(truncate_output(out))
}

fn list_dir_sync(dir: &Path, max_entries: usize) -> Result<String> {
    let rd = std::fs::read_dir(dir)
        .with_context(|| format!("Cannot list directory `{}`", dir.display()))?;
    let mut rows: Vec<(bool, u64, String, String)> = Vec::new();
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = entry.metadata().ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let date = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .map(|t| format_sys_time_date(t).1)
            .unwrap_or_else(|| "----------".to_string());
        rows.push((is_dir, size, date, name));
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.3.cmp(&b.3)));
    let total = rows.len();
    rows.truncate(max_entries);
    let mut out = format!("Directory {} ({total} items):\n", dir.display());
    for (is_dir, size, date, name) in rows {
        if is_dir {
            out.push_str(&format!("  [DIR ]  {date}  {name}/\n"));
        } else {
            out.push_str(&format!("  {:>8}  {date}  {name}\n", human_bytes(size)));
        }
    }
    Ok(truncate_output(out))
}

fn read_file_sync(path: &Path, start_line: usize, max_lines: usize) -> Result<String> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("Cannot read `{}`", path.display()))?;
    let lines: Vec<&str> = raw.lines().collect();
    let total = lines.len();
    let start_idx = start_line.saturating_sub(1).min(total);
    let end_idx = (start_idx + max_lines).min(total);
    let mut out = format!(
        "File: {} (lines {}-{} of {})\n",
        path.display(),
        start_idx + 1,
        end_idx,
        total
    );
    for (i, line) in lines[start_idx..end_idx].iter().enumerate() {
        out.push_str(&format!("{:>4} | {line}\n", start_idx + i + 1));
    }
    Ok(truncate_output(out))
}

async fn run_local_shell(cmd: &str, cwd: Option<&Path>) -> ToolOutcome {
    #[cfg(unix)]
    let mut command = {
        let mut c = tokio::process::Command::new("bash");
        c.arg("-lc").arg(cmd);
        c
    };
    #[cfg(windows)]
    let mut command = {
        let mut c = tokio::process::Command::new("powershell");
        c.args(["-NoProfile", "-Command", cmd]);
        c
    };

    if let Some(dir) = cwd {
        if dir.is_dir() {
            command.current_dir(dir);
        }
    }
    command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    match tokio::time::timeout(
        Duration::from_secs(COMMAND_TIMEOUT_SECS),
        command_output_capped(&mut command),
    )
    .await
    {
        Ok(Ok(out)) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let mut combined = String::new();
            if !stdout.is_empty() {
                combined.push_str(&stdout);
            }
            if !stderr.is_empty() {
                if !combined.is_empty() && !combined.ends_with('\n') {
                    combined.push('\n');
                }
                combined.push_str("[stderr]\n");
                combined.push_str(&stderr);
            }
            if combined.trim().is_empty() {
                combined = format!("(exit code {})", out.status.code().unwrap_or(-1));
            }
            ToolOutcome::Completed {
                ok: out.status.success(),
                output: truncate_output_with_flag(combined, out.truncated),
            }
        }
        Ok(Err(e)) => ToolOutcome::Completed {
            ok: false,
            output: format!("Failed to spawn shell: {e}"),
        },
        Err(_) => ToolOutcome::Completed {
            ok: false,
            output: format!("Command timed out after {COMMAND_TIMEOUT_SECS}s"),
        },
    }
}

struct CappedCommandOutput {
    status: std::process::ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    truncated: bool,
}

async fn read_output_capped<R: AsyncRead + Unpin>(
    mut reader: R,
) -> std::io::Result<(Vec<u8>, bool)> {
    let mut output = Vec::with_capacity(MAX_TOOL_OUTPUT_BYTES.min(8192));
    let mut buffer = [0; 8192];
    let mut truncated = false;
    loop {
        let read = reader.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        let remaining = MAX_TOOL_OUTPUT_BYTES.saturating_sub(output.len());
        let keep = read.min(remaining);
        output.extend_from_slice(&buffer[..keep]);
        truncated |= keep < read;
    }
    Ok((output, truncated))
}

struct ProcessGroupKillGuard(Option<u32>);

impl Drop for ProcessGroupKillGuard {
    fn drop(&mut self) {
        if let Some(pid) = self.0.take() {
            crate::platform::process::kill_process_tree(pid);
        }
    }
}

async fn command_output_capped(
    command: &mut tokio::process::Command,
) -> std::io::Result<CappedCommandOutput> {
    crate::platform::process::isolate_child_command(command);
    let mut child = command.spawn()?;
    let pid = child.id();
    let mut pg_guard = ProcessGroupKillGuard(pid);
    let stdout = child.stdout.take().ok_or_else(|| {
        std::io::Error::other("command stdout was not configured as a pipe")
    })?;
    let stderr = child.stderr.take().ok_or_else(|| {
        std::io::Error::other("command stderr was not configured as a pipe")
    })?;

    let mut stdout_task = tokio::spawn(read_output_capped(stdout));
    let mut stderr_task = tokio::spawn(read_output_capped(stderr));
    let status = child.wait().await?;

    let drain_timeout = Duration::from_millis(250);
    let mut kill_orphans = false;
    let (stdout, stdout_truncated) = match tokio::time::timeout(drain_timeout, &mut stdout_task).await
    {
        Ok(Ok(Ok(pair))) => pair,
        Ok(Ok(Err(_))) | Ok(Err(_)) => (Vec::new(), false),
        Err(_) => {
            kill_orphans = true;
            stdout_task.abort();
            (Vec::new(), true)
        }
    };
    let (stderr, stderr_truncated) = match tokio::time::timeout(drain_timeout, &mut stderr_task).await
    {
        Ok(Ok(Ok(pair))) => pair,
        Ok(Ok(Err(_))) | Ok(Err(_)) => (Vec::new(), false),
        Err(_) => {
            kill_orphans = true;
            stderr_task.abort();
            (Vec::new(), true)
        }
    };

    if kill_orphans {
        if let Some(p) = pid {
            crate::platform::process::kill_process_tree(p);
        }
    }
    pg_guard.0 = None;

    Ok(CappedCommandOutput {
        status,
        stdout,
        stderr,
        truncated: stdout_truncated || stderr_truncated,
    })
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Extracts a concise hop label (e.g. `ops@jump2`) from standard OpenSSH password prompts.
pub fn parse_ssh_prompt_target(prompt: &str, fallback_host: &str) -> String {
    let trimmed = prompt.trim();
    if let Some(idx) = trimmed.to_ascii_lowercase().find("'s password") {
        let cand = trimmed[..idx].trim();
        if !cand.is_empty() && !cand.contains(char::is_whitespace) {
            return cand.to_string();
        }
    }
    if let Some(rest) = trimmed
        .strip_prefix("Password for ")
        .or_else(|| trimmed.strip_prefix("password for "))
    {
        let cand = rest.trim().trim_end_matches(':').trim();
        if !cand.is_empty() && !cand.contains(char::is_whitespace) {
            return cand.to_string();
        }
    }
    if let Some(inner) = trimmed.strip_prefix('(').and_then(|s| s.split(')').next()) {
        let cand = inner.trim();
        if !cand.is_empty() && !cand.contains(char::is_whitespace) {
            return cand.to_string();
        }
    }
    fallback_host.to_string()
}

fn write_askpass_secret_file(path: &Path, content: &[u8], executable: bool) -> std::io::Result<()> {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(if executable { 0o700 } else { 0o600 });
    }
    let _ = executable;
    let mut f = opts.open(path)?;
    f.write_all(content)?;
    f.sync_all()?;
    Ok(())
}

fn prepare_ssh_askpass_dir(
    passwords: &std::collections::BTreeMap<String, String>,
) -> std::io::Result<(TempDirGuard, PathBuf, PathBuf)> {
    let dir = std::env::temp_dir().join(format!(
        "hyprpilot-ssh-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    std::fs::create_dir(&dir)?;
    crate::platform::fs::set_private_dir_perms(&dir);
    let guard = TempDirGuard(dir.clone());

    let mut idx = 0usize;
    for (key, pass) in passwords {
        if key.is_empty() {
            write_askpass_secret_file(&dir.join("pass_default"), pass.as_bytes(), false)?;
        } else {
            let trimmed_key = key.trim();
            write_askpass_secret_file(
                &dir.join(format!("key_{idx}")),
                trimmed_key.as_bytes(),
                false,
            )?;
            write_askpass_secret_file(
                &dir.join(format!("pass_{idx}")),
                pass.as_bytes(),
                false,
            )?;
            idx += 1;
        }
    }

    #[cfg(unix)]
    let helper = {
        let helper_path = dir.join("askpass.sh");
        let dir_q = shell_single_quote(&dir.to_string_lossy());
        let script = format!(
            "#!/bin/sh\n\
             DIR=${{HYPRPILOT_ASKPASS_DIR:-{dir_q}}}\n\
             PROMPT=$(printf '%s' \"$1\" | tr -d '\\r\\n' | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')\n\
             LOWER=$(printf '%s' \"$PROMPT\" | tr '[:upper:]' '[:lower:]')\n\
             case \"$LOWER\" in\n\
               *\"continue connecting\"*|*\"(yes/no\"*)\n\
                 printf '%s' \"$PROMPT\" > \"$DIR/hostkey_prompt.txt\"\n\
                 exit 1\n\
                 ;;\n\
             esac\n\
             for kf in \"$DIR\"/key_*; do\n\
               [ -f \"$kf\" ] || continue\n\
               kidx=\"${{kf##*_}}\"\n\
               expected=$(cat \"$kf\")\n\
               if [ \"$PROMPT\" = \"$expected\" ]; then\n\
                 if [ -f \"$DIR/used_$kidx\" ]; then\n\
                   printf '%s' \"$PROMPT\" > \"$DIR/failed_prompt.txt\"\n\
                   exit 1\n\
                 fi\n\
                 : > \"$DIR/used_$kidx\"\n\
                 cat \"$DIR/pass_$kidx\"\n\
                 printf '\\n'\n\
                 exit 0\n\
               fi\n\
             done\n\
             if [ -f \"$DIR/pass_default\" ]; then\n\
               if [ -f \"$DIR/used_default\" ]; then\n\
                 printf '%s' \"$PROMPT\" > \"$DIR/failed_prompt.txt\"\n\
                 exit 1\n\
               fi\n\
               : > \"$DIR/used_default\"\n\
               cat \"$DIR/pass_default\"\n\
               printf '\\n'\n\
               exit 0\n\
             fi\n\
             printf '%s' \"$PROMPT\" > \"$DIR/missing_prompt.txt\"\n\
             exit 1\n"
        );
        write_askpass_secret_file(&helper_path, script.as_bytes(), true)?;
        helper_path
    };

    #[cfg(windows)]
    let helper = {
        let helper_path = dir.join("askpass.cmd");
        let dir_s = dir.to_string_lossy();
        let script = format!(
            "@echo off\r\n\
             setlocal EnableExtensions\r\n\
             set \"DIR=%HYPRPILOT_ASKPASS_DIR%\"\r\n\
             if \"%DIR%\"==\"\" set \"DIR={dir_s}\"\r\n\
             set \"PROMPT=%~1\"\r\n\
             echo(%PROMPT%| findstr /I /C:\"continue connecting\" /C:\"(yes/no\" >nul\r\n\
             if not errorlevel 1 (\r\n\
               >\"%DIR%\\hostkey_prompt.txt\" echo(%PROMPT%\r\n\
               exit /b 1\r\n\
             )\r\n\
             for %%K in (\"%DIR%\\key_*\") do (\r\n\
               if exist \"%%~K\" (\r\n\
                 set /p EXPECTED=<\"%%~K\"\r\n\
                 for /f \"tokens=2 delims=_\" %%I in (\"%%~nxK\") do (\r\n\
                   call :check_match \"%%I\"\r\n\
                   if not errorlevel 1 exit /b 0\r\n\
                   if errorlevel 2 exit /b 1\r\n\
                 )\r\n\
               )\r\n\
             )\r\n\
             if exist \"%DIR%\\pass_default\" (\r\n\
               if exist \"%DIR%\\used_default\" (\r\n\
                 >\"%DIR%\\failed_prompt.txt\" echo(%PROMPT%\r\n\
                 exit /b 1\r\n\
               )\r\n\
               type nul >\"%DIR%\\used_default\"\r\n\
               type \"%DIR%\\pass_default\"\r\n\
               echo(\r\n\
               exit /b 0\r\n\
             )\r\n\
             >\"%DIR%\\missing_prompt.txt\" echo(%PROMPT%\r\n\
             exit /b 1\r\n\
             :check_match\r\n\
             if not \"%PROMPT%\"==\"%EXPECTED%\" exit /b 1\r\n\
             if exist \"%DIR%\\used_%~1\" (\r\n\
               >\"%DIR%\\failed_prompt.txt\" echo(%PROMPT%\r\n\
               exit /b 2\r\n\
             )\r\n\
             type nul >\"%DIR%\\used_%~1\"\r\n\
             type \"%DIR%\\pass_%~1\"\r\n\
             echo(\r\n\
             exit /b 0\r\n"
        );
        write_askpass_secret_file(&helper_path, script.as_bytes(), true)?;
        helper_path
    };

    Ok((guard, dir, helper))
}

async fn run_ssh_command(
    host: &str,
    remote_cmd: &str,
    passwords: &std::collections::BTreeMap<String, String>,
) -> ToolOutcome {
    if host.is_empty() || host.starts_with('-') || host.chars().any(|c| c.is_whitespace()) {
        return ToolOutcome::Completed {
            ok: false,
            output: format!("Invalid SSH host `{host}`"),
        };
    }

    let askpass_bundle = prepare_ssh_askpass_dir(passwords).ok();
    let mut cmd = tokio::process::Command::new("ssh");
    cmd.args([
        "-o",
        "ConnectTimeout=10",
        "-o",
        "ServerAliveInterval=10",
        "-o",
        "ServerAliveCountMax=2",
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "NumberOfPasswordPrompts=1",
    ]);

    if let Some((_, ref state_dir, ref helper)) = askpass_bundle {
        cmd.env("HYPRPILOT_ASKPASS_DIR", state_dir);
        cmd.env("SSH_ASKPASS", helper);
        cmd.env("SSH_ASKPASS_REQUIRE", "force");
        if std::env::var_os("DISPLAY").is_none() {
            cmd.env("DISPLAY", "hyprpilot:0");
        }
    } else {
        cmd.args(["-o", "BatchMode=yes"]);
    }

    cmd.arg("--").arg(host).arg(remote_cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let result = tokio::time::timeout(
        Duration::from_secs(COMMAND_TIMEOUT_SECS),
        command_output_capped(&mut cmd),
    )
    .await;

    let read_marker = |name: &str| -> Option<String> {
        let (_, state_dir, _) = askpass_bundle.as_ref()?;
        let s = std::fs::read_to_string(state_dir.join(name)).ok()?;
        let trimmed = s.trim().to_string();
        (!trimmed.is_empty()).then_some(trimmed)
    };
    let failed_prompt = read_marker("failed_prompt.txt");
    let missing_prompt = read_marker("missing_prompt.txt");
    let hostkey_prompt = read_marker("hostkey_prompt.txt");
    drop(askpass_bundle);

    match result {
        Ok(Ok(out)) => {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).to_string();
            if out.status.success() {
                return ToolOutcome::Completed {
                    ok: true,
                    output: truncate_output_with_flag(stdout, out.truncated),
                };
            }
            if let Some(prompt_key) = failed_prompt {
                let hop_label = parse_ssh_prompt_target(&prompt_key, host);
                return ToolOutcome::NeedsSshPassword {
                    host: hop_label.clone(),
                    prompt_key,
                    retry: true,
                    prompt: format!(
                        "Authentication failed for `{hop_label}` (via `{host}`) — re-enter SSH password (used once in memory, never saved)"
                    ),
                };
            }
            if let Some(prompt_key) = missing_prompt {
                let hop_label = parse_ssh_prompt_target(&prompt_key, host);
                return ToolOutcome::NeedsSshPassword {
                    host: hop_label.clone(),
                    prompt_key,
                    retry: false,
                    prompt: format!(
                        "Enter SSH password for `{hop_label}` (for `{host}`, used once in memory, never saved)"
                    ),
                };
            }
            if let Some(hk) = hostkey_prompt {
                return ToolOutcome::Completed {
                    ok: false,
                    output: format!(
                        "SSH host key verification required on jump hop ({hk}). Accept the host key once with `ssh {host}` or configure StrictHostKeyChecking."
                    ),
                };
            }
            let lower_err = stderr.to_lowercase();
            // Exit code 255 is SSH's own transport/auth failure code — avoids false positives
            // when SSH auth succeeded and a remote command printed "Permission denied" (exit 1).
            let needs_password = out.status.code() == Some(255)
                && (lower_err.contains("permission denied")
                    || lower_err.contains("password")
                    || lower_err.contains("authentication failed")
                    || lower_err.contains("publickey"));
            if needs_password {
                let retry = !passwords.is_empty();
                let prompt = if retry {
                    format!(
                        "Authentication failed for `{host}` — re-enter SSH password (never saved)"
                    )
                } else {
                    format!(
                        "Enter SSH password for `{host}` (used once in memory, never saved)"
                    )
                };
                return ToolOutcome::NeedsSshPassword {
                    host: host.to_string(),
                    prompt_key: String::new(),
                    retry,
                    prompt,
                };
            }
            let msg = if stderr.trim().is_empty() {
                stdout
            } else {
                stderr
            };
            ToolOutcome::Completed {
                ok: false,
                output: truncate_output_with_flag(msg, out.truncated),
            }
        }
        Ok(Err(e)) => ToolOutcome::Completed {
            ok: false,
            output: format!("Failed to run `ssh`: {e}"),
        },
        Err(_) => ToolOutcome::Completed {
            ok: false,
            output: format!("SSH command to `{host}` timed out after {COMMAND_TIMEOUT_SECS}s"),
        },
    }
}

/// Computes a unified diff between two text files (uses system `diff -u` when available, with
/// a pure-Rust unified diff fallback so it works identically on Linux, macOS, and Windows).
pub fn compute_unified_diff(label_a: &str, text_a: &str, label_b: &str, text_b: &str) -> String {
    if text_a == text_b {
        return format!("No differences between `{label_a}` and `{label_b}`.");
    }

    #[cfg(unix)]
    {
        let dir = std::env::temp_dir().join("hyprpilot-diff");
        if std::fs::create_dir_all(&dir).is_ok() {
            let ts = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
            let fa = dir.join(format!("a-{ts}.tmp"));
            let fb = dir.join(format!("b-{ts}.tmp"));
            if std::fs::write(&fa, text_a).is_ok() && std::fs::write(&fb, text_b).is_ok() {
                let res = std::process::Command::new("diff")
                    .args(["-u", "--label", label_a, "--label", label_b])
                    .arg(&fa)
                    .arg(&fb)
                    .output();
                let _ = std::fs::remove_file(&fa);
                let _ = std::fs::remove_file(&fb);
                if let Ok(out) = res {
                    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                    if !stdout.trim().is_empty() {
                        return stdout;
                    }
                }
            }
        }
    }

    // Pure-Rust fallback unified diff
    let a: Vec<&str> = text_a.lines().collect();
    let b: Vec<&str> = text_b.lines().collect();
    let mut out = format!("--- {label_a}\n+++ {label_b}\n");
    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        match (a.get(i), b.get(i)) {
            (Some(la), Some(lb)) if la == lb => out.push_str(&format!(" {la}\n")),
            (Some(la), Some(lb)) => {
                out.push_str(&format!("-{la}\n+{lb}\n"));
            }
            (Some(la), None) => out.push_str(&format!("-{la}\n")),
            (None, Some(lb)) => out.push_str(&format!("+{lb}\n")),
            (None, None) => {}
        }
    }
    out
}

fn truncate_output(s: String) -> String {
    truncate_output_with_flag(s, false)
}

fn truncate_output_with_flag(mut s: String, truncated: bool) -> String {
    const MARKER: &str = "\n...[output truncated]";
    if truncated || s.len() > MAX_TOOL_OUTPUT_BYTES {
        let mut cut = MAX_TOOL_OUTPUT_BYTES.saturating_sub(MARKER.len());
        while cut > 0 && !s.is_char_boundary(cut) {
            cut -= 1;
        }
        s.truncate(cut);
        s.push_str(MARKER);
    }
    s
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx + 1 < UNITS.len() {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{val:.1} {}", UNITS[idx])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[tokio::test]
    async fn local_shell_output_is_capped_while_the_process_is_drained() {
        let outcome = run_local_shell("yes x | head -c 1048576", None).await;
        let ToolOutcome::Completed { ok, output } = outcome else {
            panic!("local shell should complete");
        };
        assert!(ok);
        assert!(output.len() <= MAX_TOOL_OUTPUT_BYTES);
        assert!(output.contains("[output truncated]"));
    }

    #[test]
    fn blocks_catastrophic_commands_permanently() {
        assert!(matches!(classify_shell_command("rm -rf /"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("sudo rm -rf /*"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("rm -rf ~"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("mkfs.ext4 /dev/sda1"), CommandRisk::Blocked(_)));
        assert!(matches!(
            classify_shell_command("dd if=/dev/zero of=/dev/nvme0n1"),
            CommandRisk::Blocked(_)
        ));
        assert!(matches!(classify_shell_command(":(){ :|:& };:"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("shutdown -h now"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("rm -rf $HOME"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("/bin/rm -rf //"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("echo $(rm -rf /)"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("ls\nrm -rf ~/"), CommandRisk::Blocked(_)));
        assert!(matches!(classify_shell_command("echo x >/dev/sda"), CommandRisk::Blocked(_)));
    }

    #[test]
    fn does_not_false_positive_block_grep_and_blocks_subshell_bypasses() {
        assert_eq!(
            classify_shell_command("grep shutdown /var/log/syslog"),
            CommandRisk::AutoAllow
        );
        assert_eq!(
            classify_shell_command("ls ~/departed"),
            CommandRisk::AutoAllow
        );
        assert!(matches!(
            classify_shell_command("echo $(rm -rf ~/docs)"),
            CommandRisk::NeedsApproval(_)
        ));
        assert!(matches!(
            classify_shell_command("ls & rm foo.txt"),
            CommandRisk::NeedsApproval(_)
        ));
        assert!(matches!(
            classify_shell_command("env rm foo.txt"),
            CommandRisk::NeedsApproval(_)
        ));
        assert!(matches!(
            classify_shell_command("awk 'BEGIN{system(\"id\")}'"),
            CommandRisk::NeedsApproval(_)
        ));
        assert!(matches!(
            classify_shell_command("sed -ni 's/a/b/' file.conf"),
            CommandRisk::NeedsApproval(_)
        ));
        assert!(matches!(
            classify_shell_command("git branch -D main"),
            CommandRisk::NeedsApproval(_)
        ));
    }

    #[test]
    fn auto_allows_read_only_pipelines_and_asks_for_mutations() {
        assert_eq!(
            classify_shell_command("du -sh ~/* 2>/dev/null | sort -hr | head -n 20"),
            CommandRisk::AutoAllow
        );
        assert_eq!(classify_shell_command("git status"), CommandRisk::AutoAllow);
        assert_eq!(classify_shell_command("ls -la ~/Downloads"), CommandRisk::AutoAllow);

        // Mutations must require approval
        assert!(matches!(
            classify_shell_command("rm ~/Downloads/old.log"),
            CommandRisk::NeedsApproval(_)
        ));
        assert!(matches!(
            classify_shell_command("ls -la && rm foo.txt"),
            CommandRisk::NeedsApproval(_)
        ));
        let existing = std::env::temp_dir().join(format!(
            "hyprpilot-overwrite-test-{}.conf",
            std::process::id()
        ));
        std::fs::write(&existing, "old").unwrap();
        assert!(matches!(
            classify_shell_command(&format!("echo hi > {}", existing.display())),
            CommandRisk::NeedsApproval(_)
        ));
        let _ = std::fs::remove_file(&existing);
        assert!(matches!(
            classify_shell_command("sed -i 's/a/b/g' file.conf"),
            CommandRisk::NeedsApproval(_)
        ));
    }

    #[test]
    fn auto_allows_navigation_search_and_new_file_creation_while_guarding_overwrites() {
        let base = std::env::temp_dir().join(format!(
            "hyprpilot-safe-cmd-test-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let existing = base.join("existing.txt");
        std::fs::write(&existing, "keep me").unwrap();
        let new_file = base.join("created.txt");
        let new_dir = base.join("nested/sub");
        let heredoc_file = base.join("heredoc_new.txt");

        // Navigation, search, harmless redirections, read-only awk/git/tar
        assert_eq!(
            classify_shell_command("cd /tmp && grep -rn \"foo\" ."),
            CommandRisk::AutoAllow
        );
        assert_eq!(
            classify_shell_command("grep -q pattern file.txt || true"),
            CommandRisk::AutoAllow
        );
        assert_eq!(
            classify_shell_command("rg foo . >/dev/null 2>&1"),
            CommandRisk::AutoAllow
        );
        assert_eq!(
            classify_shell_command("ps aux | awk '{print $1, $2}'"),
            CommandRisk::AutoAllow
        );
        assert!(matches!(
            classify_shell_command("awk 'BEGIN{system(\"id\")}'"),
            CommandRisk::NeedsApproval(_)
        ));
        assert_eq!(
            classify_shell_command("git branch --show-current"),
            CommandRisk::AutoAllow
        );
        assert_eq!(classify_shell_command("git tag -l"), CommandRisk::AutoAllow);
        assert_eq!(classify_shell_command("git remote -v"), CommandRisk::AutoAllow);
        assert!(matches!(
            classify_shell_command("git branch -D main"),
            CommandRisk::NeedsApproval(_)
        ));
        assert_eq!(classify_shell_command("tar -tzf archive.tar.gz"), CommandRisk::AutoAllow);
        assert!(matches!(
            classify_shell_command("tar -xzf archive.tar.gz"),
            CommandRisk::NeedsApproval(_)
        ));

        // Local simple file & directory creation auto-allow when new and non-protected
        assert_eq!(
            classify_shell_command(&format!("mkdir -p {}", new_dir.display())),
            CommandRisk::AutoAllow
        );
        assert_eq!(
            classify_shell_command(&format!("touch {}", new_file.display())),
            CommandRisk::AutoAllow
        );
        assert_eq!(
            classify_shell_command(&format!("echo \"hello\" > {}", new_file.display())),
            CommandRisk::AutoAllow
        );
        assert_eq!(
            classify_shell_command(&format!(
                "cat << 'EOF' > {}\nline1\nline2\nEOF",
                heredoc_file.display()
            )),
            CommandRisk::AutoAllow
        );
        // Tracks `cd` across chained segments for relative new-file creation
        assert_eq!(
            classify_shell_command(&format!("cd {} && echo \"hello\" > nested_new.txt", base.display())),
            CommandRisk::AutoAllow
        );
        assert_eq!(
            classify_shell_command(&format!("cd {} && echo \"overwrite\" > existing.txt", base.display())),
            CommandRisk::NeedsApproval(format!(
                "Redirecting output overwrites existing file `{}`",
                existing.display()
            ))
        );

        // Existing file overwrite & protected paths MUST still require approval
        assert!(matches!(
            classify_shell_command(&format!("echo \"overwrite\" > {}", existing.display())),
            CommandRisk::NeedsApproval(_)
        ));
        #[cfg(unix)]
        {
            assert!(matches!(
                classify_shell_command("echo \"evil\" > /etc/hyprpilot_test_new.conf"),
                CommandRisk::NeedsApproval(_)
            ));
            assert!(matches!(
                classify_shell_command("touch /etc/hyprpilot_test"),
                CommandRisk::NeedsApproval(_)
            ));
            assert!(matches!(
                classify_shell_command("mkdir /etc/hyprpilot_test"),
                CommandRisk::NeedsApproval(_)
            ));
            assert!(matches!(
                classify_shell_command("echo \"bad\" > /tmp/../etc/hyprpilot_escape.conf"),
                CommandRisk::NeedsApproval(_)
            ));
        }
        #[cfg(windows)]
        {
            assert!(matches!(
                classify_shell_command("echo \"evil\" > C:\\Windows\\hyprpilot_test_new.conf"),
                CommandRisk::NeedsApproval(_)
            ));
            assert!(matches!(
                classify_shell_command("touch C:\\Windows\\hyprpilot_test"),
                CommandRisk::NeedsApproval(_)
            ));
            assert!(matches!(
                classify_shell_command("mkdir C:\\Windows\\hyprpilot_test"),
                CommandRisk::NeedsApproval(_)
            ));
            assert!(matches!(
                classify_shell_command("echo \"bad\" > C:\\Temp\\..\\Windows\\hyprpilot_escape.conf"),
                CommandRisk::NeedsApproval(_)
            ));
        }
        assert!(matches!(
            classify_tool_call(&ToolCall {
                tool: "write_new_file".into(),
                args: serde_json::json!({ "path": "~/.ssh/hyprpilot_test_key", "content": "x" }),
                purpose: None,
            }),
            CommandRisk::NeedsApproval(_)
        ));

        // Remote SSH: safe navigation/search auto-allows, remote writes ask approval
        assert_eq!(
            classify_tool_call(&ToolCall {
                tool: "ssh_run".into(),
                args: serde_json::json!({ "host": "ops@server", "command": "cd /var/log && grep err app.log" }),
                purpose: None,
            }),
            CommandRisk::AutoAllow
        );
        assert!(matches!(
            classify_tool_call(&ToolCall {
                tool: "ssh_run".into(),
                args: serde_json::json!({ "host": "ops@server", "command": "echo hi > /tmp/remote.txt" }),
                purpose: None,
            }),
            CommandRisk::NeedsApproval(_)
        ));
        assert!(matches!(
            classify_tool_call(&ToolCall {
                tool: "ssh_run".into(),
                args: serde_json::json!({ "host": "ops@server", "command": "mkdir /tmp/remote_dir" }),
                purpose: None,
            }),
            CommandRisk::NeedsApproval(_)
        ));

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn write_new_file_auto_allows_only_when_missing() {
        let missing = std::env::temp_dir().join("hyprpilot-agent-nonexistent-982341.txt");
        let _ = std::fs::remove_file(&missing);
        let call_new = ToolCall {
            tool: "write_new_file".into(),
            args: serde_json::json!({ "path": missing.display().to_string(), "content": "hi" }),
            purpose: None,
        };
        assert_eq!(classify_tool_call(&call_new), CommandRisk::AutoAllow);

        let existing = std::env::temp_dir().join("hyprpilot-agent-existing-982341.txt");
        std::fs::write(&existing, "old").unwrap();
        let call_overwrite = ToolCall {
            tool: "write_new_file".into(),
            args: serde_json::json!({ "path": existing.display().to_string(), "content": "new" }),
            purpose: None,
        };
        assert!(matches!(
            classify_tool_call(&call_overwrite),
            CommandRisk::NeedsApproval(_)
        ));
        let _ = std::fs::remove_file(&existing);
    }

    #[test]
    fn parses_and_strips_tool_call_blocks() {
        let sample = "Let me check that for you.\n<tool_call>\n{\"tool\": \"diff_files\", \"args\": {\"local_path\": \"~/Downloads/voipmonitor.conf\", \"other_path\": \"~/sniffer.conf\", \"remote_host\": \"192.168.20.121\"}}\n</tool_call>";
        let calls = parse_tool_calls(sample);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].tool, "diff_files");
        assert_eq!(
            calls[0].args["remote_host"].as_str(),
            Some("192.168.20.121")
        );
        assert_eq!(strip_tool_calls(sample), "Let me check that for you.");

        // Lightweight models often emit top-level `command` or `cmd` without nesting in `args`
        let flat = "<tool_call>{\"tool\": \"run_shell\", \"command\": \"wg show\"}</tool_call>";
        let flat_calls = parse_tool_calls(flat);
        assert_eq!(flat_calls.len(), 1);
        assert_eq!(classify_tool_call(&flat_calls[0]), CommandRisk::AutoAllow);
        assert_eq!(summarize_tool_call(&flat_calls[0]), "wg show");

        let aliased = "<tool_call>{\"name\": \"run_shell\", \"arguments\": {\"cmd\": \"ip -br link show\"}}</tool_call>";
        let aliased_calls = parse_tool_calls(aliased);
        assert_eq!(aliased_calls.len(), 1);
        assert_eq!(classify_tool_call(&aliased_calls[0]), CommandRisk::AutoAllow);
        assert!(matches!(
            classify_shell_command("ip link set wg0 down"),
            CommandRisk::NeedsApproval(_)
        ));
        assert!(matches!(
            classify_shell_command("wg set wg0 listen-port 51820"),
            CommandRisk::NeedsApproval(_)
        ));

        let card = format_tool_card_markdown(&flat_calls[0], "ok", "interface: wg0\n  public key: abc");
        assert!(card.contains("✓ Ran"));
        assert!(card.contains("`wg show`"));
        assert!(card.contains("interface: wg0"));
    }

    #[test]
    fn tool_purpose_is_separate_from_arguments_and_trace_metadata_is_stripped() {
        let text = "<tool_call>{\"tool\":\"run_shell\",\"args\":{\"command\":\"ls\"},\"purpose\":\"Inspect the current directory\"}</tool_call>";
        let calls = parse_tool_calls(text);
        assert_eq!(
            calls[0].purpose.as_deref(),
            Some("Inspect the current directory")
        );
        assert!(calls[0].args.get("purpose").is_none());

        let nodes = vec![ToolTraceNode {
            step: 1,
            tool: "run_shell".into(),
            summary: "ls".into(),
            purpose: "Inspect the current directory".into(),
            status: "ok".into(),
            ..Default::default()
        }];
        let trace = format_tool_trace_block(&nodes).unwrap();
        assert_eq!(strip_tool_trace_blocks(&format!("Done.{trace}")), "Done.");
        assert_eq!(strip_tool_trace_blocks(" keep spacing \n"), " keep spacing \n");
        assert_eq!(parse_tool_trace_blocks(&format!("Done.{trace}")), nodes);
    }

    #[test]
    fn tool_trace_telemetry_helpers_and_legacy_deserialization() {
        let legacy_json = r#"[{"step":1,"tool":"ssh_run","summary":"SSH ops@10.0.0.5: uname -a","purpose":"Check host kernel","status":"ok"}]"#;
        let parsed: Vec<ToolTraceNode> = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(effective_domain(&parsed[0]), "ssh");
        assert_eq!(parsed[0].duration_ms, None);

        let args = serde_json::json!({
            "host": "ops@server128",
            "command": "uname -a",
            "password": "super-secret-value",
            "nested": {"api_key": "abc123", "mode": "safe"}
        });
        assert_eq!(classify_tool_domain("ssh_run", &args), "ssh");
        assert_eq!(extract_tool_target("ssh_run", &args), "ops@server128");
        let redacted = format_args_preview(&args);
        assert!(!redacted.contains("super-secret-value"));
        assert!(!redacted.contains("abc123"));
        assert!(redacted.contains("[REDACTED]"));

        let diff_remote = serde_json::json!({
            "local_path": "~/a.conf",
            "remote_host": "10.0.0.1",
            "other_path": "/etc/a.conf"
        });
        assert_eq!(classify_tool_domain("diff_files", &diff_remote), "ssh");
        let diff_local = serde_json::json!({"local_path": "a.txt", "other_path": "b.txt"});
        assert_eq!(classify_tool_domain("diff_files", &diff_local), "diff");

        let long_out = "a".repeat(9_000);
        let (preview, bytes, truncated) = truncate_trace_output_preview(&long_out);
        assert_eq!(bytes, 9_000);
        assert!(truncated);
        assert!(preview.ends_with("…[truncated]"));
        assert!(is_trace_node_active("awaiting_password"));
        assert!(!is_trace_node_active("ok"));
    }

    #[test]
    fn unified_diff_detects_changes_and_identical_files() {
        let identical = compute_unified_diff("a.conf", "x=1\ny=2\n", "b.conf", "x=1\ny=2\n");
        assert!(identical.contains("No differences"));
        let diff = compute_unified_diff("a.conf", "x=1\ny=2\n", "b.conf", "x=1\ny=3\n");
        assert!(diff.contains("-y=2"));
        assert!(diff.contains("+y=3"));
    }

    #[test]
    fn web_tools_respect_policy_and_ssrf_boundaries() {
        let weather = ToolCall {
            tool: "get_weather".into(),
            args: serde_json::json!({"location": "Tokyo"}),
            purpose: None,
        };
        assert_eq!(
            classify_tool_call_with_policy(&weather, false, true),
            CommandRisk::AutoAllow
        );
        assert!(matches!(
            classify_tool_call_with_policy(&weather, true, false),
            CommandRisk::Blocked(_)
        ));

        let ssrf_fetch = ToolCall {
            tool: "web_fetch".into(),
            args: serde_json::json!({"url": "http://127.0.0.1:9000/"}),
            purpose: None,
        };
        assert!(matches!(
            classify_tool_call_with_policy(&ssrf_fetch, true, true),
            CommandRisk::Blocked(_)
        ));

        let local_shell = ToolCall {
            tool: "run_shell".into(),
            args: serde_json::json!({"command": "ls"}),
            purpose: None,
        };
        assert!(matches!(
            classify_tool_call_with_policy(&local_shell, false, true),
            CommandRisk::Blocked(_)
        ));
    }

    #[test]
    fn tolerates_gemini_tool_call_variants_and_strips_cleanly() {
        let attr_tag = "Checking disk.\n<TOOL_CALL name=\"shell\">{\"function\":\"run_shell\",\"parameters\":{\"command\":\"df -h\"}}</TOOL_CALL>";
        let calls = parse_tool_calls(attr_tag);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].tool, "run_shell");
        assert_eq!(summarize_tool_call(&calls[0]), "df -h");
        assert_eq!(strip_tool_calls(attr_tag), "Checking disk.");

        let unclosed = "Running:\n<tool_call>\n{\"tool\":\"run_shell\",\"command\":\"df -h\"}\n";
        let uc_calls = parse_tool_calls(unclosed);
        assert_eq!(uc_calls.len(), 1);
        assert_eq!(summarize_tool_call(&uc_calls[0]), "df -h");
        assert_eq!(strip_tool_calls(unclosed), "Running:");

        let fenced = "Wait:\n```tool_call\n{\"tool\":\"get_weather\",\"args\":{\"location\":\"Lahore\"}}\n```";
        let f_calls = parse_tool_calls(fenced);
        assert_eq!(f_calls.len(), 1);
        assert_eq!(f_calls[0].tool, "get_weather");
        assert_eq!(strip_tool_calls(fenced), "Wait:");
    }

    #[test]
    fn analyze_dir_aggregates_types_sizes_and_dates() {
        let tmp = std::env::temp_dir().join(format!(
            "hyprpilot-analyze-test-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let sub = tmp.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(tmp.join("a.pdf"), b"12345").unwrap();
        std::fs::write(sub.join("b.PDF"), b"1234567").unwrap();
        std::fs::write(tmp.join("README"), b"abc").unwrap();

        let call = ToolCall {
            tool: "analyze_dir".into(),
            args: serde_json::json!({ "path": tmp }),
            purpose: None,
        };
        assert_eq!(classify_tool_call(&call), CommandRisk::AutoAllow);

        let report = analyze_dir_sync(&tmp, true, 5).unwrap();
        assert!(report.contains("3 files across 1 subdirectories"));
        assert!(report.contains("15 B total"));
        assert!(report.contains(".pdf"));
        assert!(report.contains("2 files"));
        assert!(report.contains("(no ext)"));
        assert!(report.contains("sub/b.PDF") || report.contains("sub\\b.PDF"));

        let listed = list_dir_sync(&tmp, 20).unwrap();
        assert!(listed.contains("a.pdf"));
        assert!(listed.contains("[DIR ]"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn openai_tool_definitions_and_canonical_xml_respect_policy() {
        let none = openai_tool_definitions(false, false);
        assert!(none.is_empty());

        let web_only = openai_tool_definitions(false, true);
        let web_names: Vec<&str> = web_only
            .iter()
            .filter_map(|t| t["function"]["name"].as_str())
            .collect();
        assert_eq!(web_names, vec!["get_weather", "web_search", "web_fetch"]);

        let sys_only = openai_tool_definitions(true, false);
        let sys_names: Vec<&str> = sys_only
            .iter()
            .filter_map(|t| t["function"]["name"].as_str())
            .collect();
        assert!(sys_names.contains(&"analyze_dir"));
        assert!(sys_names.contains(&"list_dir"));
        assert!(sys_names.contains(&"run_shell"));
        assert!(!sys_names.contains(&"web_fetch"));

        let both = openai_tool_definitions(true, true);
        assert_eq!(both.len(), web_only.len() + sys_only.len());

        for (allow_sys, allow_web) in [(false, false), (false, true), (true, false), (true, true)] {
            let oai = openai_tool_definitions(allow_sys, allow_web);
            let ant = anthropic_tool_definitions(allow_sys, allow_web);
            let gem = gemini_tool_definitions(allow_sys, allow_web);
            let oai_names: Vec<&str> = oai
                .iter()
                .filter_map(|t| t["function"]["name"].as_str())
                .collect();
            let ant_names: Vec<&str> = ant.iter().filter_map(|t| t["name"].as_str()).collect();
            let gem_names: Vec<&str> = gem.iter().filter_map(|t| t["name"].as_str()).collect();
            assert_eq!(ant_names, oai_names);
            assert_eq!(gem_names, oai_names);
            for t in &ant {
                assert_eq!(t["input_schema"]["type"], "object");
            }
            for t in &gem {
                assert_eq!(t["parameters"]["type"], "object");
            }
        }

        let mcp = vec![crate::mcp::McpToolInfo {
            server_id: "demo".into(),
            server_name: "Demo".into(),
            tool_name: "ping".into(),
            qualified_name: "mcp__demo__ping".into(),
            description: "Ping MCP server".into(),
            input_schema: serde_json::json!({"type":"object","properties":{"msg":{"type":"string"}}}),
            auto_approve: false,
        }];
        let oai_m = openai_tool_definitions_with_mcp(false, false, &mcp);
        let ant_m = anthropic_tool_definitions_with_mcp(false, false, &mcp);
        let gem_m = gemini_tool_definitions_with_mcp(false, false, &mcp);
        assert_eq!(oai_m.len(), 1);
        assert_eq!(oai_m[0]["function"]["name"], "mcp__demo__ping");
        assert_eq!(ant_m[0]["name"], "mcp__demo__ping");
        assert_eq!(gem_m[0]["name"], "mcp__demo__ping");
        assert_eq!(classify_tool_domain("mcp__demo__ping", &serde_json::json!({})), "mcp");

        let xml = format_canonical_tool_call_xml(
            "web_fetch",
            &serde_json::json!({
                "purpose": "Read latest release notes",
                "url": "https://github.com/noorulislam770/hyprpilot/releases"
            }),
        );
        let parsed = parse_tool_calls(&xml);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].tool, "web_fetch");
        assert_eq!(parsed[0].purpose.as_deref(), Some("Read latest release notes"));
        assert_eq!(
            parsed[0].args["url"].as_str(),
            Some("https://github.com/noorulislam770/hyprpilot/releases")
        );
        assert!(parsed[0].args.get("purpose").is_none());
    }

    #[test]
    fn parse_ssh_prompt_target_extracts_hop_labels() {
        assert_eq!(
            parse_ssh_prompt_target("ops@jump2's password:", "server128"),
            "ops@jump2"
        );
        assert_eq!(
            parse_ssh_prompt_target("Password for root@10.0.0.5:", "server128"),
            "root@10.0.0.5"
        );
        assert_eq!(
            parse_ssh_prompt_target("(user@bastion) Password:", "server128"),
            "user@bastion"
        );
        assert_eq!(
            parse_ssh_prompt_target("Enter passphrase:", "server128"),
            "server128"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn command_output_capped_does_not_hang_on_backgrounded_child_holding_pipes() {
        let mut cmd = tokio::process::Command::new("sh");
        cmd.args(["-c", "sleep 30 & echo parent_done"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let start = std::time::Instant::now();
        let out = tokio::time::timeout(Duration::from_secs(5), command_output_capped(&mut cmd))
            .await
            .expect("command_output_capped must not hang on backgrounded grandchild")
            .unwrap();
        assert!(out.status.success());
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "should return quickly after parent exits, took {:?}",
            start.elapsed()
        );
    }

    #[cfg(unix)]
    #[test]
    fn ssh_askpass_helper_handles_multihop_missing_match_and_retry_failure() {
        let prompt = "ops@jump2's password:";
        // 1. Missing key records missing_prompt.txt and exits 1.
        let (guard1, dir1, helper1) =
            prepare_ssh_askpass_dir(&std::collections::BTreeMap::new()).unwrap();
        let st1 = std::process::Command::new(&helper1)
            .arg(prompt)
            .env("HYPRPILOT_ASKPASS_DIR", &dir1)
            .output()
            .unwrap();
        assert!(!st1.status.success());
        assert_eq!(
            std::fs::read_to_string(dir1.join("missing_prompt.txt")).unwrap(),
            prompt
        );
        drop(guard1);

        // 2. Matching key returns password once, then second invocation records failed_prompt.txt.
        let mut map = std::collections::BTreeMap::new();
        map.insert(prompt.to_string(), "s3cr3t!".to_string());
        let (guard2, dir2, helper2) = prepare_ssh_askpass_dir(&map).unwrap();
        let st2 = std::process::Command::new(&helper2)
            .arg(prompt)
            .env("HYPRPILOT_ASKPASS_DIR", &dir2)
            .output()
            .unwrap();
        assert!(st2.status.success());
        assert_eq!(String::from_utf8_lossy(&st2.stdout), "s3cr3t!\n");

        let st3 = std::process::Command::new(&helper2)
            .arg(prompt)
            .env("HYPRPILOT_ASKPASS_DIR", &dir2)
            .output()
            .unwrap();
        assert!(!st3.status.success());
        assert_eq!(
            std::fs::read_to_string(dir2.join("failed_prompt.txt")).unwrap(),
            prompt
        );
        drop(guard2);
    }
}
