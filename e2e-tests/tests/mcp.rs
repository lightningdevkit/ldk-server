// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use std::str::FromStr;
use std::time::Duration;

use e2e_tests::{
	assert_replacement, mine_and_sync, payment_for_tx, setup_funded_channel, splice_txid,
	wait_for_event, wait_for_onchain_balance, wait_for_transaction, wait_for_wallet_sync,
	LdkServerHandle, McpHandle, TestBitcoind,
};
use ldk_node::bitcoin::Amount;
use ldk_node::lightning::offers::refund::Refund;
use ldk_server_client::ldk_server_grpc::api::{
	onchain_send_request, splice_in_request, Bolt11ReceiveRequest, OnchainReceiveRequest,
	OnchainSendRequest, SpliceInRequest,
};
use ldk_server_client::ldk_server_grpc::events::event_envelope::Event;
use ldk_server_client::ldk_server_grpc::types::{
	bolt11_invoice_description, payment_kind, Bolt11InvoiceDescription,
};
use serde_json::{json, Value};

fn tool_result_json(response: &Value) -> Value {
	let text = response["result"]["content"][0]["text"].as_str().unwrap();
	serde_json::from_str(text).unwrap()
}

#[tokio::test]
async fn test_mcp_macaroon_lifecycle_and_error_categories() {
	let bitcoind = TestBitcoind::new();
	let server = LdkServerHandle::start(&bitcoind).await;
	let mut admin = McpHandle::start(&server);
	let created = admin.call(1, "tools/call", json!({"name": "create_macaroon", "arguments": {"name": "mcp-reader", "permissions": ["node:read"]}}));
	let created = tool_result_json(&created);
	let id = created["macaroon"]["id"].as_str().unwrap();
	let secret = created["token"].as_str().unwrap();
	assert!(ldk_server_client::macaroon::derive_macaroon(secret, &[]).is_ok());
	let listed = admin.call(2, "tools/call", json!({"name": "list_macaroons", "arguments": {}}));
	let listed = tool_result_json(&listed);
	assert!(listed["macaroons"].as_array().unwrap().iter().any(|key| key["id"] == id));
	assert!(!listed.to_string().contains(secret));
	let mut reader = McpHandle::start_with_macaroon(&server, secret);
	let tools = reader.call(0, "tools/list", json!({}));
	let mut tool_names: Vec<_> = tools["result"]["tools"]
		.as_array()
		.unwrap()
		.iter()
		.map(|tool| tool["name"].as_str().unwrap())
		.collect();
	tool_names.sort();
	assert_eq!(
		tool_names,
		["export_pathfinding_scores", "get_balances", "get_node_info", "get_permissions"]
	);
	let admin_tools = admin.call(4, "tools/list", json!({}));
	assert!(admin_tools["result"]["tools"].as_array().unwrap().len() > tool_names.len());
	let permissions =
		reader.call(1, "tools/call", json!({"name": "get_permissions", "arguments": {}}));
	let permissions = tool_result_json(&permissions);
	assert_eq!(permissions["macaroon"]["id"], id);
	assert_eq!(permissions["macaroon"]["permissions"], json!(["node:read"]));
	let denied = reader.call(2, "tools/call", json!({"name": "list_macaroons", "arguments": {}}));
	assert_eq!(denied["result"]["isError"], true);
	assert!(denied["result"]["content"][0]["text"]
		.as_str()
		.unwrap()
		.starts_with("Permission denied:"));
	let revoked =
		admin.call(3, "tools/call", json!({"name": "revoke_macaroon", "arguments": {"id": id}}));
	assert_eq!(tool_result_json(&revoked), json!({}));
	let rejected =
		reader.call(3, "tools/call", json!({"name": "get_permissions", "arguments": {}}));
	assert_eq!(rejected["result"]["isError"], true);
	assert!(rejected["result"]["content"][0]["text"]
		.as_str()
		.unwrap()
		.starts_with("Authentication error:"));
}

#[tokio::test]
async fn test_mcp_discover_and_list_tools() {
	let bitcoind = TestBitcoind::new();
	let server = LdkServerHandle::start(&bitcoind).await;
	let mut mcp = McpHandle::start(&server);

	let discover = mcp.call(1, "server/discover", json!({}));
	assert_eq!(discover["result"]["resultType"], "complete");
	assert_eq!(discover["result"]["supportedVersions"], json!(["2026-07-28"]));
	assert!(discover["result"]["capabilities"]["tools"].is_object());
	assert_eq!(
		discover["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
		"ldk-server-mcp"
	);
	assert_eq!(discover["result"]["ttlMs"], 3_600_000);
	assert_eq!(discover["result"]["cacheScope"], "public");

	let tools = mcp.call(2, "tools/list", json!({}));
	assert_eq!(tools["result"]["resultType"], "complete");
	assert_eq!(tools["result"]["ttlMs"], 3_600_000);
	assert_eq!(tools["result"]["cacheScope"], "private");
	let tool_names = tools["result"]["tools"].as_array().unwrap();
	assert!(tool_names.iter().any(|tool| tool["name"] == "get_node_info"));
	assert!(tool_names.iter().any(|tool| tool["name"] == "onchain_receive"));
	assert!(tool_names.iter().any(|tool| tool["name"] == "decode_invoice"));
	for name in [
		"get_forwarded_payment_details",
		"get_forwarded_payment_tracking_mode",
		"get_channel_forwarding_stats",
		"list_channel_forwarding_stats",
		"list_channel_pair_forwarding_stats",
	] {
		assert!(tool_names.iter().any(|tool| tool["name"] == name));
	}
}

#[tokio::test]
async fn test_mcp_live_tool_calls() {
	let bitcoind = TestBitcoind::new();
	let server = LdkServerHandle::start(&bitcoind).await;
	let mut mcp = McpHandle::start(&server);

	let node_info = mcp.call(
		1,
		"tools/call",
		json!({
			"name": "get_node_info",
			"arguments": {}
		}),
	);
	assert_eq!(node_info["result"]["resultType"], "complete");
	assert_eq!(
		node_info["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
		"ldk-server-mcp"
	);
	let node_info_json = tool_result_json(&node_info);
	assert_eq!(node_info_json["node_id"], server.node_id());

	let onchain_receive = mcp.call(
		2,
		"tools/call",
		json!({
			"name": "onchain_receive",
			"arguments": {}
		}),
	);
	let onchain_receive_json = tool_result_json(&onchain_receive);
	assert!(onchain_receive_json["address"].as_str().unwrap().starts_with("bcrt1"));

	let invoice = server
		.client()
		.bolt11_receive(Bolt11ReceiveRequest {
			amount_msat: Some(50_000_000),
			description: Some(Bolt11InvoiceDescription {
				kind: Some(bolt11_invoice_description::Kind::Direct("mcp decode".to_string())),
			}),
			expiry_secs: 3600,
		})
		.await
		.unwrap();

	let decode_invoice = mcp.call(
		3,
		"tools/call",
		json!({
			"name": "decode_invoice",
			"arguments": { "invoice": invoice.invoice }
		}),
	);
	let decode_invoice_json = tool_result_json(&decode_invoice);
	assert_eq!(decode_invoice_json["destination"], server.node_id());
	assert_eq!(decode_invoice_json["description"], "mcp decode");
	assert_eq!(decode_invoice_json["amount_msat"], 50_000_000u64);
	let cases = [
		(
			"get_forwarded_payment_details",
			json!({"forwarded_payment_id": "00".repeat(32)}),
			"payment",
			Value::Null,
		),
		(
			"get_forwarded_payment_tracking_mode",
			json!({}),
			"mode",
			json!("FORWARDED_PAYMENT_TRACKING_MODE_STATS"),
		),
		(
			"get_channel_forwarding_stats",
			json!({"channel_id": "00".repeat(32)}),
			"stats",
			Value::Null,
		),
		("list_channel_forwarding_stats", json!({}), "stats", json!([])),
		("list_channel_pair_forwarding_stats", json!({}), "stats", json!([])),
	];
	for (i, (name, arguments, field, expected)) in cases.into_iter().enumerate() {
		let response =
			mcp.call(10 + i as u64, "tools/call", json!({"name": name, "arguments": arguments}));
		assert_ne!(response["result"]["isError"], true, "{response}");
		let result = tool_result_json(&response);
		assert_eq!(result[field], expected);
	}
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn test_mcp_bolt12_refund() {
	let bitcoind = TestBitcoind::new();
	let server_a = LdkServerHandle::start(&bitcoind).await;
	let server_b = LdkServerHandle::start(&bitcoind).await;
	let mut events_a = server_a.client().subscribe_events().await.unwrap();
	let mut events_b = server_b.client().subscribe_events().await.unwrap();

	setup_funded_channel(&bitcoind, &server_b, &server_a, 100_000).await;

	let mut mcp_a = McpHandle::start(&server_a);
	let mut mcp_b = McpHandle::start(&server_b);
	let send_refund = mcp_b.call(
		1,
		"tools/call",
		json!({
			"name": "bolt12_send_refund",
			"arguments": {
				"amount_msat": 5_000_000,
				"quantity": 1,
				"payer_note": "mcp refund"
			}
		}),
	);
	let send_refund = tool_result_json(&send_refund);
	let refund_str = send_refund["refund"].as_str().unwrap();
	let refund = Refund::from_str(refund_str).unwrap();
	assert_eq!(refund.amount_msats(), 5_000_000);
	assert_eq!(refund.quantity(), Some(1));
	assert_eq!(refund.payer_note().unwrap().to_string(), "mcp refund");

	let receive_refund = mcp_a.call(
		1,
		"tools/call",
		json!({
			"name": "bolt12_receive_refund",
			"arguments": { "refund": refund_str }
		}),
	);
	let receive_refund = tool_result_json(&receive_refund);
	let payment_hash = receive_refund["payment_hash"].as_str().unwrap();

	let event_a =
		wait_for_event(&mut events_a, |event| matches!(event, Event::PaymentReceived(_))).await;
	let Some(Event::PaymentReceived(payment_received)) = event_a.event else {
		panic!("expected PaymentReceived");
	};
	let payment = payment_received.payment.unwrap();
	let Some(payment_kind::Kind::Bolt12Refund(refund)) = payment.kind.unwrap().kind else {
		panic!("expected BOLT12 refund kind");
	};
	assert_eq!(refund.hash.as_deref(), Some(payment_hash));
	wait_for_event(&mut events_b, |event| matches!(event, Event::PaymentSuccessful(_))).await;
}

#[tokio::test]
async fn test_mcp_onchain_fee_bump() {
	let bitcoind = TestBitcoind::new();
	let server = LdkServerHandle::start(&bitcoind).await;
	let address = server.client().onchain_receive(OnchainReceiveRequest {}).await.unwrap().address;
	bitcoind.fund_address(&address, 1.0);
	mine_and_sync(&bitcoind, &[&server], 6).await;
	wait_for_onchain_balance(server.client(), Duration::from_secs(30)).await;
	let destination = bitcoind.bitcoind.client.new_address().unwrap().to_string();
	let amount = Amount::from_sat(50_000);
	let original = server
		.client()
		.onchain_send(OnchainSendRequest {
			address: destination.clone(),
			amount: Some(onchain_send_request::Amount::AmountSats(amount.to_sat())),
			fee_rate_sat_per_vb: Some(2),
		})
		.await
		.unwrap()
		.txid;
	wait_for_transaction(&bitcoind, &original).await;
	let payment = payment_for_tx(&server, &original).await;
	let mut mcp = McpHandle::start(&server);
	let mut previous = original;
	for rate in [Some(5), None] {
		let mut arguments = json!({"payment_id": payment.payment_id});
		if let Some(rate) = rate {
			arguments["fee_rate_sat_per_vb"] = json!(rate);
		}
		let response = mcp.call(
			1,
			"tools/call",
			json!({
				"name": "onchain_bump_fee", "arguments": arguments
			}),
		);
		assert_ne!(response["result"]["isError"], true, "{response}");
		let output = tool_result_json(&response);
		let replacement = output["txid"].as_str().unwrap();
		assert_replacement(&bitcoind, &previous, replacement, &destination, amount).await;
		let updated = payment_for_tx(&server, replacement).await;
		assert_eq!(updated.payment_id, payment.payment_id);
		assert_eq!(updated.amount_msat, Some(amount.to_sat() * 1000));
		assert!(updated.fee_paid_msat > payment.fee_paid_msat);
		previous = replacement.to_string();
		if rate.is_some() {
			wait_for_wallet_sync(&server).await;
		}
	}
}

#[tokio::test]
async fn test_mcp_pending_splice_fee_bump() {
	let bitcoind = TestBitcoind::new();
	let server = LdkServerHandle::start(&bitcoind).await;
	let peer = LdkServerHandle::start(&bitcoind).await;
	let channel = setup_funded_channel(&bitcoind, &server, &peer, 100_000).await;
	let mut events = server.client().subscribe_events().await.unwrap();
	server
		.client()
		.splice_in(SpliceInRequest {
			user_channel_id: channel.clone(),
			counterparty_node_id: peer.node_id().into(),
			amount: Some(splice_in_request::Amount::SpliceAmountSats(50_000)),
			min_fee_rate_sat_per_vb: None,
		})
		.await
		.unwrap();
	let original = splice_txid(&mut events).await;
	let original_tx = wait_for_transaction(&bitcoind, &original).await;
	let funding_output = original_tx["vout"]
		.as_array()
		.unwrap()
		.iter()
		.find(|output| output["scriptPubKey"]["type"] == "witness_v0_scripthash")
		.unwrap();
	let mut mcp = McpHandle::start(&server);
	let response = mcp.call(
		1,
		"tools/call",
		json!({
			"name": "bump_channel_funding_fee",
			"arguments": {"user_channel_id": channel, "counterparty_node_id": peer.node_id()}
		}),
	);
	assert_ne!(response["result"]["isError"], true, "{response}");
	assert_eq!(tool_result_json(&response), json!({}));
	let replacement = splice_txid(&mut events).await;
	assert_ne!(original, replacement);
	let replacement_tx = wait_for_transaction(&bitcoind, &replacement).await;
	let replacement_output = replacement_tx["vout"]
		.as_array()
		.unwrap()
		.iter()
		.find(|output| output["scriptPubKey"] == funding_output["scriptPubKey"])
		.unwrap();
	assert_eq!(replacement_output["value"], funding_output["value"]);
	let mempool: Vec<String> = bitcoind.bitcoind.client.call("getrawmempool", &[]).unwrap();
	assert!(!mempool.contains(&original));
}
