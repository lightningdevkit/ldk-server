// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in compliance with one or both of these
// licenses.

use std::str::FromStr;

use ldk_node::lightning_liquidity::lsps1::msgs::{
	LSPS1Bolt11PaymentInfo, LSPS1Bolt12PaymentInfo, LSPS1ChannelInfo, LSPS1OnchainPaymentInfo,
	LSPS1OrderParams, LSPS1PaymentState,
};
use ldk_node::liquidity::LSPS1OrderStatus;
use ldk_server_grpc::api::{
	Lsps1Bolt11PaymentInfo as ProtoBolt11PaymentInfo,
	Lsps1Bolt12PaymentInfo as ProtoBolt12PaymentInfo, Lsps1ChannelInfo as ProtoChannelInfo,
	Lsps1CheckOrderStatusRequest, Lsps1CheckOrderStatusResponse,
	Lsps1OnchainPaymentInfo as ProtoOnchainPaymentInfo, Lsps1OrderParams as ProtoOrderParams,
	Lsps1OrderStatus as ProtoOrderStatus, Lsps1PaymentOptions as ProtoPaymentOptions,
	Lsps1PaymentState as ProtoPaymentState, Lsps1RequestChannelRequest,
	Lsps1RequestChannelResponse,
};

use crate::api::error::LdkServerError;
use crate::service::Context;

pub(crate) async fn handle_lsps1_request_channel_request(
	context: std::sync::Arc<Context>, request: Lsps1RequestChannelRequest,
) -> Result<Lsps1RequestChannelResponse, LdkServerError> {
	let lsp_node_id = request
		.lsp_node_id
		.as_deref()
		.map(ldk_node::bitcoin::secp256k1::PublicKey::from_str)
		.transpose()
		.map_err(|_| ldk_node::NodeError::InvalidPublicKey)?;
	let order_status = context.node.liquidity().lsps1().request_channel(
		request.lsp_balance_sat,
		request.client_balance_sat,
		request.channel_expiry_blocks,
		request.announce_channel,
		lsp_node_id,
	)?;
	Ok(Lsps1RequestChannelResponse { order_status: Some(order_status_to_proto(order_status)) })
}

pub(crate) async fn handle_lsps1_check_order_status_request(
	context: std::sync::Arc<Context>, request: Lsps1CheckOrderStatusRequest,
) -> Result<Lsps1CheckOrderStatusResponse, LdkServerError> {
	let lsp_node_id = ldk_node::bitcoin::secp256k1::PublicKey::from_str(&request.lsp_node_id)
		.map_err(|_| ldk_node::NodeError::InvalidPublicKey)?;
	let order_status = context.node.liquidity().lsps1().check_order_status(
		ldk_node::lightning_liquidity::lsps1::msgs::LSPS1OrderId(request.order_id),
		lsp_node_id,
	)?;
	Ok(Lsps1CheckOrderStatusResponse { order_status: Some(order_status_to_proto(order_status)) })
}

fn order_status_to_proto(status: LSPS1OrderStatus) -> ProtoOrderStatus {
	ProtoOrderStatus {
		order_id: status.order_id.0,
		order_params: Some(order_params_to_proto(status.order_params)),
		payment_options: Some(payment_options_to_proto(status.payment_options)),
		channel_state: status.channel_state.map(channel_info_to_proto),
	}
}

fn order_params_to_proto(params: LSPS1OrderParams) -> ProtoOrderParams {
	ProtoOrderParams {
		lsp_balance_sat: params.lsp_balance_sat,
		client_balance_sat: params.client_balance_sat,
		required_channel_confirmations: u32::from(params.required_channel_confirmations),
		funding_confirms_within_blocks: u32::from(params.funding_confirms_within_blocks),
		channel_expiry_blocks: params.channel_expiry_blocks,
		token: params.token,
		announce_channel: params.announce_channel,
	}
}

fn payment_options_to_proto(
	options: ldk_node::lightning_liquidity::lsps1::msgs::LSPS1PaymentInfo,
) -> ProtoPaymentOptions {
	ProtoPaymentOptions {
		bolt11: options.bolt11.map(bolt11_payment_to_proto),
		bolt12: options.bolt12.map(bolt12_payment_to_proto),
		onchain: options.onchain.map(onchain_payment_to_proto),
	}
}

fn payment_state_to_proto(state: LSPS1PaymentState) -> i32 {
	match state {
		LSPS1PaymentState::ExpectPayment => ProtoPaymentState::ExpectPayment as i32,
		LSPS1PaymentState::Hold => ProtoPaymentState::Hold as i32,
		LSPS1PaymentState::Paid => ProtoPaymentState::Paid as i32,
		LSPS1PaymentState::Refunded => ProtoPaymentState::Refunded as i32,
	}
}

fn bolt11_payment_to_proto(payment: LSPS1Bolt11PaymentInfo) -> ProtoBolt11PaymentInfo {
	ProtoBolt11PaymentInfo {
		state: payment_state_to_proto(payment.state),
		expires_at: payment.expires_at.to_rfc3339(),
		fee_total_sat: payment.fee_total_sat,
		order_total_sat: payment.order_total_sat,
		invoice: payment.invoice.to_string(),
	}
}

fn bolt12_payment_to_proto(payment: LSPS1Bolt12PaymentInfo) -> ProtoBolt12PaymentInfo {
	ProtoBolt12PaymentInfo {
		state: payment_state_to_proto(payment.state),
		expires_at: payment.expires_at.to_rfc3339(),
		fee_total_sat: payment.fee_total_sat,
		order_total_sat: payment.order_total_sat,
		offer: payment.offer.to_string(),
	}
}

fn onchain_payment_to_proto(payment: LSPS1OnchainPaymentInfo) -> ProtoOnchainPaymentInfo {
	ProtoOnchainPaymentInfo {
		state: payment_state_to_proto(payment.state),
		expires_at: payment.expires_at.to_rfc3339(),
		fee_total_sat: payment.fee_total_sat,
		order_total_sat: payment.order_total_sat,
		address: payment.address.to_string(),
		min_onchain_payment_confirmations: payment.min_onchain_payment_confirmations.map(u32::from),
		min_fee_for_0conf_sat_kwu: payment.min_fee_for_0conf.to_sat_per_kwu() as u32,
		refund_onchain_address: payment.refund_onchain_address.map(|address| address.to_string()),
	}
}

fn channel_info_to_proto(channel: LSPS1ChannelInfo) -> ProtoChannelInfo {
	ProtoChannelInfo {
		funded_at: channel.funded_at.to_rfc3339(),
		funding_outpoint: channel.funding_outpoint.to_string(),
		expires_at: channel.expires_at.to_rfc3339(),
	}
}
