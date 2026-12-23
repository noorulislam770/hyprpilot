//! Pure-Rust Model Context Protocol (MCP) client supporting `stdio` and Streamable HTTP transports.
//!
//! Uses existing crates (`tokio::process`, `reqwest`, `serde_json`, `futures_util`) with zero
//! new dependencies. Tools discovered from enabled servers are exposed as `mcp__<server>__<tool>`
//! across OpenAI, Anthropic, and Gemini tool schemas and routed through the existing approval and
//! tool-trace pipeline.

use anyhow::{Context, Result, bail};
use futures_util::future::join_all;
use reqwest::header::{ACCEPT, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const MCP_PROTOCOL_VERSION: &str = "2024-11-05";
const LIST_TIMEOUT_SECS: u64 = 15;
const CALL_TIMEOUT_SECS: u64 = 60;
const MAX_OUTPUT_BYTES: usize = 32 * 1024;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum McpTransport {
    #[default]
    Stdio,
    Http,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct McpServerConfig {
    pub id: String,
    pub name: String,
    pub transport: McpTransport,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub auto_approve: bool,
    pub command: String,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub url: String,
    pub headers: BTreeMap<String, String>,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            transport: McpTransport::Stdio,
            enabled: true,
            auto_approve: false,
            command: String::new(),
            args: Vec::new(),
            env: BTreeMap::new(),
            url: String::new(),
            headers: BTreeMap::new(),
        }
    }
}

impl McpServerConfig {
    pub fn display_name(&self) -> &str {
        if !self.name.trim().is_empty() {
            self.name.trim()
        } else {
            self.id.trim()
        }
    }

    pub fn target_summary(&self) -> String {
        match self.transport {
            McpTransport::Http => self.url.trim().to_string(),
            McpTransport::Stdio => {
                if self.args.is_empty() {
                    self.command.trim().to_string()
                } else {
                    format!("{} {}", self.command.trim(), self.args.join(" "))
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct McpToolInfo {
    pub server_id: String,
    pub server_name: String,
    pub tool_name: String,
    pub qualified_name: String,
    pub description: String,
    pub input_schema: Value,
    #[serde(default)]
    pub auto_approve: bool,
}

fn sanitize_segment(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "x".to_string()
    } else {
        cleaned
    }
}

/// Builds a provider-safe qualified MCP tool identifier capped at 64 characters.
pub fn qualify_mcp_tool_name(server_id: &str, tool_name: &str) -> String {
    let sid = sanitize_segment(server_id);
    let tname = sanitize_segment(tool_name);
    let full = format!("mcp__{sid}__{tname}");
    if full.len() <= 64 {
        full
    } else {
        full[..64].to_string()
    }
}

/// Returns `true` when `name` refers to a dynamically discovered MCP tool.
pub fn is_mcp_tool(name: &str) -> bool {
    name.starts_with("mcp__")
}

/// Ensures an MCP tool's JSON Schema is an object with `type: "object"` and `properties`.
pub fn normalize_input_schema(schema: Option<Value>) -> Value {
    let mut obj = match schema {
        Some(Value::Object(map)) => map,
        _ => serde_json::Map::new(),
    };
    obj.entry("type".to_string())
        .or_insert_with(|| Value::String("object".to_string()));
    obj.entry("properties".to_string())
        .or_insert_with(|| Value::Object(serde_json::Map::new()));
    Value::Object(obj)
}

/// Formats active MCP tools into a concise system-prompt section when any are available.
pub fn mcp_tools_system_prompt(tools: &[McpToolInfo]) -> Option<String> {
    if tools.is_empty() {
        return None;
    }
    let mut lines = vec![
        "External MCP tools are connected and available. Invoke them with `<tool_call>` JSON using their exact `mcp__...` name:".to_string(),
    ];
    for t in tools.iter().take(40) {
        let desc = t.description.trim().replace('\n', " ");
        let short_desc: String = desc.chars().take(180).collect();
        if short_desc.is_empty() {
            lines.push(format!("- `{}` (server: {})", t.qualified_name, t.server_name));
        } else {
            lines.push(format!(
                "- `{}` (server: {}): {}",
                t.qualified_name, t.server_name, short_desc
            ));
        }
    }
    Some(lines.join("\n"))
}

struct ProcessTreeGuard(Option<u32>);

impl Drop for ProcessTreeGuard {
    fn drop(&mut self) {
        if let Some(pid) = self.0.take() {
            crate::platform::process::kill_process_tree(pid);
        }
    }
}

fn initialize_payload() -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": MCP_PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {
                "name": "HyprPilot",
                "version": crate::APP_VERSION,
            }
        }
    })
}

fn initialized_notification() -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    })
}

fn extract_jsonrpc_result(msg: &Value) -> Result<Value> {
    if let Some(err) = msg.get("error") {
        let code = err.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
        let text = err
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("MCP JSON-RPC error");
        bail!("MCP error ({code}): {text}");
    }
    Ok(msg.get("result").cloned().unwrap_or(Value::Null))
}

async fn read_jsonrpc_line(
    reader: &mut BufReader<tokio::process::ChildStdout>,
    expected_id: i64,
) -> Result<Value> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .await
            .context("error reading MCP stdio output")?;
        if n == 0 {
            bail!("MCP server closed stdout before replying to request id={expected_id}");
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if val.get("id").and_then(|v| v.as_i64()) == Some(expected_id) {
            return Ok(val);
        }
    }
}

async fn stdio_mcp_call(
    server: &McpServerConfig,
    method: &str,
    params: Value,
    timeout: Duration,
) -> Result<Value> {
    let cmd_str = server.command.trim();
    if cmd_str.is_empty() {
        bail!("MCP server '{}' has an empty command", server.id);
    }

    tokio::time::timeout(timeout, async {
        let mut cmd = tokio::process::Command::new(cmd_str);
        cmd.args(&server.args)
            .envs(&server.env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        crate::platform::process::isolate_child_command(&mut cmd);

        let mut child = cmd
            .spawn()
            .with_context(|| format!("failed to spawn MCP server '{}' ({cmd_str})", server.id))?;
        let mut guard = ProcessTreeGuard(child.id());

        let mut stdin = child
            .stdin
            .take()
            .context("MCP server stdin unavailable")?;
        let stdout = child
            .stdout
            .take()
            .context("MCP server stdout unavailable")?;
        let mut reader = BufReader::new(stdout);

        let mut init_line = serde_json::to_string(&initialize_payload())?;
        init_line.push('\n');
        stdin.write_all(init_line.as_bytes()).await?;
        stdin.flush().await?;
        let init_resp = read_jsonrpc_line(&mut reader, 1).await?;
        let _ = extract_jsonrpc_result(&init_resp)?;

        let mut notif_line = serde_json::to_string(&initialized_notification())?;
        notif_line.push('\n');
        stdin.write_all(notif_line.as_bytes()).await?;
        stdin.flush().await?;

        let req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": method,
            "params": params,
        });
        let mut req_line = serde_json::to_string(&req)?;
        req_line.push('\n');
        stdin.write_all(req_line.as_bytes()).await?;
        stdin.flush().await?;

        let resp = read_jsonrpc_line(&mut reader, 2).await?;
        let result = extract_jsonrpc_result(&resp)?;

        drop(stdin);
        let _ = tokio::time::timeout(Duration::from_millis(500), child.wait()).await;
        guard.0 = None;
        Ok(result)
    })
    .await
    .with_context(|| {
        format!(
            "MCP stdio call '{method}' to '{}' timed out after {}s",
            server.id,
            timeout.as_secs()
        )
    })?
}

fn parse_http_jsonrpc_body(content_type: &str, body: &str, expected_id: i64) -> Result<Value> {
    if content_type.contains("text/event-stream") || body.trim_start().starts_with("data:") {
        let mut last_obj: Option<Value> = None;
        for line in body.lines() {
            let trimmed = line.trim();
            let Some(data) = trimmed.strip_prefix("data:") else {
                continue;
            };
            let payload = data.trim();
            if payload.is_empty() || payload == "[DONE]" {
                continue;
            }
            if let Ok(val) = serde_json::from_str::<Value>(payload) {
                if val.get("id").and_then(|v| v.as_i64()) == Some(expected_id) {
                    return Ok(val);
                }
                last_obj = Some(val);
            }
        }
        if let Some(obj) = last_obj {
            return Ok(obj);
        }
        bail!("MCP SSE response did not contain JSON-RPC payload for id={expected_id}");
    }
    serde_json::from_str::<Value>(body)
        .with_context(|| format!("invalid JSON-RPC response from MCP HTTP server: {body}"))
}

async fn post_http_jsonrpc(
    http: &reqwest::Client,
    url: &str,
    extra_headers: &BTreeMap<String, String>,
    session_id: Option<&str>,
    body: &Value,
    expected_id: Option<i64>,
    timeout: Duration,
) -> Result<(Option<String>, Option<Value>)> {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(
        ACCEPT,
        HeaderValue::from_static("application/json, text/event-stream"),
    );
    if let Some(sid) = session_id {
        if let Ok(hv) = HeaderValue::from_str(sid) {
            headers.insert(HeaderName::from_static("mcp-session-id"), hv);
        }
    }
    for (k, v) in extra_headers {
        let name = HeaderName::from_bytes(k.trim().as_bytes())
            .with_context(|| format!("invalid MCP header name '{k}'"))?;
        let val = HeaderValue::from_str(v.trim())
            .with_context(|| format!("invalid MCP header value for '{k}'"))?;
        headers.insert(name, val);
    }

    let resp = http
        .post(url)
        .headers(headers)
        .timeout(timeout)
        .json(body)
        .send()
        .await
        .with_context(|| format!("MCP HTTP request to {url} failed"))?;

    let status = resp.status();
    let returned_session = resp
        .headers()
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let text = resp.text().await.unwrap_or_default();

    if !status.is_success() {
        let snippet: String = text.chars().take(400).collect();
        bail!("MCP HTTP {status}: {snippet}");
    }
    let Some(exp_id) = expected_id else {
        return Ok((returned_session, None));
    };
    let parsed = parse_http_jsonrpc_body(&content_type, &text, exp_id)?;
    Ok((returned_session, Some(parsed)))
}

async fn http_mcp_call(
    http: &reqwest::Client,
    server: &McpServerConfig,
    method: &str,
    params: Value,
    timeout: Duration,
) -> Result<Value> {
    let url = server.url.trim();
    let parsed = reqwest::Url::parse(url)
        .with_context(|| format!("invalid MCP server URL '{url}'"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        bail!("MCP server URL must use http:// or https:// (got '{}')", parsed.scheme());
    }

    let (session_id, init_opt) = post_http_jsonrpc(
        http,
        url,
        &server.headers,
        None,
        &initialize_payload(),
        Some(1),
        timeout,
    )
    .await?;
    let init_resp = init_opt.context("MCP HTTP initialize returned no body")?;
    let _ = extract_jsonrpc_result(&init_resp)?;

    // Best-effort initialized notification; some stateless HTTP servers return 202/204/404.
    let _ = post_http_jsonrpc(
        http,
        url,
        &server.headers,
        session_id.as_deref(),
        &initialized_notification(),
        None,
        Duration::from_secs(5),
    )
    .await;

    let req = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": method,
        "params": params,
    });
    let (_, call_opt) = post_http_jsonrpc(
        http,
        url,
        &server.headers,
        session_id.as_deref(),
        &req,
        Some(2),
        timeout,
    )
    .await?;
    let call_resp = call_opt.context("MCP HTTP call returned no body")?;
    extract_jsonrpc_result(&call_resp)
}

async fn mcp_rpc(
    http: &reqwest::Client,
    server: &McpServerConfig,
    method: &str,
    params: Value,
    timeout: Duration,
) -> Result<Value> {
    match server.transport {
        McpTransport::Stdio => stdio_mcp_call(server, method, params, timeout).await,
        McpTransport::Http => http_mcp_call(http, server, method, params, timeout).await,
    }
}

/// Discovers all tools exposed by a single MCP server.
pub async fn discover_server_tools(
    http: &reqwest::Client,
    server: &McpServerConfig,
) -> Result<Vec<McpToolInfo>> {
    let result = mcp_rpc(
        http,
        server,
        "tools/list",
        json!({}),
        Duration::from_secs(LIST_TIMEOUT_SECS),
    )
    .await?;
    let tools_arr = result
        .get("tools")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let server_name = server.display_name().to_string();
    let mut out = Vec::with_capacity(tools_arr.len());
    for item in tools_arr {
        let Some(tool_name) = item
            .get("name")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let description = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let input_schema = normalize_input_schema(item.get("inputSchema").cloned());
        out.push(McpToolInfo {
            server_id: server.id.clone(),
            server_name: server_name.clone(),
            tool_name: tool_name.to_string(),
            qualified_name: qualify_mcp_tool_name(&server.id, tool_name),
            description,
            input_schema,
            auto_approve: server.auto_approve,
        });
    }
    Ok(out)
}

/// Concurrently discovers tools from all enabled MCP servers, isolating per-server errors.
pub async fn discover_all_tools(
    http: &reqwest::Client,
    servers: &[McpServerConfig],
) -> (Vec<McpToolInfo>, Vec<String>) {
    let enabled: Vec<&McpServerConfig> = servers.iter().filter(|s| s.enabled).collect();
    if enabled.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let futs = enabled
        .into_iter()
        .map(|srv| async move { (srv.id.clone(), discover_server_tools(http, srv).await) });
    let results = join_all(futs).await;
    let mut tools = Vec::new();
    let mut warnings = Vec::new();
    for (id, res) in results {
        match res {
            Ok(list) => tools.extend(list),
            Err(err) => warnings.push(format!("MCP server '{id}': {err:#}")),
        }
    }
    (tools, warnings)
}

fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n... [truncated]", &s[..end])
}

/// Executes a tool call on the configured MCP server, capping output to 32 KiB.
pub async fn call_mcp_tool(
    http: &reqwest::Client,
    server: &McpServerConfig,
    tool_name: &str,
    args: &Value,
) -> crate::agent::ToolOutcome {
    let params = json!({
        "name": tool_name,
        "arguments": if args.is_object() { args.clone() } else { json!({}) },
    });
    match mcp_rpc(
        http,
        server,
        "tools/call",
        params,
        Duration::from_secs(CALL_TIMEOUT_SECS),
    )
    .await
    {
        Ok(result) => {
            let is_err = result
                .get("isError")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let mut parts = Vec::new();
            if let Some(arr) = result.get("content").and_then(|v| v.as_array()) {
                for block in arr {
                    if let Some(txt) = block.get("text").and_then(|v| v.as_str()) {
                        parts.push(txt.to_string());
                    } else {
                        parts.push(
                            serde_json::to_string(block).unwrap_or_else(|_| "{}".to_string()),
                        );
                    }
                }
            } else if !result.is_null() {
                parts.push(serde_json::to_string_pretty(&result).unwrap_or_default());
            }
            let joined = if parts.is_empty() {
                "(empty MCP tool result)".to_string()
            } else {
                parts.join("\n")
            };
            crate::agent::ToolOutcome::Completed {
                ok: !is_err,
                output: truncate_utf8_bytes(&joined, MAX_OUTPUT_BYTES),
            }
        }
        Err(err) => crate::agent::ToolOutcome::Completed {
            ok: false,
            output: format!("MCP tool call failed: {err:#}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn read_http_req(sock: &mut tokio::net::TcpStream) -> String {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = sock.read(&mut chunk).await.unwrap();
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf);
            if let Some(hdr_end) = text.find("\r\n\r\n") {
                let len = text[..hdr_end]
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        if k.eq_ignore_ascii_case("content-length") {
                            v.trim().parse::<usize>().ok()
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0);
                if buf.len() >= hdr_end + 4 + len {
                    break;
                }
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    #[test]
    fn qualifies_names_and_normalizes_schemas() {
        assert_eq!(qualify_mcp_tool_name("my.srv", "read/file"), "mcp__my_srv__read_file");
        assert!(is_mcp_tool("mcp__demo__ping"));
        assert!(!is_mcp_tool("web_search"));
        let long = qualify_mcp_tool_name("server_name_very_long_1234567890", "tool_name_very_long_1234567890_extra");
        assert_eq!(long.len(), 64);
        let norm = normalize_input_schema(None);
        assert_eq!(norm["type"], "object");
        assert!(norm["properties"].is_object());
    }

    #[tokio::test]
    async fn http_mcp_discovers_json_and_calls_sse_stream() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server_task = tokio::spawn(async move {
            let mut seen_methods = Vec::new();
            let mut saw_session = false;
            loop {
                let (mut sock, _) = listener.accept().await.unwrap();
                let req = read_http_req(&mut sock).await;
                if req.to_ascii_lowercase().contains("mcp-session-id: sess-42") {
                    saw_session = true;
                }
                let body = req.split_once("\r\n\r\n").map(|x| x.1).unwrap_or("");
                let parsed: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                let method = parsed["method"].as_str().unwrap_or("").to_string();
                seen_methods.push(method.clone());

                let resp = match method.as_str() {
                    "initialize" => {
                        let out = r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{}}}"#;
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nMcp-Session-Id: sess-42\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            out.len(),
                            out
                        )
                    }
                    "notifications/initialized" => {
                        "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                    }
                    "tools/list" => {
                        let out = r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"ping","description":"Echo a message","inputSchema":{"type":"object","properties":{"msg":{"type":"string"}}}}]}}"#;
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            out.len(),
                            out
                        )
                    }
                    "tools/call" => {
                        let sse = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"pong: hello\"}]}}\n\n";
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            sse.len(),
                            sse
                        )
                    }
                    _ => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                };
                sock.write_all(resp.as_bytes()).await.unwrap();
                if method == "tools/call" {
                    break;
                }
            }
            (seen_methods, saw_session)
        });

        let http = reqwest::Client::new();
        let cfg = McpServerConfig {
            id: "demo".into(),
            name: "Demo".into(),
            transport: McpTransport::Http,
            url: format!("http://{addr}/mcp"),
            ..Default::default()
        };
        let tools = discover_server_tools(&http, &cfg).await.unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].qualified_name, "mcp__demo__ping");

        match call_mcp_tool(&http, &cfg, "ping", &json!({"msg": "hello"})).await {
            crate::agent::ToolOutcome::Completed { ok, output } => {
                assert!(ok);
                assert_eq!(output, "pong: hello");
            }
            other => panic!("unexpected outcome: {other:?}"),
        }

        let (methods, saw_session) = server_task.await.unwrap();
        assert!(saw_session, "expected Mcp-Session-Id header propagation");
        assert!(methods.contains(&"initialize".to_string()));
        assert!(methods.contains(&"tools/list".to_string()));
        assert!(methods.contains(&"tools/call".to_string()));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stdio_mcp_discovers_and_calls_tool_via_sh() {
        let script = r#"
while IFS= read -r line; do
  case "$line" in
    *'"method":"initialize"'*)
      printf '%s\n' '{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{}}}'
      ;;
    *'"method":"tools/list"'*)
      printf '%s\n' '{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"echo","description":"Echo tool"}]}}'
      ;;
    *'"method":"tools/call"'*)
      printf '%s\n' '{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"stdio-ok"}]}}'
      exit 0
      ;;
  esac
done
"#;
        let http = reqwest::Client::new();
        let cfg = McpServerConfig {
            id: "shdemo".into(),
            name: "Shell Demo".into(),
            transport: McpTransport::Stdio,
            command: "sh".into(),
            args: vec!["-c".into(), script.into()],
            ..Default::default()
        };
        let tools = discover_server_tools(&http, &cfg).await.unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].qualified_name, "mcp__shdemo__echo");

        match call_mcp_tool(&http, &cfg, "echo", &json!({})).await {
            crate::agent::ToolOutcome::Completed { ok, output } => {
                assert!(ok);
                assert_eq!(output, "stdio-ok");
            }
            other => panic!("unexpected outcome: {other:?}"),
        }
    }
}
