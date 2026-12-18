// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use std::str::FromStr;
use std::sync::Arc;

use ldk_node::bitcoin::secp256k1::PublicKey;
use ldk_node::bitcoin::Address;
use ldk_node::UserChannelId;
use ldk_server_grpc::api::{
	splice_in_request, splice_out_request, BumpChannelFundingFeeRequest,
	BumpChannelFundingFeeResponse, SpliceInRequest, SpliceInResponse, SpliceOutRequest,
	SpliceOutResponse,
};

use crate::api::error::LdkServerError;
use crate::api::error::LdkServerErrorCode::InvalidRequestError;
use crate::api::{parse_fee_rate, require_amount};
use crate::service::Context;

pub(crate) async fn handle_splice_in_request(
	context: Arc<Context>, request: SpliceInRequest,
) -> Result<SpliceInResponse, LdkServerError> {
	let user_channel_id = parse_user_channel_id(&request.user_channel_id)?;
	let counterparty_node_id = parse_counterparty_node_id(&request.counterparty_node_id)?;

	let min_fee_rate = parse_fee_rate(request.min_fee_rate_sat_per_vb)?;

	match require_amount(request.amount)? {
		splice_in_request::Amount::SpliceAmountSats(amount_sats) => context.node.splice_in(
			&user_channel_id,
			counterparty_node_id,
			amount_sats,
			min_fee_rate,
		)?,
		splice_in_request::Amount::AllFunds(_) => {
			context.node.splice_in_with_all(&user_channel_id, counterparty_node_id, min_fee_rate)?
		},
	}

	Ok(SpliceInResponse {})
}

pub(crate) async fn handle_splice_out_request(
	context: Arc<Context>, request: SpliceOutRequest,
) -> Result<SpliceOutResponse, LdkServerError> {
	let user_channel_id = parse_user_channel_id(&request.user_channel_id)?;
	let counterparty_node_id = parse_counterparty_node_id(&request.counterparty_node_id)?;
	let amount = require_amount(request.amount)?;
	let min_fee_rate = parse_fee_rate(request.min_fee_rate_sat_per_vb)?;

	let address = request
		.address
		.map(|address| {
			Address::from_str(&address)
				.and_then(|address| address.require_network(context.node.config().network))
				.map_err(|_| ldk_node::NodeError::InvalidAddress)
		})
		.unwrap_or_else(|| context.node.onchain_payment().new_address())
		.map_err(|_| {
			LdkServerError::new(
				InvalidRequestError,
				"Address is not valid for the configured network.".to_string(),
			)
		})?;

	match amount {
		splice_out_request::Amount::SpliceAmountSats(amount_sats) => context.node.splice_out(
			&user_channel_id,
			counterparty_node_id,
			&address,
			amount_sats,
			min_fee_rate,
		)?,
		splice_out_request::Amount::AllFunds(_) => context.node.splice_out_max(
			&user_channel_id,
			counterparty_node_id,
			&address,
			min_fee_rate,
		)?,
	}

	Ok(SpliceOutResponse { address: address.to_string() })
}

pub(crate) async fn handle_bump_channel_funding_fee_request(
	context: Arc<Context>, request: BumpChannelFundingFeeRequest,
) -> Result<BumpChannelFundingFeeResponse, LdkServerError> {
	let user_channel_id = parse_user_channel_id(&request.user_channel_id)?;
	let counterparty_node_id = parse_counterparty_node_id(&request.counterparty_node_id)?;
	let min_fee_rate = parse_fee_rate(request.min_fee_rate_sat_per_vb)?;
	context.node.bump_channel_funding_fee(&user_channel_id, counterparty_node_id, min_fee_rate)?;
	Ok(BumpChannelFundingFeeResponse {})
}

fn parse_user_channel_id(id: &str) -> Result<UserChannelId, LdkServerError> {
	let parsed = id.parse::<u128>().map_err(|_| {
		LdkServerError::new(InvalidRequestError, "Invalid UserChannelId.".to_string())
	})?;
	Ok(UserChannelId(parsed))
}

fn parse_counterparty_node_id(id: &str) -> Result<PublicKey, LdkServerError> {
	PublicKey::from_str(id).map_err(|e| {
		LdkServerError::new(
			InvalidRequestError,
			format!("Invalid counterparty node ID, error: {}", e),
		)
	})
}
