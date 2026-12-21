//! A Model Context Protocol server, so an AI assistant such as Claude can search the tracker and keep it up
//! to date. It speaks JSON-RPC over standard input and output: the assistant starts `mcp:serve` as a local
//! process and exchanges one JSON message per line with it.

mod tools;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

/// Protocol revisions this server can speak, newest first.
const PROTOCOL_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const INSTRUCTIONS: &str = "Job Tracker holds the user's job applications: where they applied, each application's \
status, and a timeline of interviews, assignments, offers and rejections. Search before adding, so the same \
application isn't recorded twice. Record what happens to an application as timeline events: an interview or a \
rejection moves the status forward by itself. Dates are written as YYYY-MM-DD.";

/// Serve until the client closes standard input.
pub async fn serve() -> laravel::Result<()> {
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut output = tokio::io::stdout();

    while let Some(line) = lines.next_line().await? {
        if line.trim().is_empty() {
            continue;
        }

        if let Some(response) = handle_line(&line).await {
            output.write_all(response.to_string().as_bytes()).await?;
            output.write_all(b"\n").await?;
            output.flush().await?;
        }
    }

    Ok(())
}

/// Answer one line of input. Notifications get no answer.
pub async fn handle_line(line: &str) -> Option<Value> {
    match serde_json::from_str::<Value>(line) {
        Ok(Value::Array(batch)) => {
            let mut responses = Vec::new();

            for message in &batch {
                responses.extend(handle(message).await);
            }

            (!responses.is_empty()).then_some(Value::Array(responses))
        }
        Ok(message) => handle(&message).await,
        Err(error) => Some(failure(
            &Value::Null,
            PARSE_ERROR,
            &format!("The message is not valid JSON: {error}"),
        )),
    }
}

/// Answer one JSON-RPC message.
pub async fn handle(message: &Value) -> Option<Value> {
    let id = message.get("id").filter(|id| !id.is_null());

    let Some(method) = message.get("method").and_then(Value::as_str) else {
        // A response to something we never asked, or not a request at all...
        return id
            .filter(|_| message.get("result").is_none() && message.get("error").is_none())
            .map(|id| failure(id, INVALID_REQUEST, "The message has no method."));
    };

    let id = id?;
    let params = message.get("params").cloned().unwrap_or(Value::Null);

    let result = match method {
        "initialize" => Ok(initialize(&params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools::definitions() })),
        "tools/call" => call_tool(&params).await,
        _ => Err((METHOD_NOT_FOUND, format!("This server does not support `{method}`."))),
    };

    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => failure(id, code, &message),
    })
}

fn initialize(params: &Value) -> Value {
    let requested = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let version = PROTOCOL_VERSIONS
        .iter()
        .find(|version| **version == requested)
        .unwrap_or(&PROTOCOL_VERSIONS[0]);

    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "job-tracker", "title": "Job Tracker", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

async fn call_tool(params: &Value) -> Result<Value, (i64, String)> {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return Err((INVALID_PARAMS, "Name the tool to call.".to_owned()));
    };

    if !tools::exists(name) {
        return Err((INVALID_PARAMS, format!("There is no tool called `{name}`.")));
    }

    let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

    // What went wrong inside a tool is for the assistant to read and act on, so it travels as a result...
    Ok(match tools::call(name, &arguments).await {
        Ok(result) => json!({
            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&result).unwrap_or_default() }],
            "structuredContent": result,
            "isError": false,
        }),
        Err(message) => json!({ "content": [{ "type": "text", "text": message }], "isError": true }),
    })
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
