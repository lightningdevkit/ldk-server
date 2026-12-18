// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use std::future::poll_fn;
use std::pin::Pin;

use hyper::body::Body as _;
use ldk_server_grpc::api::{
	Bolt11ClaimForIdRequest, Bolt11ClaimForIdResponse, Bolt11FailForIdRequest,
	Bolt11FailForIdResponse, Bolt11ReceiveForHashRequest, Bolt11ReceiveForHashResponse,
	Bolt11ReceiveRequest, Bolt11ReceiveResponse,
	Bolt11ReceiveVariableAmountViaJitChannelForHashRequest,
	Bolt11ReceiveVariableAmountViaJitChannelForHashResponse,
	Bolt11ReceiveVariableAmountViaJitChannelRequest,
	Bolt11ReceiveVariableAmountViaJitChannelResponse, Bolt11ReceiveViaJitChannelForHashRequest,
	Bolt11ReceiveViaJitChannelForHashResponse, Bolt11ReceiveViaJitChannelRequest,
	Bolt11ReceiveViaJitChannelResponse, Bolt11SendProbesRequest, Bolt11SendProbesResponse,
	Bolt11SendRequest, Bolt11SendResponse, Bolt11SendUnderpayingRequest,
	Bolt11SendUnderpayingResponse, Bolt12BlindedPathsForAsyncRecipientRequest,
	Bolt12BlindedPathsForAsyncRecipientResponse, Bolt12CreatePayerProofRequest,
	Bolt12CreatePayerProofResponse, Bolt12ReceiveAsyncRequest, Bolt12ReceiveAsyncResponse,
	Bolt12ReceiveRefundRequest, Bolt12ReceiveRefundResponse, Bolt12ReceiveRequest,
	Bolt12ReceiveResponse, Bolt12SendRefundRequest, Bolt12SendRefundResponse, Bolt12SendRequest,
	Bolt12SendResponse, Bolt12SetPathsToStaticInvoiceServerRequest,
	Bolt12SetPathsToStaticInvoiceServerResponse, BumpChannelFundingFeeRequest,
	BumpChannelFundingFeeResponse, CloseChannelRequest, CloseChannelResponse, ConnectPeerRequest,
	ConnectPeerResponse, CreateMacaroonRequest, CreateMacaroonResponse, DecodeInvoiceRequest,
	DecodeInvoiceResponse, DecodeOfferRequest, DecodeOfferResponse, DisconnectPeerRequest,
	DisconnectPeerResponse, ExportPathfindingScoresRequest, ExportPathfindingScoresResponse,
	ForceCloseChannelRequest, ForceCloseChannelResponse, GetBalancesRequest, GetBalancesResponse,
	GetChannelForwardingStatsRequest, GetChannelForwardingStatsResponse,
	GetForwardedPaymentDetailsRequest, GetForwardedPaymentDetailsResponse,
	GetForwardedPaymentTrackingModeRequest, GetForwardedPaymentTrackingModeResponse,
	GetNodeInfoRequest, GetNodeInfoResponse, GetPaymentDetailsRequest, GetPaymentDetailsResponse,
	GetPermissionsRequest, GetPermissionsResponse, GraphGetChannelRequest, GraphGetChannelResponse,
	GraphGetNodeRequest, GraphGetNodeResponse, GraphListChannelsRequest, GraphListChannelsResponse,
	GraphListNodesRequest, GraphListNodesResponse, ListChannelForwardingStatsRequest,
	ListChannelForwardingStatsResponse, ListChannelPairForwardingStatsRequest,
	ListChannelPairForwardingStatsResponse, ListChannelsRequest, ListChannelsResponse,
	ListForwardedPaymentsRequest, ListForwardedPaymentsResponse, ListMacaroonsRequest,
	ListMacaroonsResponse, ListPaymentsRequest, ListPaymentsResponse, ListPeersRequest,
	ListPeersResponse, OnchainBumpFeeRequest, OnchainBumpFeeResponse, OnchainReceiveRequest,
	OnchainReceiveResponse, OnchainSendRequest, OnchainSendResponse, OpenChannelRequest,
	OpenChannelResponse, RevokeMacaroonRequest, RevokeMacaroonResponse, SignMessageRequest,
	SignMessageResponse, SpliceInRequest, SpliceInResponse, SpliceOutRequest, SpliceOutResponse,
	SpontaneousSendProbesRequest, SpontaneousSendProbesResponse, SpontaneousSendRequest,
	SpontaneousSendResponse, SubscribeChannelEventsRequest, SubscribeEventsRequest,
	SubscribeForwardingEventsRequest, SubscribePaymentEventsRequest, UnifiedSendRequest,
	UnifiedSendResponse, UpdateChannelConfigRequest, UpdateChannelConfigResponse,
	VerifySignatureRequest, VerifySignatureResponse,
};
use ldk_server_grpc::endpoints::{
	BOLT11_CLAIM_FOR_ID_PATH, BOLT11_FAIL_FOR_ID_PATH, BOLT11_RECEIVE_FOR_HASH_PATH,
	BOLT11_RECEIVE_PATH, BOLT11_RECEIVE_VARIABLE_AMOUNT_VIA_JIT_CHANNEL_FOR_HASH_PATH,
	BOLT11_RECEIVE_VARIABLE_AMOUNT_VIA_JIT_CHANNEL_PATH,
	BOLT11_RECEIVE_VIA_JIT_CHANNEL_FOR_HASH_PATH, BOLT11_RECEIVE_VIA_JIT_CHANNEL_PATH,
	BOLT11_SEND_PATH, BOLT11_SEND_PROBES_PATH, BOLT11_SEND_UNDERPAYING_PATH,
	BOLT12_BLINDED_PATHS_FOR_ASYNC_RECIPIENT_PATH, BOLT12_CREATE_PAYER_PROOF_PATH,
	BOLT12_RECEIVE_ASYNC_PATH, BOLT12_RECEIVE_PATH, BOLT12_RECEIVE_REFUND_PATH, BOLT12_SEND_PATH,
	BOLT12_SEND_REFUND_PATH, BOLT12_SET_PATHS_TO_STATIC_INVOICE_SERVER_PATH,
	BUMP_CHANNEL_FUNDING_FEE_PATH, CLOSE_CHANNEL_PATH, CONNECT_PEER_PATH, CREATE_MACAROON_PATH,
	DECODE_INVOICE_PATH, DECODE_OFFER_PATH, DISCONNECT_PEER_PATH, EXPORT_PATHFINDING_SCORES_PATH,
	FORCE_CLOSE_CHANNEL_PATH, GET_BALANCES_PATH, GET_CHANNEL_FORWARDING_STATS_PATH,
	GET_FORWARDED_PAYMENT_DETAILS_PATH, GET_FORWARDED_PAYMENT_TRACKING_MODE_PATH, GET_METRICS_PATH,
	GET_NODE_INFO_PATH, GET_PAYMENT_DETAILS_PATH, GET_PERMISSIONS_PATH, GRAPH_GET_CHANNEL_PATH,
	GRAPH_GET_NODE_PATH, GRAPH_LIST_CHANNELS_PATH, GRAPH_LIST_NODES_PATH, GRPC_SERVICE_PREFIX,
	LIST_CHANNELS_PATH, LIST_CHANNEL_FORWARDING_STATS_PATH,
	LIST_CHANNEL_PAIR_FORWARDING_STATS_PATH, LIST_FORWARDED_PAYMENTS_PATH, LIST_MACAROONS_PATH,
	LIST_PAYMENTS_PATH, LIST_PEERS_PATH, ONCHAIN_BUMP_FEE_PATH, ONCHAIN_RECEIVE_PATH,
	ONCHAIN_SEND_PATH, OPEN_CHANNEL_PATH, REVOKE_MACAROON_PATH, SIGN_MESSAGE_PATH, SPLICE_IN_PATH,
	SPLICE_OUT_PATH, SPONTANEOUS_SEND_PATH, SPONTANEOUS_SEND_PROBES_PATH,
	SUBSCRIBE_CHANNEL_EVENTS_PATH, SUBSCRIBE_EVENTS_PATH, SUBSCRIBE_FORWARDING_EVENTS_PATH,
	SUBSCRIBE_PAYMENT_EVENTS_PATH, UNIFIED_SEND_PATH, UPDATE_CHANNEL_CONFIG_PATH,
	VERIFY_SIGNATURE_PATH,
};
use ldk_server_grpc::events::EventEnvelope;
use ldk_server_grpc::grpc::{
	decode_grpc_body, encode_grpc_frame, percent_decode, GRPC_STATUS_FAILED_PRECONDITION,
	GRPC_STATUS_INTERNAL, GRPC_STATUS_INVALID_ARGUMENT, GRPC_STATUS_OK,
	GRPC_STATUS_PERMISSION_DENIED, GRPC_STATUS_UNAUTHENTICATED, GRPC_STATUS_UNAVAILABLE,
};
use prost::Message;
use reqwest::header::HeaderMap;
use reqwest::{Body, Certificate, Client, StatusCode};

use crate::error::LdkServerError;
use crate::error::LdkServerErrorCode::{
	AuthError, AuthorizationError, InternalError, InternalServerError, InvalidRequestError,
	LightningError,
};

const GRPC_FRAME_HEADER_LEN: usize = 5;

// Applies to complete unary gRPC responses. The server applies the same cap to unary request
// bodies before protobuf decoding.
const MAX_GRPC_UNARY_RESPONSE_LEN: usize = 10 * 1024 * 1024;

// Applies to each server-streaming gRPC message. Graph RPCs use the unary client path and are not
// constrained by this limit.
const MAX_GRPC_STREAM_MESSAGE_LEN: usize = 4 * 1024 * 1024;

// Applies to the complete Prometheus metrics response body.
const MAX_METRICS_RESPONSE_LEN: usize = 10 * 1024 * 1024;

/// Client to access a hosted instance of LDK Server via gRPC.
///
/// The client requires the server's TLS certificate to be provided for verification.
/// This certificate can be found at `<server_storage_dir>/tls.crt` after the
/// server generates it on first startup.
#[derive(Clone)]
pub struct LdkServerClient {
	base_url: String,
	client: Client,
	macaroon: String,
}

impl LdkServerClient {
	/// Constructs a [`LdkServerClient`] using `base_url` as the ldk-server endpoint.
	///
	/// `base_url` should not include the scheme, e.g., `localhost:3000`.
	/// Pass a private hex-encoded v2 `macaroon`. The client sends a copy tied to each
	/// request's method, body, and time.
	/// `server_cert_pem` is the server's TLS certificate in PEM format. This can be
	/// found at `<server_storage_dir>/tls.crt` after the server starts.
	pub fn new(base_url: String, macaroon: String, server_cert_pem: &[u8]) -> Result<Self, String> {
		crate::macaroon::parse_reusable_macaroon(&macaroon)?;
		let certs = Certificate::from_pem_bundle(server_cert_pem)
			.map_err(|e| format!("Failed to parse server certificate: {e}"))?;
		if certs.is_empty() {
			return Err(
				"Failed to parse server certificate: no certificates found in PEM".to_string()
			);
		}

		// reqwest is built without bundled roots, so only the server's certificate is trusted.
		let mut builder = Client::builder().https_only(true).http2_prior_knowledge();
		for cert in certs {
			builder = builder.add_root_certificate(cert);
		}
		let client = builder.build().map_err(|e| format!("Failed to build HTTP client: {e}"))?;

		Ok(Self { base_url, client, macaroon })
	}

	/// Retrieve the latest node info like `node_id`, `current_best_block` etc.
	pub async fn get_node_info(
		&self, request: GetNodeInfoRequest,
	) -> Result<GetNodeInfoResponse, LdkServerError> {
		self.grpc_unary(&request, GET_NODE_INFO_PATH).await
	}

	/// Retrieve the node metrics in Prometheus format.
	pub async fn get_metrics(&self) -> Result<String, LdkServerError> {
		self.get_metrics_with_auth(None, None).await
	}

	/// Retrieve the node metrics in Prometheus format using Basic Auth.
	pub async fn get_metrics_with_auth(
		&self, username: Option<&str>, password: Option<&str>,
	) -> Result<String, LdkServerError> {
		let url = format!("https://{}/{GET_METRICS_PATH}", self.base_url);
		let mut builder = self.client.get(&url);
		if let (Some(u), Some(p)) = (username, password) {
			builder = builder.basic_auth(u, Some(p));
		}
		let mut response = builder.send().await.map_err(|e| {
			LdkServerError::new(InternalError, format!("HTTP request failed: {}", e))
		})?;
		if !response.status().is_success() {
			return Err(LdkServerError::new(
				InternalError,
				format!("Metrics request failed with status {}", response.status()),
			));
		}
		let too_large = || {
			LdkServerError::new(
				InternalError,
				format!(
					"Metrics response exceeds maximum size of {} bytes",
					MAX_METRICS_RESPONSE_LEN
				),
			)
		};
		let capacity = match response.content_length() {
			Some(len) if len > MAX_METRICS_RESPONSE_LEN as u64 => return Err(too_large()),
			Some(len) => len as usize,
			None => 0,
		};
		let mut payload = Vec::with_capacity(capacity);
		while let Some(chunk) = response.chunk().await.map_err(|e| {
			LdkServerError::new(InternalError, format!("Failed to read response body: {}", e))
		})? {
			if payload.len() + chunk.len() > MAX_METRICS_RESPONSE_LEN {
				return Err(too_large());
			}
			payload.extend_from_slice(&chunk);
		}
		String::from_utf8(payload).map_err(|e| {
			LdkServerError::new(
				InternalError,
				format!("Failed to decode metrics response as string: {}", e),
			)
		})
	}

	/// Retrieves an overview of all known balances.
	pub async fn get_balances(
		&self, request: GetBalancesRequest,
	) -> Result<GetBalancesResponse, LdkServerError> {
		self.grpc_unary(&request, GET_BALANCES_PATH).await
	}

	/// Retrieve a new on-chain funding address.
	pub async fn onchain_receive(
		&self, request: OnchainReceiveRequest,
	) -> Result<OnchainReceiveResponse, LdkServerError> {
		self.grpc_unary(&request, ONCHAIN_RECEIVE_PATH).await
	}

	/// Send an on-chain payment to the given address.
	pub async fn onchain_send(
		&self, request: OnchainSendRequest,
	) -> Result<OnchainSendResponse, LdkServerError> {
		self.grpc_unary(&request, ONCHAIN_SEND_PATH).await
	}

	/// Replace an unconfirmed outbound on-chain payment using RBF.
	/// The payment ID is 32 bytes encoded as hex. The optional absolute rate is in sat/vB.
	/// Funding payments are not eligible. Returns the replacement transaction ID.
	pub async fn onchain_bump_fee(
		&self, request: OnchainBumpFeeRequest,
	) -> Result<OnchainBumpFeeResponse, LdkServerError> {
		self.grpc_unary(&request, ONCHAIN_BUMP_FEE_PATH).await
	}

	/// Retrieve a new BOLT11 payable invoice.
	pub async fn bolt11_receive(
		&self, request: Bolt11ReceiveRequest,
	) -> Result<Bolt11ReceiveResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_RECEIVE_PATH).await
	}

	/// Retrieve a new BOLT11 payable invoice for a given payment hash.
	pub async fn bolt11_receive_for_hash(
		&self, request: Bolt11ReceiveForHashRequest,
	) -> Result<Bolt11ReceiveForHashResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_RECEIVE_FOR_HASH_PATH).await
	}

	/// Manually claim a payment for a given payment ID.
	pub async fn bolt11_claim_for_id(
		&self, request: Bolt11ClaimForIdRequest,
	) -> Result<Bolt11ClaimForIdResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_CLAIM_FOR_ID_PATH).await
	}

	/// Manually fail a payment for a given payment ID.
	pub async fn bolt11_fail_for_id(
		&self, request: Bolt11FailForIdRequest,
	) -> Result<Bolt11FailForIdResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_FAIL_FOR_ID_PATH).await
	}

	/// Retrieve a new fixed-amount BOLT11 invoice for receiving via an LSPS2 JIT channel.
	pub async fn bolt11_receive_via_jit_channel(
		&self, request: Bolt11ReceiveViaJitChannelRequest,
	) -> Result<Bolt11ReceiveViaJitChannelResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_RECEIVE_VIA_JIT_CHANNEL_PATH).await
	}

	/// Retrieve a new variable-amount BOLT11 invoice for receiving via an LSPS2 JIT channel.
	pub async fn bolt11_receive_variable_amount_via_jit_channel(
		&self, request: Bolt11ReceiveVariableAmountViaJitChannelRequest,
	) -> Result<Bolt11ReceiveVariableAmountViaJitChannelResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_RECEIVE_VARIABLE_AMOUNT_VIA_JIT_CHANNEL_PATH).await
	}

	/// Retrieve a new fixed-amount BOLT11 invoice for receiving via an LSPS2 JIT channel for a given payment hash.
	pub async fn bolt11_receive_via_jit_channel_for_hash(
		&self, request: Bolt11ReceiveViaJitChannelForHashRequest,
	) -> Result<Bolt11ReceiveViaJitChannelForHashResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_RECEIVE_VIA_JIT_CHANNEL_FOR_HASH_PATH).await
	}

	/// Retrieve a new variable-amount BOLT11 invoice for receiving via an LSPS2 JIT channel for a given payment hash.
	pub async fn bolt11_receive_variable_amount_via_jit_channel_for_hash(
		&self, request: Bolt11ReceiveVariableAmountViaJitChannelForHashRequest,
	) -> Result<Bolt11ReceiveVariableAmountViaJitChannelForHashResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_RECEIVE_VARIABLE_AMOUNT_VIA_JIT_CHANNEL_FOR_HASH_PATH)
			.await
	}

	/// Send a payment for a BOLT11 invoice.
	pub async fn bolt11_send(
		&self, request: Bolt11SendRequest,
	) -> Result<Bolt11SendResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_SEND_PATH).await
	}

	/// Send temporary preflight HTLC probes for a BOLT11 invoice to train the scorer.
	pub async fn bolt11_send_probes(
		&self, request: Bolt11SendProbesRequest,
	) -> Result<Bolt11SendProbesResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_SEND_PROBES_PATH).await
	}

	/// Send part of the amount for a fixed-amount BOLT11 invoice.
	///
	/// Other nodes must send partial payments for the same invoice until the combined amount equals
	/// the invoice amount. Without those payments, the receiver holds the incomplete MPP payment
	/// and eventually fails it.
	pub async fn bolt11_send_underpaying(
		&self, request: Bolt11SendUnderpayingRequest,
	) -> Result<Bolt11SendUnderpayingResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT11_SEND_UNDERPAYING_PATH).await
	}

	/// Retrieve a new BOLT12 offer.
	pub async fn bolt12_receive(
		&self, request: Bolt12ReceiveRequest,
	) -> Result<Bolt12ReceiveResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT12_RECEIVE_PATH).await
	}

	/// Retrieve the BOLT12 offer for receiving payments while this node is offline.
	pub async fn bolt12_receive_async(
		&self, request: Bolt12ReceiveAsyncRequest,
	) -> Result<Bolt12ReceiveAsyncResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT12_RECEIVE_ASYNC_PATH).await
	}

	/// Set the blinded paths used to interact with a static invoice server.
	pub async fn bolt12_set_paths_to_static_invoice_server(
		&self, request: Bolt12SetPathsToStaticInvoiceServerRequest,
	) -> Result<Bolt12SetPathsToStaticInvoiceServerResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT12_SET_PATHS_TO_STATIC_INVOICE_SERVER_PATH).await
	}

	/// Create blinded message paths for an asynchronous recipient.
	pub async fn bolt12_blinded_paths_for_async_recipient(
		&self, request: Bolt12BlindedPathsForAsyncRecipientRequest,
	) -> Result<Bolt12BlindedPathsForAsyncRecipientResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT12_BLINDED_PATHS_FOR_ASYNC_RECIPIENT_PATH).await
	}

	/// Send a payment for a BOLT12 offer.
	pub async fn bolt12_send(
		&self, request: Bolt12SendRequest,
	) -> Result<Bolt12SendResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT12_SEND_PATH).await
	}

	/// Create a BOLT12 refund.
	pub async fn bolt12_send_refund(
		&self, request: Bolt12SendRefundRequest,
	) -> Result<Bolt12SendRefundResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT12_SEND_REFUND_PATH).await
	}

	/// Request payment for a BOLT12 refund.
	pub async fn bolt12_receive_refund(
		&self, request: Bolt12ReceiveRefundRequest,
	) -> Result<Bolt12ReceiveRefundResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT12_RECEIVE_REFUND_PATH).await
	}

	/// Create a BOLT 12 payer proof for a payment this node made.
	pub async fn bolt12_create_payer_proof(
		&self, request: Bolt12CreatePayerProofRequest,
	) -> Result<Bolt12CreatePayerProofResponse, LdkServerError> {
		self.grpc_unary(&request, BOLT12_CREATE_PAYER_PROOF_PATH).await
	}

	/// Creates a new outbound channel.
	pub async fn open_channel(
		&self, request: OpenChannelRequest,
	) -> Result<OpenChannelResponse, LdkServerError> {
		self.grpc_unary(&request, OPEN_CHANNEL_PATH).await
	}

	/// Splices funds into the channel specified by given request.
	pub async fn splice_in(
		&self, request: SpliceInRequest,
	) -> Result<SpliceInResponse, LdkServerError> {
		self.grpc_unary(&request, SPLICE_IN_PATH).await
	}

	/// Splices funds out of the channel specified by given request.
	pub async fn splice_out(
		&self, request: SpliceOutRequest,
	) -> Result<SpliceOutResponse, LdkServerError> {
		self.grpc_unary(&request, SPLICE_OUT_PATH).await
	}

	/// Initiate a fee bump for a pending splice, preserving its amount and destination. Set
	/// `min_fee_rate_sat_per_vb` to choose the minimum fee rate of the replacement transaction;
	/// if unset, a fee rate estimate is used.
	/// This does not support general channel-opening fee bumping.
	/// Returns an error if the channel has no pending splice.
	pub async fn bump_channel_funding_fee(
		&self, request: BumpChannelFundingFeeRequest,
	) -> Result<BumpChannelFundingFeeResponse, LdkServerError> {
		self.grpc_unary(&request, BUMP_CHANNEL_FUNDING_FEE_PATH).await
	}

	/// Closes the channel specified by given request.
	pub async fn close_channel(
		&self, request: CloseChannelRequest,
	) -> Result<CloseChannelResponse, LdkServerError> {
		self.grpc_unary(&request, CLOSE_CHANNEL_PATH).await
	}

	/// Force closes the channel specified by given request.
	pub async fn force_close_channel(
		&self, request: ForceCloseChannelRequest,
	) -> Result<ForceCloseChannelResponse, LdkServerError> {
		self.grpc_unary(&request, FORCE_CLOSE_CHANNEL_PATH).await
	}

	/// Retrieves list of known channels.
	pub async fn list_channels(
		&self, request: ListChannelsRequest,
	) -> Result<ListChannelsResponse, LdkServerError> {
		self.grpc_unary(&request, LIST_CHANNELS_PATH).await
	}

	/// Retrieves list of all payments sent or received by us.
	pub async fn list_payments(
		&self, request: ListPaymentsRequest,
	) -> Result<ListPaymentsResponse, LdkServerError> {
		self.grpc_unary(&request, LIST_PAYMENTS_PATH).await
	}

	/// Updates the config for a previously opened channel.
	pub async fn update_channel_config(
		&self, request: UpdateChannelConfigRequest,
	) -> Result<UpdateChannelConfigResponse, LdkServerError> {
		self.grpc_unary(&request, UPDATE_CHANNEL_CONFIG_PATH).await
	}

	/// Retrieves payment details for a given payment id.
	pub async fn get_payment_details(
		&self, request: GetPaymentDetailsRequest,
	) -> Result<GetPaymentDetailsResponse, LdkServerError> {
		self.grpc_unary(&request, GET_PAYMENT_DETAILS_PATH).await
	}

	/// Get a stored forwarded payment by its ID.
	pub async fn get_forwarded_payment_details(
		&self, request: GetForwardedPaymentDetailsRequest,
	) -> Result<GetForwardedPaymentDetailsResponse, LdkServerError> {
		self.grpc_unary(&request, GET_FORWARDED_PAYMENT_DETAILS_PATH).await
	}

	/// Get the configured forwarding history tracking mode.
	pub async fn get_forwarded_payment_tracking_mode(
		&self, request: GetForwardedPaymentTrackingModeRequest,
	) -> Result<GetForwardedPaymentTrackingModeResponse, LdkServerError> {
		self.grpc_unary(&request, GET_FORWARDED_PAYMENT_TRACKING_MODE_PATH).await
	}

	/// Get forwarding statistics for a channel.
	pub async fn get_channel_forwarding_stats(
		&self, request: GetChannelForwardingStatsRequest,
	) -> Result<GetChannelForwardingStatsResponse, LdkServerError> {
		self.grpc_unary(&request, GET_CHANNEL_FORWARDING_STATS_PATH).await
	}

	/// List channel forwarding statistics (paginated).
	pub async fn list_channel_forwarding_stats(
		&self, request: ListChannelForwardingStatsRequest,
	) -> Result<ListChannelForwardingStatsResponse, LdkServerError> {
		self.grpc_unary(&request, LIST_CHANNEL_FORWARDING_STATS_PATH).await
	}

	/// List channel-pair forwarding statistics (paginated).
	pub async fn list_channel_pair_forwarding_stats(
		&self, request: ListChannelPairForwardingStatsRequest,
	) -> Result<ListChannelPairForwardingStatsResponse, LdkServerError> {
		self.grpc_unary(&request, LIST_CHANNEL_PAIR_FORWARDING_STATS_PATH).await
	}

	/// Retrieves a paginated list of forwarded payments.
	pub async fn list_forwarded_payments(
		&self, request: ListForwardedPaymentsRequest,
	) -> Result<ListForwardedPaymentsResponse, LdkServerError> {
		self.grpc_unary(&request, LIST_FORWARDED_PAYMENTS_PATH).await
	}

	/// Connect to a peer on the Lightning Network.
	pub async fn connect_peer(
		&self, request: ConnectPeerRequest,
	) -> Result<ConnectPeerResponse, LdkServerError> {
		self.grpc_unary(&request, CONNECT_PEER_PATH).await
	}

	/// Disconnect from a peer and remove it from the peer store.
	pub async fn disconnect_peer(
		&self, request: DisconnectPeerRequest,
	) -> Result<DisconnectPeerResponse, LdkServerError> {
		self.grpc_unary(&request, DISCONNECT_PEER_PATH).await
	}

	/// Retrieves list of peers.
	pub async fn list_peers(
		&self, request: ListPeersRequest,
	) -> Result<ListPeersResponse, LdkServerError> {
		self.grpc_unary(&request, LIST_PEERS_PATH).await
	}

	/// Send a spontaneous payment (keysend) to a node.
	pub async fn spontaneous_send(
		&self, request: SpontaneousSendRequest,
	) -> Result<SpontaneousSendResponse, LdkServerError> {
		self.grpc_unary(&request, SPONTANEOUS_SEND_PATH).await
	}

	/// Send temporary preflight HTLC probes for a spontaneous payment to train the scorer.
	pub async fn spontaneous_send_probes(
		&self, request: SpontaneousSendProbesRequest,
	) -> Result<SpontaneousSendProbesResponse, LdkServerError> {
		self.grpc_unary(&request, SPONTANEOUS_SEND_PROBES_PATH).await
	}

	/// Send a payment given a BIP 21 URI or BIP 353 Human-Readable Name.
	pub async fn unified_send(
		&self, request: UnifiedSendRequest,
	) -> Result<UnifiedSendResponse, LdkServerError> {
		self.grpc_unary(&request, UNIFIED_SEND_PATH).await
	}

	/// Decode a BOLT11 invoice and return its parsed fields.
	pub async fn decode_invoice(
		&self, request: DecodeInvoiceRequest,
	) -> Result<DecodeInvoiceResponse, LdkServerError> {
		self.grpc_unary(&request, DECODE_INVOICE_PATH).await
	}

	/// Decode a BOLT12 offer and return its parsed fields.
	pub async fn decode_offer(
		&self, request: DecodeOfferRequest,
	) -> Result<DecodeOfferResponse, LdkServerError> {
		self.grpc_unary(&request, DECODE_OFFER_PATH).await
	}

	/// Sign a message with the node's secret key.
	pub async fn sign_message(
		&self, request: SignMessageRequest,
	) -> Result<SignMessageResponse, LdkServerError> {
		self.grpc_unary(&request, SIGN_MESSAGE_PATH).await
	}

	/// Verify a signature against a message and public key.
	pub async fn verify_signature(
		&self, request: VerifySignatureRequest,
	) -> Result<VerifySignatureResponse, LdkServerError> {
		self.grpc_unary(&request, VERIFY_SIGNATURE_PATH).await
	}

	/// Export the pathfinding scores used by the router.
	pub async fn export_pathfinding_scores(
		&self, request: ExportPathfindingScoresRequest,
	) -> Result<ExportPathfindingScoresResponse, LdkServerError> {
		self.grpc_unary(&request, EXPORT_PATHFINDING_SCORES_PATH).await
	}

	/// Returns a list of all known short channel IDs in the network graph.
	pub async fn graph_list_channels(
		&self, request: GraphListChannelsRequest,
	) -> Result<GraphListChannelsResponse, LdkServerError> {
		self.grpc_unary(&request, GRAPH_LIST_CHANNELS_PATH).await
	}

	/// Returns information on a channel with the given short channel ID from the network graph.
	pub async fn graph_get_channel(
		&self, request: GraphGetChannelRequest,
	) -> Result<GraphGetChannelResponse, LdkServerError> {
		self.grpc_unary(&request, GRAPH_GET_CHANNEL_PATH).await
	}

	/// Returns a list of all known node IDs in the network graph.
	pub async fn graph_list_nodes(
		&self, request: GraphListNodesRequest,
	) -> Result<GraphListNodesResponse, LdkServerError> {
		self.grpc_unary(&request, GRAPH_LIST_NODES_PATH).await
	}

	/// Returns information on a node with the given ID from the network graph.
	pub async fn graph_get_node(
		&self, request: GraphGetNodeRequest,
	) -> Result<GraphGetNodeResponse, LdkServerError> {
		self.grpc_unary(&request, GRAPH_GET_NODE_PATH).await
	}

	/// Create a macaroon with the specified permissions.
	pub async fn create_macaroon(
		&self, request: CreateMacaroonRequest,
	) -> Result<CreateMacaroonResponse, LdkServerError> {
		self.grpc_unary(&request, CREATE_MACAROON_PATH).await
	}

	/// List macaroons without returning their secrets.
	pub async fn list_macaroons(
		&self, request: ListMacaroonsRequest,
	) -> Result<ListMacaroonsResponse, LdkServerError> {
		self.grpc_unary(&request, LIST_MACAROONS_PATH).await
	}

	/// Revoke a macaroon by ID.
	pub async fn revoke_macaroon(
		&self, request: RevokeMacaroonRequest,
	) -> Result<RevokeMacaroonResponse, LdkServerError> {
		self.grpc_unary(&request, REVOKE_MACAROON_PATH).await
	}

	/// Show the calling macaroon's ID, name, permissions, and caveats.
	pub async fn get_permissions(
		&self, request: GetPermissionsRequest,
	) -> Result<GetPermissionsResponse, LdkServerError> {
		self.grpc_unary(&request, GET_PERMISSIONS_PATH).await
	}

	/// Subscribe to a stream of server events via server-streaming gRPC.
	///
	/// Returns an [`EventStream`] that yields [`EventEnvelope`] messages as they arrive.
	pub async fn subscribe_events(&self) -> Result<EventStream, LdkServerError> {
		self.grpc_server_streaming(&SubscribeEventsRequest {}, SUBSCRIBE_EVENTS_PATH).await
	}

	/// Subscribe to a stream of channel events via server-streaming gRPC.
	///
	/// Returns an [`EventStream`] that only yields channel state change and splice events.
	pub async fn subscribe_channel_events(&self) -> Result<EventStream, LdkServerError> {
		self.grpc_server_streaming(&SubscribeChannelEventsRequest {}, SUBSCRIBE_CHANNEL_EVENTS_PATH)
			.await
	}

	/// Subscribe to a stream of payment events via server-streaming gRPC.
	///
	/// Returns an [`EventStream`] that only yields payment events.
	pub async fn subscribe_payment_events(&self) -> Result<EventStream, LdkServerError> {
		self.grpc_server_streaming(&SubscribePaymentEventsRequest {}, SUBSCRIBE_PAYMENT_EVENTS_PATH)
			.await
	}

	/// Subscribe to a stream of payment forwarding events via server-streaming gRPC.
	///
	/// Returns an [`EventStream`] that only yields payment forwarded events.
	pub async fn subscribe_forwarding_events(&self) -> Result<EventStream, LdkServerError> {
		self.grpc_server_streaming(
			&SubscribeForwardingEventsRequest {},
			SUBSCRIBE_FORWARDING_EVENTS_PATH,
		)
		.await
	}

	fn request_macaroon(&self, method: &str, body: &[u8]) -> Result<String, LdkServerError> {
		crate::macaroon::bind_macaroon_to_request(&self.macaroon, method, body)
			.map_err(|message| LdkServerError::new(InternalError, message))
	}

	/// Send a unary gRPC request and decode the response.
	async fn grpc_unary<Rq: Message, Rs: Message + Default>(
		&self, request: &Rq, method: &str,
	) -> Result<Rs, LdkServerError> {
		let grpc_body = encode_grpc_frame(&request.encode_to_vec()).to_vec();
		let content_length = grpc_body.len().to_string();

		let url = format!("https://{}{}{}", self.base_url, GRPC_SERVICE_PREFIX, method);
		let auth_header = self.request_macaroon(method, &grpc_body)?;

		let response = self
			.client
			.post(&url)
			.header("content-type", "application/grpc+proto")
			.header("content-length", content_length)
			.header("te", "trailers")
			.header("macaroon", auth_header)
			.body(grpc_body)
			.send()
			.await
			.map_err(|e| {
				LdkServerError::new(InternalError, format!("gRPC request failed: {}", e))
			})?;

		// Check for Trailers-Only error responses (grpc-status in response headers).
		// In gRPC, when there is no response body (error case), the server sends
		// grpc-status as part of the initial HEADERS frame, readable as a regular header.
		if let Some(error) = grpc_error_from_headers(response.headers()) {
			return Err(error);
		}
		validate_grpc_response_headers(response.status(), response.headers())?;

		let payload = read_grpc_unary_response_body(response).await?;

		let proto_bytes = decode_grpc_body(&payload)
			.map_err(|e| LdkServerError::new(InternalError, e.message))?;

		Rs::decode(proto_bytes).map_err(|e| {
			LdkServerError::new(InternalError, format!("Failed to decode gRPC response: {}", e))
		})
	}

	/// Open a server-streaming gRPC call and return a [`GrpcStream`] that
	/// yields decoded messages of type `Rs` as they arrive.
	async fn grpc_server_streaming<Rq: Message, Rs: Message + Default>(
		&self, request: &Rq, method: &str,
	) -> Result<GrpcStream<Rs>, LdkServerError> {
		let grpc_body = encode_grpc_frame(&request.encode_to_vec()).to_vec();
		let content_length = grpc_body.len().to_string();

		let url = format!("https://{}{}{}", self.base_url, GRPC_SERVICE_PREFIX, method);
		let auth_header = self.request_macaroon(method, &grpc_body)?;

		let response = self
			.client
			.post(&url)
			.header("content-type", "application/grpc+proto")
			.header("content-length", content_length)
			.header("te", "trailers")
			.header("macaroon", auth_header)
			.body(grpc_body)
			.send()
			.await
			.map_err(|e| {
				LdkServerError::new(InternalError, format!("gRPC request failed: {}", e))
			})?;

		if let Some(error) = grpc_error_from_headers(response.headers()) {
			return Err(error);
		}
		validate_grpc_response_headers(response.status(), response.headers())?;

		// Convert into an `http::Response` so the body exposes trailer frames.
		let body = hyper::Response::<Body>::from(response).into_body();

		Ok(GrpcStream {
			body,
			buf: Vec::new(),
			trailers_checked: false,
			terminated: false,
			_marker: std::marker::PhantomData,
		})
	}
}

async fn read_grpc_unary_response_body(
	mut response: reqwest::Response,
) -> Result<Vec<u8>, LdkServerError> {
	let capacity = if let Some(content_length) = response.content_length() {
		check_grpc_unary_response_len(content_length)?;
		content_length as usize
	} else {
		0
	};

	let mut payload = Vec::with_capacity(capacity);
	while let Some(chunk) = response.chunk().await.map_err(|e| {
		LdkServerError::new(InternalError, format!("Failed to read response body: {}", e))
	})? {
		let len = payload.len().checked_add(chunk.len()).ok_or_else(|| {
			LdkServerError::new(InternalError, "gRPC unary response body length overflow")
		})?;
		check_grpc_unary_response_len(len as u64)?;
		payload.extend_from_slice(&chunk);
	}
	Ok(payload)
}

fn check_grpc_unary_response_len(len: u64) -> Result<(), LdkServerError> {
	if len > MAX_GRPC_UNARY_RESPONSE_LEN as u64 {
		return Err(LdkServerError::new(
			InternalError,
			format!(
				"gRPC unary response exceeds maximum size of {} bytes",
				MAX_GRPC_UNARY_RESPONSE_LEN
			),
		));
	}
	Ok(())
}

/// Map a gRPC status code to an LdkServerError.
fn grpc_code_to_error(code: u32, message: String) -> LdkServerError {
	match code {
		GRPC_STATUS_INVALID_ARGUMENT => LdkServerError::new(InvalidRequestError, message),
		GRPC_STATUS_FAILED_PRECONDITION => LdkServerError::new(LightningError, message),
		GRPC_STATUS_INTERNAL => LdkServerError::new(InternalServerError, message),
		GRPC_STATUS_UNAVAILABLE => LdkServerError::new(
			InternalError,
			if message.is_empty() {
				"gRPC stream became unavailable".to_string()
			} else {
				format!("gRPC stream became unavailable: {message}")
			},
		),
		GRPC_STATUS_PERMISSION_DENIED => LdkServerError::new(AuthorizationError, message),
		GRPC_STATUS_UNAUTHENTICATED => LdkServerError::new(AuthError, message),
		_ => LdkServerError::new(
			InternalError,
			if message.is_empty() {
				format!("gRPC status {code}")
			} else {
				format!("gRPC status {code}: {message}")
			},
		),
	}
}

fn grpc_error_from_headers(headers: &HeaderMap) -> Option<LdkServerError> {
	let code = headers.get("grpc-status")?.to_str().ok()?.parse::<u32>().ok()?;
	if code == GRPC_STATUS_OK {
		return None;
	}

	let message = headers
		.get("grpc-message")
		.and_then(|v| v.to_str().ok())
		.map(percent_decode)
		.unwrap_or_default();
	Some(grpc_code_to_error(code, message))
}

fn is_valid_grpc_content_type(content_type: &str) -> bool {
	let media_type = content_type.split(';').next().unwrap_or("").trim();
	media_type.eq_ignore_ascii_case("application/grpc")
		|| media_type.eq_ignore_ascii_case("application/grpc+proto")
}

fn validate_grpc_response_headers(
	status: StatusCode, headers: &HeaderMap,
) -> Result<(), LdkServerError> {
	if status != StatusCode::OK {
		return Err(LdkServerError::new(
			InternalError,
			format!("Unexpected HTTP status {} for gRPC response", status),
		));
	}

	let content_type = match headers.get("content-type") {
		Some(value) => value.to_str().map_err(|_| {
			LdkServerError::new(InternalError, "Invalid content-type header for gRPC response")
		})?,
		None => {
			return Err(LdkServerError::new(
				InternalError,
				"Missing content-type header for gRPC response",
			));
		},
	};

	if !is_valid_grpc_content_type(content_type) {
		return Err(LdkServerError::new(
			InternalError,
			format!("Unexpected content-type '{}' for gRPC response", content_type),
		));
	}

	Ok(())
}

/// A server-streaming gRPC response that yields decoded protobuf messages of type `M`.
///
/// Call [`next_message`](GrpcStream::next_message) to receive the next message from the server.
pub struct GrpcStream<M: Message + Default> {
	body: Body,
	buf: Vec<u8>,
	trailers_checked: bool,
	terminated: bool,
	_marker: std::marker::PhantomData<M>,
}

/// Type alias for a streaming response that yields [`EventEnvelope`] messages.
pub type EventStream = GrpcStream<EventEnvelope>;

impl<M: Message + Default> GrpcStream<M> {
	/// Wait for the next message from the server.
	///
	/// Returns `None` if the stream has ended.
	pub async fn next_message(&mut self) -> Option<Result<M, LdkServerError>> {
		if self.terminated {
			return None;
		}

		loop {
			// Try to decode a complete gRPC frame from the buffer
			if self.buf.len() >= GRPC_FRAME_HEADER_LEN {
				if self.buf[0] != 0 {
					return self.terminate_with_error(LdkServerError::new(
						InternalError,
						"gRPC stream compression is not supported",
					));
				}
				let msg_len =
					u32::from_be_bytes([self.buf[1], self.buf[2], self.buf[3], self.buf[4]])
						as usize;
				if msg_len > MAX_GRPC_STREAM_MESSAGE_LEN {
					return self.terminate_with_error(LdkServerError::new(
						InternalError,
						format!(
							"gRPC stream message exceeds maximum size of {} bytes",
							MAX_GRPC_STREAM_MESSAGE_LEN
						),
					));
				}
				let frame_len = match GRPC_FRAME_HEADER_LEN.checked_add(msg_len) {
					Some(frame_len) => frame_len,
					None => {
						return self.terminate_with_error(LdkServerError::new(
							InternalError,
							"gRPC stream frame length overflow",
						));
					},
				};
				if self.buf.len() >= frame_len {
					let proto_bytes = &self.buf[GRPC_FRAME_HEADER_LEN..frame_len];
					let message = match M::decode(proto_bytes) {
						Ok(message) => message,
						Err(e) => {
							return self.terminate_with_error(LdkServerError::new(
								InternalError,
								format!("Failed to decode gRPC stream message: {}", e),
							));
						},
					};
					self.buf.drain(..frame_len);
					return Some(Ok(message));
				}
			}

			// Need more data — read the next frame from the response body
			match poll_fn(|cx| Pin::new(&mut self.body).poll_frame(cx)).await {
				Some(Ok(frame)) => match frame.into_data() {
					Ok(chunk) => self.buf.extend_from_slice(&chunk),
					Err(frame) => {
						if let Ok(trailers) = frame.into_trailers() {
							self.trailers_checked = true;
							return self.finish_stream(Some(&trailers));
						}
					},
				},
				Some(Err(e)) => {
					return self.terminate_with_error(LdkServerError::new(
						InternalError,
						format!("Failed to read gRPC stream: {}", e),
					));
				},
				None => {
					if self.trailers_checked {
						return None;
					}
					self.trailers_checked = true;
					return self.finish_stream(None);
				},
			}
		}
	}

	fn terminate_with_error(&mut self, error: LdkServerError) -> Option<Result<M, LdkServerError>> {
		self.terminated = true;
		self.buf.clear();
		Some(Err(error))
	}

	fn finish_stream(&mut self, trailers: Option<&HeaderMap>) -> Option<Result<M, LdkServerError>> {
		self.terminated = true;
		if let Some(error) = trailers.and_then(grpc_error_from_headers) {
			return Some(Err(error));
		}

		if self.buf.is_empty() {
			None
		} else {
			Some(Err(LdkServerError::new(
				InternalError,
				"gRPC stream ended with an incomplete frame",
			)))
		}
	}
}

#[cfg(test)]
mod tests {
	use std::collections::VecDeque;
	use std::convert::Infallible;
	use std::task::{Context, Poll};

	use hyper::body::Frame;
	use reqwest::header::HeaderValue;

	use super::*;

	struct FramesBody(VecDeque<Frame<&'static [u8]>>);

	impl hyper::body::Body for FramesBody {
		type Data = &'static [u8];
		type Error = Infallible;

		fn poll_frame(
			mut self: Pin<&mut Self>, _cx: &mut Context<'_>,
		) -> Poll<Option<Result<Frame<&'static [u8]>, Infallible>>> {
			Poll::Ready(self.0.pop_front().map(Ok))
		}
	}

	fn event_stream(frames: Vec<Frame<&'static [u8]>>) -> EventStream {
		GrpcStream {
			body: Body::wrap(FramesBody(frames.into())),
			buf: Vec::new(),
			trailers_checked: false,
			terminated: false,
			_marker: std::marker::PhantomData,
		}
	}

	#[test]
	fn test_grpc_error_from_headers_ignores_ok_status() {
		let mut headers = HeaderMap::new();
		headers.insert("grpc-status", HeaderValue::from_static("0"));
		assert!(grpc_error_from_headers(&headers).is_none());
	}

	#[test]
	fn test_grpc_error_from_headers_decodes_message() {
		let mut headers = HeaderMap::new();
		headers.insert("grpc-status", HeaderValue::from_static("3"));
		headers.insert("grpc-message", HeaderValue::from_static("bad%20request"));

		let err = grpc_error_from_headers(&headers).unwrap();
		assert_eq!(err.error_code, InvalidRequestError);
		assert_eq!(err.message, "bad request");
	}

	#[test]
	fn test_grpc_code_to_error_marks_unavailable_streams() {
		let err = grpc_code_to_error(GRPC_STATUS_UNAVAILABLE, "server shutting down".to_string());
		assert_eq!(err.error_code, InternalError);
		assert_eq!(err.message, "gRPC stream became unavailable: server shutting down");
	}

	#[test]
	fn test_grpc_unary_response_len_allows_limit() {
		assert!(check_grpc_unary_response_len(MAX_GRPC_UNARY_RESPONSE_LEN as u64).is_ok());
	}

	#[test]
	fn test_grpc_unary_response_len_rejects_oversized() {
		let err =
			check_grpc_unary_response_len(MAX_GRPC_UNARY_RESPONSE_LEN as u64 + 1).unwrap_err();
		assert_eq!(err.error_code, InternalError);
		assert_eq!(
			err.message,
			format!(
				"gRPC unary response exceeds maximum size of {} bytes",
				MAX_GRPC_UNARY_RESPONSE_LEN
			)
		);
	}

	#[tokio::test]
	async fn test_event_stream_surfaces_terminal_grpc_status() {
		let mut trailers = HeaderMap::new();
		trailers.insert("grpc-status", HeaderValue::from_static("14"));
		trailers.insert("grpc-message", HeaderValue::from_static("server%20restarting"));
		let mut stream = event_stream(vec![Frame::trailers(trailers)]);

		let result = stream.next_message().await.unwrap().unwrap_err();
		assert_eq!(result.error_code, InternalError);
		assert_eq!(result.message, "gRPC stream became unavailable: server restarting");
		assert!(stream.next_message().await.is_none());
	}

	#[tokio::test]
	async fn test_event_stream_rejects_oversized_frame_header() {
		let mut stream = event_stream(vec![Frame::data(&[0u8, 0xff, 0xff, 0xff, 0xff])]);

		let result = stream.next_message().await.unwrap().unwrap_err();
		assert_eq!(result.error_code, InternalError);
		assert_eq!(
			result.message,
			format!(
				"gRPC stream message exceeds maximum size of {} bytes",
				MAX_GRPC_STREAM_MESSAGE_LEN
			)
		);
		assert!(stream.next_message().await.is_none());
	}

	#[tokio::test]
	async fn test_event_stream_rejects_compressed_frame() {
		let mut stream = event_stream(vec![Frame::data(&[1u8, 0, 0, 0, 0])]);

		let result = stream.next_message().await.unwrap().unwrap_err();
		assert_eq!(result.error_code, InternalError);
		assert_eq!(result.message, "gRPC stream compression is not supported");
		assert!(stream.next_message().await.is_none());
	}

	#[tokio::test]
	async fn test_event_stream_terminates_after_decode_error() {
		let mut stream = event_stream(vec![Frame::data(&[0u8, 0, 0, 0, 1, 0xff])]);

		let result = stream.next_message().await.unwrap().unwrap_err();
		assert_eq!(result.error_code, InternalError);
		assert!(result.message.starts_with("Failed to decode gRPC stream message:"));
		assert!(stream.next_message().await.is_none());
	}

	#[tokio::test]
	async fn test_event_stream_ends_after_ok_trailers() {
		let mut trailers = HeaderMap::new();
		trailers.insert("grpc-status", HeaderValue::from_static("0"));
		let mut stream = event_stream(vec![
			// An uncompressed gRPC frame carrying an empty `EventEnvelope`.
			Frame::data(&[0, 0, 0, 0, 0]),
			Frame::trailers(trailers),
		]);

		assert_eq!(stream.next_message().await.unwrap().unwrap(), EventEnvelope::default());
		assert!(stream.next_message().await.is_none());
	}

	#[tokio::test]
	async fn test_event_stream_rejects_incomplete_frame_before_trailers() {
		let mut trailers = HeaderMap::new();
		trailers.insert("grpc-status", HeaderValue::from_static("0"));
		let mut stream =
			event_stream(vec![Frame::data(&[0u8, 0, 0, 0, 2, 0]), Frame::trailers(trailers)]);

		let result = stream.next_message().await.unwrap().unwrap_err();
		assert_eq!(result.error_code, InternalError);
		assert_eq!(result.message, "gRPC stream ended with an incomplete frame");
		assert!(stream.next_message().await.is_none());
	}

	#[test]
	fn test_grpc_code_to_error_all_known_codes() {
		let cases = [
			(GRPC_STATUS_INVALID_ARGUMENT, InvalidRequestError, "msg"),
			(GRPC_STATUS_UNAUTHENTICATED, AuthError, "msg"),
			(GRPC_STATUS_PERMISSION_DENIED, AuthorizationError, "msg"),
			(GRPC_STATUS_FAILED_PRECONDITION, LightningError, "msg"),
			(GRPC_STATUS_INTERNAL, InternalServerError, "msg"),
		];
		for (code, expected_error_code, msg) in cases {
			let err = grpc_code_to_error(code, msg.to_string());
			assert_eq!(err.error_code, expected_error_code, "wrong mapping for gRPC code {code}");
			assert_eq!(err.message, msg);
		}
	}

	#[test]
	fn test_grpc_code_to_error_unknown_code() {
		let err = grpc_code_to_error(99, "unknown".to_string());
		assert_eq!(err.error_code, InternalError);
	}

	#[test]
	fn test_validate_grpc_response_headers_accepts_grpc_content_types() {
		for ct in [
			"application/grpc",
			"application/grpc+proto",
			"application/grpc+proto; charset=utf-8",
			"Application/GRPC+Proto",
		] {
			let mut headers = HeaderMap::new();
			headers.insert("content-type", HeaderValue::from_str(ct).unwrap());
			assert!(
				validate_grpc_response_headers(StatusCode::OK, &headers).is_ok(),
				"expected {ct} to be accepted"
			);
		}
	}

	#[test]
	fn test_validate_grpc_response_headers_rejects_non_200_status() {
		let mut headers = HeaderMap::new();
		headers.insert("content-type", HeaderValue::from_static("application/grpc+proto"));

		let err = validate_grpc_response_headers(StatusCode::NOT_FOUND, &headers).unwrap_err();
		assert_eq!(err.error_code, InternalError);
		assert!(err.message.contains("404"));
	}

	#[test]
	fn test_validate_grpc_response_headers_rejects_non_grpc_content_type() {
		for ct in
			["text/html", "text/html; charset=utf-8", "application/json", "application/grpc-web"]
		{
			let mut headers = HeaderMap::new();
			headers.insert("content-type", HeaderValue::from_str(ct).unwrap());

			let err = validate_grpc_response_headers(StatusCode::OK, &headers).unwrap_err();
			assert_eq!(err.error_code, InternalError);
			assert!(err.message.contains(ct), "unexpected error for {ct}: {}", err.message);
		}
	}

	#[test]
	fn test_validate_grpc_response_headers_rejects_missing_or_invalid_content_type() {
		let headers = HeaderMap::new();
		let err = validate_grpc_response_headers(StatusCode::OK, &headers).unwrap_err();
		assert_eq!(err.error_code, InternalError);
		assert!(err.message.contains("Missing content-type"));

		let mut headers = HeaderMap::new();
		headers.insert("content-type", HeaderValue::from_bytes(b"\xff").unwrap());
		let err = validate_grpc_response_headers(StatusCode::OK, &headers).unwrap_err();
		assert_eq!(err.error_code, InternalError);
		assert!(err.message.contains("Invalid content-type"));
	}
}
