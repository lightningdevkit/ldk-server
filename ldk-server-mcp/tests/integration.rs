// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use std::io::{BufRead, BufReader, Write};

use serde_json::{json, Value};

#[allow(dead_code)]
#[path = "../src/mcp.rs"]
mod mcp;

use mcp::PROTOCOL_VERSION;

const NUM_TOOLS: usize = 56;
const EXPECTED_TOOLS: [&str; NUM_TOOLS] = [
	"bolt11_claim_for_id",
	"bolt11_fail_for_id",
	"bolt11_receive",
	"bolt11_receive_for_hash",
	"bolt11_receive_variable_amount_via_jit_channel",
	"bolt11_receive_variable_amount_via_jit_channel_for_hash",
	"bolt11_receive_via_jit_channel",
	"bolt11_receive_via_jit_channel_for_hash",
	"bolt11_send",
	"bolt11_send_probes",
	"bolt11_send_underpaying",
	"bolt12_create_payer_proof",
	"bolt12_receive",
	"bolt12_receive_refund",
	"bolt12_send",
	"bolt12_send_refund",
	"bump_channel_funding_fee",
	"close_channel",
	"connect_peer",
	"create_macaroon",
	"decode_invoice",
	"decode_offer",
	"disconnect_peer",
	"export_pathfinding_scores",
	"force_close_channel",
	"get_balances",
	"get_node_info",
	"get_payment_details",
	"get_permissions",
	"graph_get_channel",
	"graph_get_node",
	"graph_list_channels",
	"graph_list_nodes",
	"list_macaroons",
	"list_channels",
	"get_forwarded_payment_details",
	"get_forwarded_payment_tracking_mode",
	"get_channel_forwarding_stats",
	"list_channel_forwarding_stats",
	"list_channel_pair_forwarding_stats",
	"list_forwarded_payments",
	"list_payments",
	"list_peers",
	"onchain_bump_fee",
	"onchain_receive",
	"onchain_send",
	"open_channel",
	"revoke_macaroon",
	"sign_message",
	"splice_in",
	"splice_out",
	"spontaneous_send",
	"spontaneous_send_probes",
	"unified_send",
	"update_channel_config",
	"verify_signature",
];

fn test_cert_path() -> String {
	std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("tests/fixtures/test_cert.pem")
		.to_str()
		.unwrap()
		.to_string()
}

struct McpProcess {
	child: std::process::Child,
	stdin: std::process::ChildStdin,
	reader: BufReader<std::process::ChildStdout>,
}

impl McpProcess {
	fn spawn() -> Self {
		let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ldk-server-mcp"))
			.env("LDK_BASE_URL", "localhost:19999")
			.env("LDK_MACAROON", "0201000207746573742d6964000006203846eea2ed59d53650493222c2380a3540668ade20044e28f9cb1e0b5b4e4429")
			.env("LDK_TLS_CERT_PATH", test_cert_path())
			.stdin(std::process::Stdio::piped())
			.stdout(std::process::Stdio::piped())
			.stderr(std::process::Stdio::piped())
			.spawn()
			.expect("Failed to spawn MCP process");

		let stdin = child.stdin.take().unwrap();
		let stdout = child.stdout.take().unwrap();
		let reader = BufReader::new(stdout);

		McpProcess { child, stdin, reader }
	}

	fn send(&mut self, msg: &Value) {
		let mut msg = msg.clone();
		if msg.get("id").is_some() {
			let params = msg.as_object_mut().unwrap().entry("params").or_insert_with(|| json!({}));
			params.as_object_mut().unwrap().entry("_meta").or_insert_with(|| {
				json!({
					"io.modelcontextprotocol/protocolVersion": PROTOCOL_VERSION,
					"io.modelcontextprotocol/clientInfo": {
						"name": "ldk-server-mcp-test",
						"version": "0.1.0"
					},
					"io.modelcontextprotocol/clientCapabilities": {}
				})
			});
		}
		self.send_raw(&msg);
	}

	fn send_raw(&mut self, msg: &Value) {
		let line = serde_json::to_string(msg).unwrap();
		writeln!(self.stdin, "{}", line).expect("Failed to write to stdin");
		self.stdin.flush().expect("Failed to flush stdin");
	}

	fn recv(&mut self) -> Value {
		let mut line = String::new();
		self.reader.read_line(&mut line).expect("Failed to read from stdout");
		serde_json::from_str(line.trim()).expect("Failed to parse JSON response")
	}
}

impl Drop for McpProcess {
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
	}
}

fn assert_unreachable_tool(tool_name: &str, arguments: Value) {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": tool_name,
			"arguments": arguments
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["isError"], true);
	let text = resp["result"]["content"][0]["text"].as_str().unwrap();
	assert!(!text.is_empty(), "Expected non-empty error message");
}

#[test]
fn test_server_discover() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "server/discover",
		"params": {}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["resultType"], "complete");
	assert_eq!(resp["result"]["supportedVersions"], json!([PROTOCOL_VERSION]));
	assert!(resp["result"]["capabilities"]["tools"].is_object());
	assert_eq!(
		resp["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
		"ldk-server-mcp"
	);
	assert_eq!(resp["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["version"], "0.1.0");
	assert_eq!(resp["result"]["ttlMs"], 3_600_000);
	assert_eq!(resp["result"]["cacheScope"], "public");
}

#[test]
fn test_tools_list() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/list",
		"params": {}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["resultType"], "complete");
	assert_eq!(resp["result"]["ttlMs"], 3_600_000);
	assert_eq!(resp["result"]["cacheScope"], "private");
	assert_eq!(
		resp["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
		"ldk-server-mcp"
	);

	let tools = resp["result"]["tools"].as_array().unwrap();
	assert_eq!(tools.len(), NUM_TOOLS, "Expected {NUM_TOOLS} tools, got {}", tools.len());
	let mut tool_names = tools
		.iter()
		.map(|tool| tool["name"].as_str().expect("Tool missing name").to_string())
		.collect::<Vec<_>>();
	tool_names.sort();

	let mut expected_tool_names =
		EXPECTED_TOOLS.iter().map(|name| name.to_string()).collect::<Vec<_>>();
	expected_tool_names.sort();
	assert_eq!(tool_names, expected_tool_names, "Tool names drifted from the expected API surface");
	let mut unary_rpc_tools: Vec<_> = include_str!("../../ldk-server-grpc/src/proto/api.proto")
		.lines()
		.filter_map(|line| {
			let mut words = line.split_whitespace();
			if words.next() != Some("rpc") || line.contains("returns (stream ") {
				return None;
			}
			let method = words.next().unwrap().split('(').next().unwrap();
			let mut name = String::new();
			for (index, ch) in method.chars().enumerate() {
				if index > 0 && ch.is_ascii_uppercase() {
					name.push('_');
				}
				name.push(ch.to_ascii_lowercase());
			}
			Some(name)
		})
		.collect();
	unary_rpc_tools.sort();
	assert_eq!(tool_names, unary_rpc_tools, "Every unary RPC must have an MCP tool");

	let onchain = tools.iter().find(|tool| tool["name"] == "onchain_bump_fee").unwrap();
	assert_eq!(onchain["inputSchema"]["required"], json!(["payment_id"]));
	assert_eq!(onchain["inputSchema"]["properties"]["fee_rate_sat_per_vb"]["minimum"], 1);
	let splice = tools.iter().find(|tool| tool["name"] == "bump_channel_funding_fee").unwrap();
	assert_eq!(
		splice["inputSchema"]["required"],
		json!(["user_channel_id", "counterparty_node_id"])
	);
	assert_eq!(splice["inputSchema"]["properties"]["min_fee_rate_sat_per_vb"]["minimum"], 1);
	assert_eq!(splice["inputSchema"]["properties"].as_object().unwrap().len(), 3);

	for tool in tools {
		assert!(tool["name"].is_string(), "Tool missing name");
		assert!(tool["description"].is_string(), "Tool missing description");
		assert!(tool["inputSchema"].is_object(), "Tool missing inputSchema");
	}
}

#[test]
fn test_removed_ping_returns_method_not_found() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "ping"
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["error"]["code"], -32601);
	assert!(resp["error"]["message"].as_str().unwrap().contains("ping"));
}

#[test]
fn test_initialize_reports_supported_modern_version() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "initialize",
		"params": {
			"protocolVersion": "2025-11-25",
			"capabilities": {},
			"clientInfo": {"name": "legacy-test", "version": "0.1.0"}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32601);
	assert_eq!(resp["error"]["data"]["supported"], json!([PROTOCOL_VERSION]));
}

#[test]
fn test_missing_request_metadata_is_invalid_params() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/list",
		"params": {}
	}));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32602);
	assert!(resp["error"]["message"].as_str().unwrap().contains("_meta"));
}

#[test]
fn test_unsupported_protocol_version_reports_supported_versions() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/list",
		"params": {
			"_meta": {
				"io.modelcontextprotocol/protocolVersion": "1900-01-01"
			}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32022);
	assert_eq!(resp["error"]["data"]["supported"], json!([PROTOCOL_VERSION]));
	assert_eq!(resp["error"]["data"]["requested"], "1900-01-01");
}

#[test]
fn test_unknown_method_without_metadata_returns_method_not_found() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "unknown/method"
	}));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32601);
	assert!(resp["error"]["message"].as_str().unwrap().contains("unknown/method"));
}

#[test]
fn test_missing_client_capabilities_is_invalid_params() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/list",
		"params": {
			"_meta": {
				"io.modelcontextprotocol/protocolVersion": PROTOCOL_VERSION
			}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32602);
	assert!(resp["error"]["message"].as_str().unwrap().contains("clientCapabilities"));
}

#[test]
fn test_malformed_client_info_is_invalid_params() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/list",
		"params": {
			"_meta": {
				"io.modelcontextprotocol/protocolVersion": PROTOCOL_VERSION,
				"io.modelcontextprotocol/clientInfo": {"name": "missing-version"},
				"io.modelcontextprotocol/clientCapabilities": {}
			}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32602);
	assert!(resp["error"]["message"].as_str().unwrap().contains("clientInfo"));
}

#[test]
fn test_invalid_json_rpc_envelope_is_invalid_request() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "1.0",
		"id": 1,
		"method": "tools/list",
		"params": {
			"_meta": {
				"io.modelcontextprotocol/protocolVersion": PROTOCOL_VERSION,
				"io.modelcontextprotocol/clientCapabilities": {}
			}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32600);
}

#[test]
fn test_non_object_params_are_invalid_request() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/list",
		"params": []
	}));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32600);
}

#[test]
fn test_tools_call_unknown_tool() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "nonexistent_tool",
			"arguments": {}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["error"]["code"], -32602);
	assert!(resp["error"]["message"].as_str().unwrap().contains("Unknown tool"));
}

#[test]
fn test_tools_call_null_arguments_treated_as_empty() {
	assert_unreachable_tool("get_node_info", Value::Null);
}

#[test]
fn test_tools_call_non_object_arguments_is_invalid_params() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "get_node_info",
			"arguments": [1]
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["error"]["code"], -32602);
}

#[test]
fn test_tools_call_invalid_arguments_is_tool_error() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "bolt11_receive",
			"arguments": {"amount_msat": "not a number"}
		}
	}));

	// Argument validation failures are tool execution errors so the model can correct itself.
	let resp = proc.recv();
	assert_eq!(resp["id"], 1);
	assert!(resp.get("error").is_none(), "Expected a tool result, got {resp}");
	assert_eq!(resp["result"]["isError"], true);
	let text = resp["result"]["content"][0]["text"].as_str().unwrap();
	assert!(text.starts_with("Invalid params:"), "Unexpected error text: {text}");
}

#[test]
fn unknown_arguments_fail_before_the_rpc() {
	let mut proc = McpProcess::spawn();
	for (name, arguments, field) in [
		(
			"bolt11_claim_for_id",
			json!({"payment_id": "00".repeat(32), "preimage": "11".repeat(32), "claimable_amount_msat": 1000}),
			"claimable_amount_msat",
		),
		(
			"bolt11_receive_via_jit_channel",
			json!({"amount_msat": 1000, "max_total_lsp_fee_limit_msat": 1}),
			"max_total_lsp_fee_limit_msat",
		),
		(
			"bolt11_send",
			json!({"invoice": "invoice", "route_parameters": {"fee_limit": 1}}),
			"fee_limit",
		),
		("get_node_info", json!({"unused": true}), "unused"),
	] {
		proc.send(&json!({
			"jsonrpc": "2.0", "id": 1, "method": "tools/call",
			"params": {"name": name, "arguments": arguments}
		}));
		let resp = proc.recv();
		assert_eq!(resp["result"]["isError"], true);
		let text = resp["result"]["content"][0]["text"].as_str().unwrap();
		assert!(text.starts_with("Invalid params:") && text.contains(field), "{text}");
	}
}

#[test]
fn test_tools_call_unreachable_server() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "get_node_info",
			"arguments": {}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["resultType"], "complete");
	assert_eq!(resp["result"]["isError"], true);
	assert_eq!(
		resp["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
		"ldk-server-mcp"
	);
	let text = resp["result"]["content"][0]["text"].as_str().unwrap();
	assert!(!text.is_empty(), "Expected non-empty error message");
}

#[test]
fn test_bolt11_receive_via_jit_channel_unreachable() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "bolt11_receive_via_jit_channel",
			"arguments": {
				"amount_msat": 1000,
				"description": {"kind": {"direct": "test jit"}}
			}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["isError"], true);
	let text = resp["result"]["content"][0]["text"].as_str().unwrap();
	assert!(!text.is_empty(), "Expected non-empty error message");
}

#[test]
fn test_bolt11_receive_variable_amount_via_jit_channel_unreachable() {
	assert_unreachable_tool(
		"bolt11_receive_variable_amount_via_jit_channel",
		json!({ "description": {"kind": {"direct": "test jit"}} }),
	);
}

#[test]
fn test_bolt11_receive_for_hash_unreachable() {
	assert_unreachable_tool(
		"bolt11_receive_for_hash",
		json!({
			"payment_hash": "00".repeat(32),
			"description": {"kind": {"direct": "test hodl"}}
		}),
	);
}

#[test]
fn test_bolt11_receive_variable_amount_via_jit_channel_for_hash_unreachable() {
	assert_unreachable_tool(
		"bolt11_receive_variable_amount_via_jit_channel_for_hash",
		json!({
			"payment_hash": "00".repeat(32),
			"description": {"kind": {"direct": "test hodl"}}
		}),
	);
}

#[test]
fn test_bolt11_receive_via_jit_channel_for_hash_unreachable() {
	assert_unreachable_tool(
		"bolt11_receive_via_jit_channel_for_hash",
		json!({
			"payment_hash": "00".repeat(32),
			"amount_msat": 1000,
			"description": {"kind": {"direct": "test hodl"}}
		}),
	);
}

#[test]
fn test_bolt11_claim_for_id_unreachable() {
	assert_unreachable_tool(
		"bolt11_claim_for_id",
		json!({
			"payment_id": "11".repeat(32),
			"preimage": "22".repeat(32)
		}),
	);
}

#[test]
fn test_bolt11_fail_for_id_unreachable() {
	assert_unreachable_tool("bolt11_fail_for_id", json!({ "payment_id": "33".repeat(32) }));
}

#[test]
fn test_unified_send_unreachable() {
	assert_unreachable_tool("unified_send", json!({ "uri": "bitcoin:tb1qexample?amount=0.001" }));
}

#[test]
fn test_list_peers_unreachable() {
	assert_unreachable_tool("list_peers", json!({}));
}

#[test]
fn test_decode_invoice_unreachable() {
	assert_unreachable_tool("decode_invoice", json!({ "invoice": "lnbc1example" }));
}

#[test]
fn test_bolt11_send_underpaying_unreachable() {
	assert_unreachable_tool(
		"bolt11_send_underpaying",
		json!({ "invoice": "lnbc1example", "amount_msat": 1000 }),
	);
}

#[test]
fn test_bolt12_send_refund_unreachable() {
	assert_unreachable_tool("bolt12_send_refund", json!({ "amount_msat": 1000 }));
}

#[test]
fn test_bolt12_receive_refund_unreachable() {
	assert_unreachable_tool("bolt12_receive_refund", json!({ "refund": "lnr1example" }));
}

#[test]
fn test_decode_offer_unreachable() {
	assert_unreachable_tool("decode_offer", json!({ "offer": "lno1example" }));
}

#[test]
fn test_notification_no_response() {
	let mut proc = McpProcess::spawn();

	// Send a notification (no id) - should produce no response.
	proc.send(&json!({
		"jsonrpc": "2.0",
		"method": "notifications/cancelled",
		"params": {"requestId": 999}
	}));

	// Malformed notifications and explicit null ids must not be answered either.
	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"method": "notifications/cancelled",
		"params": null
	}));
	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"method": "notifications/cancelled",
		"params": [999]
	}));
	proc.send_raw(&json!({
		"jsonrpc": "2.0",
		"id": null,
		"method": "notifications/cancelled",
		"params": {"requestId": 999}
	}));

	// Send a real request after the notifications
	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 42,
		"method": "tools/list",
		"params": {}
	}));

	// The first response we get should be for id 42, not for any of the notifications
	let resp = proc.recv();
	assert_eq!(resp["id"], 42);
}

#[test]
fn test_json_rpc_batch_is_invalid_request() {
	let mut proc = McpProcess::spawn();

	proc.send_raw(&json!([{
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/list",
		"params": {}
	}]));

	let resp = proc.recv();
	assert_eq!(resp["error"]["code"], -32600);
}

#[test]
fn test_graph_list_channels_unreachable() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "graph_list_channels",
			"arguments": {}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["isError"], true);
	let text = resp["result"]["content"][0]["text"].as_str().unwrap();
	assert!(!text.is_empty(), "Expected non-empty error message");
}

#[test]
fn test_graph_get_channel_unreachable() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "graph_get_channel",
			"arguments": {"short_channel_id": 12345}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["isError"], true);
	let text = resp["result"]["content"][0]["text"].as_str().unwrap();
	assert!(!text.is_empty(), "Expected non-empty error message");
}

#[test]
fn test_graph_list_nodes_unreachable() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "graph_list_nodes",
			"arguments": {}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["isError"], true);
	let text = resp["result"]["content"][0]["text"].as_str().unwrap();
	assert!(!text.is_empty(), "Expected non-empty error message");
}

#[test]
fn test_graph_get_node_unreachable() {
	let mut proc = McpProcess::spawn();

	proc.send(&json!({
		"jsonrpc": "2.0",
		"id": 1,
		"method": "tools/call",
		"params": {
			"name": "graph_get_node",
			"arguments": {"node_id": "02deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef"}
		}
	}));

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert_eq!(resp["id"], 1);
	assert_eq!(resp["result"]["isError"], true);
	let text = resp["result"]["content"][0]["text"].as_str().unwrap();
	assert!(!text.is_empty(), "Expected non-empty error message");
}

#[test]
fn test_malformed_json() {
	let mut proc = McpProcess::spawn();

	// Send garbage
	writeln!(proc.stdin, "this is not json").unwrap();
	proc.stdin.flush().unwrap();

	let resp = proc.recv();
	assert_eq!(resp["jsonrpc"], "2.0");
	assert!(resp["error"].is_object());
	assert_eq!(resp["error"]["code"], -32700);
	assert_eq!(resp["error"]["message"], "Parse error");
}
