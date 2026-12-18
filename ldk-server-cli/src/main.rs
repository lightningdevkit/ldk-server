// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use std::fmt::Write;
use std::path::PathBuf;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use hex_conservative::{DisplayHex, FromHex};
use ldk_server_client::client::LdkServerClient;
use ldk_server_client::config::{
	get_default_config_path, load_config, read_tls_certificate, resolve_base_url,
	resolve_cert_path, resolve_macaroon, resolve_macaroon_path, Config,
	DEFAULT_GRPC_SERVICE_ADDRESS,
};
use ldk_server_client::error::LdkServerError;
use ldk_server_client::error::LdkServerErrorCode::{
	AuthError, AuthorizationError, InternalError, InternalServerError, InvalidRequestError,
	LightningError,
};
use ldk_server_client::ldk_server_grpc::api::{
	onchain_send_request, open_channel_request, splice_in_request, splice_out_request, AllFunds,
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
	DisconnectPeerResponse, ExportPathfindingScoresRequest, ForceCloseChannelRequest,
	ForceCloseChannelResponse, GetBalancesRequest, GetBalancesResponse,
	GetChannelForwardingStatsRequest, GetChannelForwardingStatsResponse,
	GetForwardedPaymentDetailsRequest, GetForwardedPaymentDetailsResponse,
	GetForwardedPaymentTrackingModeRequest, GetForwardedPaymentTrackingModeResponse,
	GetNodeInfoRequest, GetNodeInfoResponse, GetPaymentDetailsRequest, GetPaymentDetailsResponse,
	GetPermissionsRequest, GetPermissionsResponse, GraphGetChannelRequest, GraphGetChannelResponse,
	GraphGetNodeRequest, GraphGetNodeResponse, GraphListChannelsRequest, GraphListChannelsResponse,
	GraphListNodesRequest, GraphListNodesResponse, ListChannelForwardingStatsRequest,
	ListChannelPairForwardingStatsRequest, ListChannelsRequest, ListChannelsResponse,
	ListForwardedPaymentsRequest, ListMacaroonsRequest, ListMacaroonsResponse, ListPaymentsRequest,
	ListPeersRequest, ListPeersResponse, OnchainBumpFeeRequest, OnchainBumpFeeResponse,
	OnchainReceiveRequest, OnchainReceiveResponse, OnchainSendRequest, OnchainSendResponse,
	OpenChannelRequest, OpenChannelResponse, RevokeMacaroonRequest, RevokeMacaroonResponse,
	SignMessageRequest, SignMessageResponse, SpliceInRequest, SpliceInResponse, SpliceOutRequest,
	SpliceOutResponse, SpontaneousSendProbesRequest, SpontaneousSendProbesResponse,
	SpontaneousSendRequest, SpontaneousSendResponse, UnifiedSendRequest, UnifiedSendResponse,
	UpdateChannelConfigRequest, UpdateChannelConfigResponse, VerifySignatureRequest,
	VerifySignatureResponse,
};
use ldk_server_client::ldk_server_grpc::permissions::MacaroonPreset;
use ldk_server_client::ldk_server_grpc::types::{
	bolt11_invoice_description, Bolt11InvoiceDescription, ChannelConfig, CustomTlvRecord,
	PayerProofOptions, RouteParametersConfig,
};
use ldk_server_client::{
	DEFAULT_EXPIRY_SECS, DEFAULT_MAX_CHANNEL_SATURATION_POWER_OF_HALF, DEFAULT_MAX_PATH_COUNT,
	DEFAULT_MAX_TOTAL_CLTV_EXPIRY_DELTA,
};
use serde::Serialize;
use serde_json::{json, Value};
use types::{
	Amount, AmountOrAll, CliListForwardedPaymentsResponse, CliListPaymentsResponse,
	CliPaginatedResponse, Preimage,
};

mod event_wait;
mod open_channel_wait;
mod pay_wait;
mod types;

const FULL_VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " (", env!("GIT_HASH"), ")");

const DEFAULT_DIR: &str = if cfg!(target_os = "macos") {
	"~/Library/Application Support/ldk-server"
} else if cfg!(target_os = "windows") {
	"%APPDATA%\\ldk-server"
} else {
	"~/.ldk-server"
};

#[derive(Parser, Debug)]
#[command(
	name = "ldk-server-cli",
	version = FULL_VERSION,
	about = "CLI for interacting with an LDK Server node",
	override_usage = "ldk-server-cli [OPTIONS] <COMMAND>"
)]
struct Cli {
	#[arg(
		short,
		long,
		help = format!(
			"Base URL of the server. Defaults to config file or {DEFAULT_GRPC_SERVICE_ADDRESS}"
		)
	)]
	base_url: Option<String>,

	#[arg(short, long, help = format!("Hex macaroon. Defaults to the token in {DEFAULT_DIR}/[network]/macaroons/admin.macaroon"))]
	macaroon: Option<String>,

	#[arg(short, long, help = format!("Path to the server's TLS certificate file (PEM format). Defaults to {DEFAULT_DIR}/tls.crt"))]
	tls_cert: Option<String>,

	#[arg(short, long, help = format!("Path to config file. Defaults to {DEFAULT_DIR}/config.toml"))]
	config: Option<String>,

	#[command(subcommand)]
	command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
	#[command(about = "Retrieve the latest node info like node_id, current_best_block, etc")]
	GetNodeInfo,
	#[command(about = "Retrieve an overview of all known balances")]
	GetBalances,
	#[command(about = "Retrieve a new on-chain funding address")]
	OnchainReceive,
	#[command(about = "Send an on-chain payment to the given address")]
	OnchainSend {
		#[arg(help = "The address to send coins to")]
		address: String,
		#[arg(
			help = "The amount to send, e.g. 50sat or 50000msat, or 'all' to use all available on-chain funds. Exact amounts must be a whole sat amount. Will respect any on-chain reserve needed for anchor channels"
		)]
		amount: AmountOrAll,
		#[arg(
			long,
			help = "Fee rate in satoshis per virtual byte. If not set, a reasonable estimate will be used"
		)]
		fee_rate_sat_per_vb: Option<u64>,
	},
	#[command(about = "Replace an unconfirmed outbound on-chain payment using RBF")]
	OnchainBumpFee {
		#[arg(
			help = "Payment ID from list-payments: 32 bytes encoded as hex, not the transaction ID"
		)]
		payment_id: String,
		#[arg(
			long,
			help = "Absolute fee rate in sat/vB, not an increment. Must be positive and high enough for RBF. If omitted, LDK Node selects the rate"
		)]
		fee_rate_sat_per_vb: Option<u64>,
	},
	#[command(about = "Create a BOLT11 invoice to receive a payment")]
	Bolt11Receive {
		#[arg(
			help = "Amount to request, e.g. 50sat or 50000msat. If unset, a variable-amount invoice is returned"
		)]
		amount: Option<Amount>,
		#[arg(short, long, help = "Description to attach along with the invoice")]
		description: Option<String>,
		#[arg(
			long,
			help = "SHA-256 hash of the description (hex). Use instead of description for longer text"
		)]
		description_hash: Option<String>,
		#[arg(short, long, help = "Invoice expiry time in seconds (default: 86400)")]
		expiry_secs: Option<u32>,
	},
	#[command(
		about = "Create a BOLT11 hodl invoice for a given payment hash (manual claim required)"
	)]
	Bolt11ReceiveForHash {
		#[arg(help = "The hex-encoded 32-byte payment hash")]
		payment_hash: String,
		#[arg(
			help = "Amount to request, e.g. 50sat or 50000msat. If unset, a variable-amount invoice is returned"
		)]
		amount: Option<Amount>,
		#[arg(short, long, help = "Description to attach along with the invoice")]
		description: Option<String>,
		#[arg(
			long,
			help = "SHA-256 hash of the description (hex). Use instead of description for longer text"
		)]
		description_hash: Option<String>,
		#[arg(short, long, help = "Invoice expiry time in seconds (default: 86400)")]
		expiry_secs: Option<u32>,
		#[arg(
			long,
			help = "Minimum number of blocks the final HTLC must leave until it expires, giving that much more time to obtain the preimage. Requires an amount"
		)]
		min_final_cltv_expiry_delta: Option<u16>,
	},
	#[command(
		about = "Claim a held payment by providing the preimage. Validate the amount from PaymentClaimable before claiming"
	)]
	Bolt11ClaimForId {
		#[arg(help = "The hex-encoded 32-byte payment ID from PaymentClaimable")]
		payment_id: String,
		#[arg(help = "The hex-encoded 32-byte payment preimage")]
		preimage: String,
	},
	#[command(about = "Fail/reject a held payment")]
	Bolt11FailForId {
		#[arg(help = "The hex-encoded 32-byte payment ID from PaymentClaimable")]
		payment_id: String,
	},
	#[command(about = "Create a fixed-amount BOLT11 invoice to receive via an LSPS2 JIT channel")]
	Bolt11ReceiveViaJitChannel {
		#[arg(help = "Amount to request, e.g. 50sat or 50000msat")]
		amount: Amount,
		#[arg(short, long, help = "Description to attach along with the invoice")]
		description: Option<String>,
		#[arg(
			long,
			help = "SHA-256 hash of the description (hex). Use instead of description for longer text"
		)]
		description_hash: Option<String>,
		#[arg(short, long, help = "Invoice expiry time in seconds (default: 86400)")]
		expiry_secs: Option<u32>,
	},
	#[command(
		about = "Create a variable-amount BOLT11 invoice to receive via an LSPS2 JIT channel"
	)]
	Bolt11ReceiveVariableAmountViaJitChannel {
		#[arg(short, long, help = "Description to attach along with the invoice")]
		description: Option<String>,
		#[arg(
			long,
			help = "SHA-256 hash of the description (hex). Use instead of description for longer text"
		)]
		description_hash: Option<String>,
		#[arg(short, long, help = "Invoice expiry time in seconds (default: 86400)")]
		expiry_secs: Option<u32>,
	},
	#[command(
		about = "Create a fixed-amount BOLT11 invoice to receive via an LSPS2 JIT channel for a given payment hash (manual claim required)"
	)]
	Bolt11ReceiveViaJitChannelForHash {
		#[arg(help = "The hex-encoded 32-byte payment hash")]
		payment_hash: String,
		#[arg(help = "Amount to request, e.g. 50sat or 50000msat")]
		amount: Amount,
		#[arg(short, long, help = "Description to attach along with the invoice")]
		description: Option<String>,
		#[arg(
			long,
			help = "SHA-256 hash of the description (hex). Use instead of description for longer text"
		)]
		description_hash: Option<String>,
		#[arg(short, long, help = "Invoice expiry time in seconds (default: 86400)")]
		expiry_secs: Option<u32>,
	},
	#[command(
		about = "Create a variable-amount BOLT11 invoice to receive via an LSPS2 JIT channel for a given payment hash (manual claim required)"
	)]
	Bolt11ReceiveVariableAmountViaJitChannelForHash {
		#[arg(help = "The hex-encoded 32-byte payment hash")]
		payment_hash: String,
		#[arg(short, long, help = "Description to attach along with the invoice")]
		description: Option<String>,
		#[arg(
			long,
			help = "SHA-256 hash of the description (hex). Use instead of description for longer text"
		)]
		description_hash: Option<String>,
		#[arg(short, long, help = "Invoice expiry time in seconds (default: 86400)")]
		expiry_secs: Option<u32>,
	},
	#[command(about = "Pay a BOLT11 invoice")]
	Bolt11Send {
		#[arg(help = "A BOLT11 invoice for a payment within the Lightning Network")]
		invoice: String,
		#[arg(
			help = "Amount to send, e.g. 50sat or 50000msat. Required when paying a zero-amount invoice"
		)]
		amount: Option<Amount>,
		#[arg(
			long,
			help = "Maximum total routing fee, e.g. 50sat or 50000msat. Defaults to 1% of payment + 50 sats"
		)]
		max_total_routing_fee: Option<Amount>,
		#[arg(long, help = "Maximum total CLTV delta we accept for the route (default: 1008)")]
		max_total_cltv_expiry_delta: Option<u32>,
		#[arg(
			long,
			help = "Maximum number of paths that may be used by MPP payments (default: 10)"
		)]
		max_path_count: Option<u32>,
		#[arg(
			long,
			help = "Maximum share of a channel's total capacity to send over a channel, as a power of 1/2 (default: 2)"
		)]
		max_channel_saturation_power_of_half: Option<u32>,
	},
	#[command(about = "Send temporary preflight HTLC probes for a BOLT11 invoice")]
	Bolt11SendProbes {
		#[arg(help = "A BOLT11 invoice to probe routes for")]
		invoice: String,
		#[arg(help = "Intended amount for a variable-amount invoice, e.g. 50sat")]
		amount: Option<Amount>,
		#[arg(long, help = "Maximum total routing fee, e.g. 50sat or 50000msat")]
		max_total_routing_fee: Option<Amount>,
		#[arg(long, help = "Maximum total CLTV delta for the route")]
		max_total_cltv_expiry_delta: Option<u32>,
		#[arg(long, help = "Maximum number of paths that may be probed")]
		max_path_count: Option<u32>,
		#[arg(long, help = "Maximum channel saturation power of one half")]
		max_channel_saturation_power_of_half: Option<u32>,
	},
	#[command(
		about = "Send part of a fixed-amount BOLT11 invoice. Other nodes must send partial payments for the same invoice until the combined amount equals the invoice amount"
	)]
	Bolt11SendUnderpaying {
		#[arg(help = "A fixed-amount BOLT11 invoice for a payment within the Lightning Network")]
		invoice: String,
		#[arg(
			help = "Amount from this payer, for example 50sat or 50000msat. Must be less than the invoice amount"
		)]
		amount: Amount,
		#[arg(
			long,
			help = "Maximum total routing fee, e.g. 50sat or 50000msat. Defaults to 1% of payment + 50 sats"
		)]
		max_total_routing_fee: Option<Amount>,
		#[arg(long, help = "Maximum total CLTV delta we accept for the route (default: 1008)")]
		max_total_cltv_expiry_delta: Option<u32>,
		#[arg(
			long,
			help = "Maximum number of paths that may be used by MPP payments (default: 10)"
		)]
		max_path_count: Option<u32>,
		#[arg(
			long,
			help = "Maximum share of a channel's total capacity to send over a channel, as a power of 1/2 (default: 2)"
		)]
		max_channel_saturation_power_of_half: Option<u32>,
	},
	#[command(
		about = "Create a reusable BOLT12 offer for receiving payments",
		long_about = "Create a reusable BOLT12 offer for receiving payments.\n\n\
			A BOLT12 offer can be paid any number of times, by any number of payers, until it \
			expires. Without --expiry-secs the offer never expires, so it can be shared publicly \
			(e.g. for donations or a static payment code). Omit the amount to let each payer \
			choose how much to send."
	)]
	Bolt12Receive {
		#[arg(
			help = "Amount to request per item, e.g. 50sat or 50000msat. If unset, a variable-amount offer is returned"
		)]
		amount: Option<Amount>,
		#[arg(short, long, help = "Description to attach along with the offer")]
		description: Option<String>,
		#[arg(
			short,
			long,
			help = "Offer expiry time in seconds. If unset, the offer never expires"
		)]
		expiry_secs: Option<u32>,
		#[arg(
			short,
			long,
			requires = "amount",
			help = "Maximum number of items a payer may buy per payment. Only for fixed-amount offers"
		)]
		quantity: Option<u64>,
	},
	#[command(about = "Retrieve the BOLT12 offer for receiving while this node is offline")]
	Bolt12ReceiveAsync,
	#[command(about = "Set serialized blinded message paths for the static invoice server")]
	Bolt12SetPathsToStaticInvoiceServer {
		#[arg(help = "Hex-encoded LDK serialization of Vec<BlindedMessagePath>")]
		blinded_paths: String,
	},
	#[command(about = "Create blinded message paths for an asynchronous recipient")]
	Bolt12BlindedPathsForAsyncRecipient {
		#[arg(help = "Hex-encoded opaque recipient identifier")]
		recipient_id: String,
	},
	#[command(about = "Send a payment for a BOLT12 offer")]
	Bolt12Send {
		#[arg(help = "A BOLT12 offer for a payment within the Lightning Network")]
		offer: String,
		#[arg(
			help = "Amount to send, e.g. 50sat or 50000msat. Required when paying a zero-amount offer"
		)]
		amount: Option<Amount>,
		#[arg(short, long, help = "Number of items requested")]
		quantity: Option<u64>,
		#[arg(
			short,
			long,
			help = "Note to include for the payee. Will be seen by recipient and reflected back in the invoice"
		)]
		payer_note: Option<String>,
		#[arg(
			long,
			help = "Maximum total routing fee, e.g. 50sat or 50000msat. Defaults to 1% of the payment amount + 50 sats"
		)]
		max_total_routing_fee: Option<Amount>,
		#[arg(long, help = "Maximum total CLTV delta we accept for the route (default: 1008)")]
		max_total_cltv_expiry_delta: Option<u32>,
		#[arg(
			long,
			help = "Maximum number of paths that may be used by MPP payments (default: 10)"
		)]
		max_path_count: Option<u32>,
		#[arg(
			long,
			help = "Maximum share of a channel's total capacity to send over a channel, as a power of 1/2 (default: 2)"
		)]
		max_channel_saturation_power_of_half: Option<u32>,
	},
	#[command(about = "Create a BOLT12 refund")]
	Bolt12SendRefund {
		#[arg(help = "Amount to refund, e.g. 50sat or 50000msat")]
		amount: Amount,
		#[arg(long, default_value_t = DEFAULT_EXPIRY_SECS, help = "Refund expiry time in seconds")]
		expiry_secs: u32,
		#[arg(short, long, help = "Number of items being refunded")]
		quantity: Option<u64>,
		#[arg(
			short,
			long,
			help = "Note to include for the recipient. Will be reflected back in the invoice"
		)]
		payer_note: Option<String>,
		#[arg(
			long,
			help = "Maximum total routing fee, e.g. 50sat or 50000msat. Defaults to 1% of the payment amount + 50 sats"
		)]
		max_total_routing_fee: Option<Amount>,
		#[arg(long, help = "Maximum total CLTV delta we accept for the route (default: 1008)")]
		max_total_cltv_expiry_delta: Option<u32>,
		#[arg(
			long,
			help = "Maximum number of paths that may be used by MPP payments (default: 10)"
		)]
		max_path_count: Option<u32>,
		#[arg(
			long,
			help = "Maximum share of a channel's total capacity to send over a channel, as a power of 1/2 (default: 2)"
		)]
		max_channel_saturation_power_of_half: Option<u32>,
	},
	#[command(about = "Request payment for a BOLT12 refund")]
	Bolt12ReceiveRefund {
		#[arg(help = "A BOLT12 refund from the node that will send the payment")]
		refund: String,
	},
	#[command(about = "Create a BOLT 12 payer proof for a payment this node made")]
	Bolt12CreatePayerProof {
		#[arg(help = "The hex-encoded payment id from PaymentSuccessful")]
		payment_id: String,
		#[arg(help = "The hex-encoded 32-byte payment preimage from PaymentSuccessful")]
		payment_preimage: String,
		#[arg(help = "The hex-encoded BOLT 12 invoice from PaymentSuccessful")]
		invoice: String,
		#[arg(long, help = "Optional note to attach to the payer proof")]
		note: Option<String>,
		#[arg(long, help = "Disclose the offer description in the proof")]
		include_offer_description: bool,
		#[arg(long, help = "Disclose the offer issuer in the proof")]
		include_offer_issuer: bool,
		#[arg(long, help = "Disclose the invoice amount in the proof")]
		include_invoice_amount: bool,
		#[arg(long, help = "Disclose the invoice creation timestamp in the proof")]
		include_invoice_created_at: bool,
		#[arg(long, help = "Additional TLV types to disclose")]
		extra_tlv_types: Vec<u64>,
	},
	#[command(about = "Send a spontaneous payment (keysend) to a node")]
	SpontaneousSend {
		#[arg(help = "The hex-encoded public key of the node to send the payment to")]
		node_id: String,
		#[arg(help = "The amount to send, e.g. 50sat or 50000msat")]
		amount: Amount,
		#[arg(
			long,
			help = "Maximum total routing fee, e.g. 50sat or 50000msat. Defaults to 1% of payment + 50 sats"
		)]
		max_total_routing_fee: Option<Amount>,
		#[arg(long, help = "Maximum total CLTV delta we accept for the route (default: 1008)")]
		max_total_cltv_expiry_delta: Option<u32>,
		#[arg(
			long,
			help = "Maximum number of paths that may be used by MPP payments (default: 10)"
		)]
		max_path_count: Option<u32>,
		#[arg(
			long,
			help = "Maximum share of a channel's total capacity to send over a channel, as a power of 1/2 (default: 2)"
		)]
		max_channel_saturation_power_of_half: Option<u32>,
		#[arg(
			long = "custom-tlv",
			value_parser = parse_custom_tlv,
			help = "Custom TLV record to attach, format: <type_num>:<hex_value>. Repeatable. type_num must be >= 65536."
		)]
		custom_tlvs: Vec<(u64, Vec<u8>)>,
		#[arg(
			long,
			help = "An optional hex-encoded 32-byte payment preimage. If provided, it will be used instead of generating a random one."
		)]
		preimage: Option<Preimage>,
	},
	#[command(about = "Send temporary preflight HTLC probes for a spontaneous payment")]
	SpontaneousSendProbes {
		#[arg(help = "The hex-encoded public key of the destination node")]
		node_id: String,
		#[arg(help = "The amount to probe with, e.g. 50sat or 50000msat")]
		amount: Amount,
	},
	#[command(
		about = "Pay a BIP 21 URI, BIP 353 Human-Readable Name, BOLT11 invoice, or BOLT12 offer"
	)]
	Pay {
		#[arg(help = "A BIP 21 URI, BIP 353 Human-Readable Name, BOLT11 invoice, or BOLT12 offer")]
		uri: String,
		#[arg(help = "Amount to send, e.g. 50sat or 50000msat. Required for variable-amount URIs")]
		amount: Option<Amount>,
		#[arg(
			long,
			help = "Maximum total routing fee, e.g. 50sat or 50000msat. Defaults to 1% of payment + 50 sats"
		)]
		max_total_routing_fee: Option<Amount>,
		#[arg(long, help = "Maximum total CLTV delta we accept for the route (default: 1008)")]
		max_total_cltv_expiry_delta: Option<u32>,
		#[arg(
			long,
			help = "Maximum number of paths that may be used by MPP payments (default: 10)"
		)]
		max_path_count: Option<u32>,
		#[arg(
			long,
			help = "Maximum share of a channel's total capacity to send over a channel, as a power of 1/2 (default: 2)"
		)]
		max_channel_saturation_power_of_half: Option<u32>,
		/// Wait for a Lightning payment to reach a terminal state.
		///
		/// With no `--wait-timeout`, waits until the payment succeeds or fails.
		/// On-chain payments already return a transaction id and are not waited on.
		#[arg(
			long,
			help = "Wait until a Lightning payment succeeds or fails. On-chain payments are not waited on"
		)]
		wait: bool,
		/// Optional timeout in seconds for `--wait`. Omit to wait indefinitely.
		#[arg(
			long,
			value_name = "SECS",
			requires = "wait",
			value_parser = clap::value_parser!(u64).range(1..),
			help = "Seconds to wait when --wait is set. Omit to wait until the payment finishes (minimum: 1)"
		)]
		wait_timeout: Option<u64>,
	},
	#[command(about = "Decode a BOLT11 invoice and display its fields")]
	DecodeInvoice {
		#[arg(help = "The BOLT11 invoice string to decode")]
		invoice: String,
	},
	#[command(about = "Decode a BOLT12 offer and display its fields")]
	DecodeOffer {
		#[arg(help = "The BOLT12 offer string to decode")]
		offer: String,
	},
	#[command(about = "Cooperatively close the channel specified by the given channel ID")]
	CloseChannel {
		#[arg(help = "The local user_channel_id of this channel")]
		user_channel_id: String,
		#[arg(help = "The hex-encoded public key of the node to close a channel with")]
		counterparty_node_id: String,
	},
	#[command(about = "Force close the channel specified by the given channel ID")]
	ForceCloseChannel {
		#[arg(help = "The local user_channel_id of this channel")]
		user_channel_id: String,
		#[arg(help = "The hex-encoded public key of the node to close a channel with")]
		counterparty_node_id: String,
		#[arg(long, help = "The reason for force-closing, defaults to \"\"")]
		force_close_reason: Option<String>,
	},
	#[command(about = "Create a new outbound channel to the given remote node")]
	OpenChannel {
		#[arg(help = "The hex-encoded public key of the node to open a channel with")]
		node_pubkey: String,
		#[arg(
			help = "Address to connect to remote peer (IPv4:port, IPv6:port, OnionV3:port, or hostname:port)"
		)]
		address: String,
		#[arg(
			help = "The amount to commit to the channel, e.g. 100sat or 100000msat, or 'all' to use all available on-chain funds. Exact amounts must be a whole sat amount."
		)]
		channel_amount: AmountOrAll,
		#[arg(long, help = "Amount to push to the remote side, e.g. 50sat or 50000msat")]
		push_to_counterparty: Option<Amount>,
		#[arg(long, help = "Whether the channel should be public")]
		announce_channel: bool,
		#[arg(
			long,
			help = "Allow the counterparty to spend all its channel balance. This cannot be set together with `announce_channel`."
		)]
		disable_counterparty_reserve: bool,
		#[arg(
			long,
			help = "Fee rate in sat/vB for the funding transaction. Must be positive. If omitted, a fee rate estimate is used"
		)]
		fee_rate_sat_per_vb: Option<u64>,
		// Channel config options
		#[arg(
			long,
			help = "Amount (in millionths of a satoshi) charged per satoshi for payments forwarded outbound over the channel. This can be updated by using update-channel-config."
		)]
		forwarding_fee_proportional_millionths: Option<u32>,
		#[arg(
			long,
			help = "Amount (in milli-satoshi) charged for payments forwarded outbound over the channel, in excess of forwarding_fee_proportional_millionths. This can be updated by using update-channel-config."
		)]
		forwarding_fee_base_msat: Option<u32>,
		#[arg(
			long,
			help = "The difference in the CLTV value between incoming HTLCs and an outbound HTLC forwarded over the channel. This can be updated by using update-channel-config."
		)]
		cltv_expiry_delta: Option<u32>,
		/// Wait for the counterparty to accept or reject the channel.
		///
		/// With no `--wait-timeout`, waits until the funding transaction is broadcast or the open
		/// fails. Does not wait for the funding transaction to confirm.
		#[arg(
			long,
			help = "Wait until the funding transaction is broadcast or the open fails. Does not wait for confirmations"
		)]
		wait: bool,
		/// Optional timeout in seconds for `--wait`. Omit to wait indefinitely.
		#[arg(
			long,
			value_name = "SECS",
			requires = "wait",
			value_parser = clap::value_parser!(u64).range(1..),
			help = "Seconds to wait when --wait is set. Omit to wait until the open resolves (minimum: 1)"
		)]
		wait_timeout: Option<u64>,
	},
	#[command(
		about = "Increase the channel balance by the given amount, funds will come from the node's on-chain wallet"
	)]
	SpliceIn {
		#[arg(help = "The local user_channel_id of the channel")]
		user_channel_id: String,
		#[arg(help = "The hex-encoded public key of the channel's counterparty node")]
		counterparty_node_id: String,
		#[arg(
			help = "The amount to splice into the channel, e.g. 50sat or 50000msat, or 'all' to use all available on-chain funds. Exact amounts must be a whole sat amount."
		)]
		splice_amount: AmountOrAll,
		#[arg(
			long,
			help = "Minimum fee rate in sat/vB for our contribution to the splice transaction. Must be positive. If omitted, a fee rate estimate is used"
		)]
		min_fee_rate_sat_per_vb: Option<u64>,
	},
	#[command(
		about = "Decrease the channel balance by the given amount, or by the maximum available amount"
	)]
	SpliceOut {
		#[arg(help = "The local user_channel_id of this channel")]
		user_channel_id: String,
		#[arg(help = "The hex-encoded public key of the channel's counterparty node")]
		counterparty_node_id: String,
		#[arg(
			help = "The amount to splice out of the channel, e.g. 50sat or 50000msat, or 'all' to splice out the maximum available channel balance. Exact amounts must be a whole sat amount."
		)]
		splice_amount: AmountOrAll,
		#[arg(
			short,
			long,
			help = "Bitcoin address to send the spliced-out funds. If not set, uses the node's on-chain wallet"
		)]
		address: Option<String>,
		#[arg(
			long,
			help = "Minimum fee rate in sat/vB for our contribution to the splice transaction. Must be positive. If omitted, a fee rate estimate is used"
		)]
		min_fee_rate_sat_per_vb: Option<u64>,
	},
	#[command(
		about = "Bump a pending splice fee. Does not support general channel-opening fee bumping",
		long_about = "Bump a pending splice fee. Does not support general channel-opening fee bumping. A splice-out keeps its payout: the on-chain wallet may fund the entire output and fee instead of the channel. Bumping a splice-in of all funds can change the amount added to the channel."
	)]
	BumpChannelFundingFee {
		#[arg(help = "The local user channel ID as a decimal u128 string")]
		user_channel_id: String,
		#[arg(help = "The hex-encoded public key of the channel's peer")]
		counterparty_node_id: String,
		#[arg(
			long,
			help = "Minimum fee rate in sat/vB for the replacement transaction. Must be positive. If omitted, a fee rate estimate is used"
		)]
		min_fee_rate_sat_per_vb: Option<u64>,
	},
	#[command(about = "Return a list of known channels")]
	ListChannels,
	#[command(about = "Retrieve list of all payments")]
	ListPayments {
		#[arg(short, long)]
		#[arg(
			help = "Fetch at least this many payments by iterating through multiple pages. Returns combined results with the last page token. If not provided, returns only a single page."
		)]
		number_of_payments: Option<u64>,
		#[arg(long)]
		#[arg(help = "Opaque page token returned by a previous request")]
		page_token: Option<String>,
	},
	#[command(about = "Get details of a specific payment by its payment ID")]
	GetPaymentDetails {
		#[arg(help = "The payment ID in hex-encoded form")]
		payment_id: String,
	},
	#[command(about = "Get a stored forwarded payment by its ID")]
	GetForwardedPaymentDetails {
		#[arg(help = "The 32-byte identifier in hex-encoded form")]
		forwarded_payment_id: String,
	},
	#[command(about = "Get the configured forwarding history tracking mode")]
	GetForwardedPaymentTrackingMode,
	#[command(about = "Get forwarding statistics for a channel")]
	GetChannelForwardingStats {
		#[arg(help = "The 32-byte identifier in hex-encoded form")]
		channel_id: String,
	},
	#[command(about = "List channel forwarding statistics (paginated)")]
	ListChannelForwardingStats {
		#[arg(
			short,
			long,
			help = "Fetch at least this many records across pages; otherwise fetch one page"
		)]
		number_of_records: Option<u64>,
		#[arg(long, help = "Opaque page token returned by a previous request")]
		page_token: Option<String>,
	},
	#[command(about = "List channel-pair forwarding statistics (paginated)")]
	ListChannelPairForwardingStats {
		#[arg(
			short,
			long,
			help = "Fetch at least this many records across pages; otherwise fetch one page"
		)]
		number_of_records: Option<u64>,
		#[arg(long, help = "Opaque page token returned by a previous request")]
		page_token: Option<String>,
	},
	#[command(about = "Retrieves a paginated list of forwarded payments")]
	ListForwardedPayments {
		#[arg(
			short,
			long,
			help = "Fetch at least this many forwarded payments by iterating through multiple pages. Returns combined results with the last page token. If not provided, returns only a single page."
		)]
		number_of_payments: Option<u64>,
		#[arg(long, help = "Opaque page token returned by a previous request")]
		page_token: Option<String>,
	},
	#[command(about = "Update the forwarding fees and CLTV expiry delta for an existing channel")]
	UpdateChannelConfig {
		#[arg(help = "The local user_channel_id of this channel")]
		user_channel_id: String,
		#[arg(
			help = "The hex-encoded public key of the counterparty node to update channel config with"
		)]
		counterparty_node_id: String,
		#[arg(
			long,
			help = "Amount (in millionths of a satoshi) charged per satoshi for payments forwarded outbound over the channel. This can be updated by using update-channel-config."
		)]
		forwarding_fee_proportional_millionths: Option<u32>,
		#[arg(
			long,
			help = "Amount (in milli-satoshi) charged for payments forwarded outbound over the channel, in excess of forwarding_fee_proportional_millionths. This can be updated by using update-channel-config."
		)]
		forwarding_fee_base_msat: Option<u32>,
		#[arg(
			long,
			help = "The difference in the CLTV value between incoming HTLCs and an outbound HTLC forwarded over the channel."
		)]
		cltv_expiry_delta: Option<u32>,
	},
	#[command(about = "Connect to a peer on the Lightning Network without opening a channel")]
	ConnectPeer {
		#[arg(
			help = "The peer to connect to in pubkey@address format, or just the pubkey if address is provided separately"
		)]
		node_pubkey: String,
		#[arg(
			help = "Address to connect to remote peer (IPv4:port, IPv6:port, OnionV3:port, or hostname:port). Optional if address is included in pubkey via @ separator."
		)]
		address: Option<String>,
		#[arg(
			long,
			default_value_t = false,
			help = "Whether to persist the connection for automatic reconnection on restart"
		)]
		persist: bool,
	},
	#[command(about = "Disconnect from a peer and remove it from the peer store")]
	DisconnectPeer {
		#[arg(help = "The hex-encoded public key of the node to disconnect from")]
		node_pubkey: String,
	},
	#[command(about = "Return a list of peers")]
	ListPeers,
	#[command(about = "Sign a message with the node's secret key")]
	SignMessage {
		#[arg(help = "The message to sign")]
		message: String,
	},
	#[command(about = "Verify a signature against a message and public key")]
	VerifySignature {
		#[arg(help = "The message that was signed")]
		message: String,
		#[arg(help = "The zbase32-encoded signature to verify")]
		signature: String,
		#[arg(help = "The hex-encoded public key of the signer")]
		public_key: String,
	},
	#[command(about = "Export the pathfinding scores used by the router")]
	ExportPathfindingScores,
	#[command(about = "List all known short channel IDs in the network graph")]
	GraphListChannels,
	#[command(about = "Get channel information from the network graph by short channel ID")]
	GraphGetChannel {
		#[arg(help = "The short channel ID to look up")]
		short_channel_id: u64,
	},
	#[command(about = "List all known node IDs in the network graph")]
	GraphListNodes,
	#[command(about = "Get node information from the network graph by node ID")]
	GraphGetNode {
		#[arg(help = "The hex-encoded node ID to look up")]
		node_id: String,
	},
	#[command(about = "Create a macaroon with chosen permissions")]
	CreateMacaroon {
		#[arg(help = "A unique name for the macaroon")]
		name: String,
		#[arg(
			short,
			long,
			num_args = 1..,
			conflicts_with = "preset",
			required_unless_present = "preset",
			help = "Permissions to grant, such as node:read or invoices:create"
		)]
		permissions: Vec<String>,
		#[arg(
            long,
            value_parser = PossibleValuesParser::new(MacaroonPreset::ALL.map(MacaroonPreset::name))
                .try_map(|value| value.parse::<MacaroonPreset>()),
            conflicts_with = "permissions",
            help = "Use a permission preset"
        )]
		preset: Option<MacaroonPreset>,
	},
	#[command(about = "Derive a restricted copy without contacting the server")]
	DeriveMacaroon {
		#[arg(help = "Hex-encoded macaroon to restrict")]
		token: String,
		#[arg(
			long = "caveat",
			required = true,
			help = "Repeat for each condition, e.g. 'permissions = node:read' or 'time-before = 1800000000'"
		)]
		caveats: Vec<String>,
	},
	#[command(about = "List macaroons without their secrets")]
	ListMacaroons,
	#[command(about = "Revoke a macaroon")]
	RevokeMacaroon {
		#[arg(help = "The hex-encoded macaroon ID")]
		id: String,
	},
	#[command(about = "Show permissions for the current macaroon")]
	GetPermissions,
	#[command(about = "Generate shell completions for the CLI")]
	Completions {
		#[arg(
			value_enum,
			help = "The shell to generate completions for (bash, zsh, fish, powershell, elvish)"
		)]
		shell: Shell,
	},
}

#[tokio::main]
async fn main() {
	let cli = Cli::parse();
	if let Commands::DeriveMacaroon { token, caveats } = &cli.command {
		match ldk_server_client::macaroon::derive_macaroon(token, caveats) {
			Ok(token) => println!("{token}"),
			Err(error) => {
				eprintln!("{error}");
				std::process::exit(1);
			},
		}
		return;
	}

	// short-circuit if generating completions
	if let Commands::Completions { shell } = cli.command {
		generate(shell, &mut Cli::command(), "ldk-server-cli", &mut std::io::stdout());
		return;
	}

	let config = load_client_config(cli.config.map(PathBuf::from)).unwrap_or_else(|e| {
		eprintln!("{e}");
		std::process::exit(1);
	});

	let macaroon = resolve_macaroon(cli.macaroon, config.as_ref())
		.unwrap_or_else(|e| {
			eprintln!("Failed to resolve macaroon: {e}");
			std::process::exit(1);
		})
		.unwrap_or_else(|| {
			match resolve_macaroon_path(config.as_ref()).unwrap_or_else(|e| {
				eprintln!("Failed to resolve Macaroon: {e}");
				std::process::exit(1);
			}) {
				Some(path) => eprintln!(
					"Macaroon not provided. Use --macaroon or ensure the macaroon file exists at '{}'",
					path.display()
				),
				None => eprintln!(
					"Macaroon not provided. Use --macaroon; no macaroon file path could be resolved from the configuration"
				),
			}
			std::process::exit(1);
		});

	let base_url = resolve_base_url(cli.base_url, config.as_ref());

	let tls_cert_path = resolve_cert_path(cli.tls_cert.map(PathBuf::from), config.as_ref())
		.unwrap_or_else(|| {
			eprintln!("TLS cert path not provided. Use --tls-cert or ensure config file exists at {DEFAULT_DIR}/config.toml");
			std::process::exit(1);
		});

	let server_cert_pem = read_tls_certificate(&tls_cert_path).unwrap_or_else(|e| {
		eprintln!("{e}");
		std::process::exit(1);
	});

	let client = LdkServerClient::new(base_url, macaroon, &server_cert_pem).unwrap_or_else(|e| {
		eprintln!("Failed to create client: {e}");
		std::process::exit(1);
	});

	match cli.command {
		Commands::GetNodeInfo => {
			handle_response_result::<_, GetNodeInfoResponse>(
				client.get_node_info(GetNodeInfoRequest {}).await,
			);
		},
		Commands::GetBalances => {
			handle_response_result::<_, GetBalancesResponse>(
				client.get_balances(GetBalancesRequest {}).await,
			);
		},
		Commands::OnchainReceive => {
			handle_response_result::<_, OnchainReceiveResponse>(
				client.onchain_receive(OnchainReceiveRequest {}).await,
			);
		},
		Commands::OnchainBumpFee { payment_id, fee_rate_sat_per_vb } => {
			handle_response_result::<_, OnchainBumpFeeResponse>(
				client
					.onchain_bump_fee(OnchainBumpFeeRequest { payment_id, fee_rate_sat_per_vb })
					.await,
			);
		},
		Commands::OnchainSend { address, amount, fee_rate_sat_per_vb } => {
			let amount = match amount.to_sat().unwrap_or_else(|e| handle_error_msg(e)) {
				Some(amount_sats) => onchain_send_request::Amount::AmountSats(amount_sats),
				None => onchain_send_request::Amount::AllFunds(AllFunds {}),
			};
			handle_response_result::<_, OnchainSendResponse>(
				client
					.onchain_send(OnchainSendRequest {
						address,
						fee_rate_sat_per_vb,
						amount: Some(amount),
					})
					.await,
			);
		},
		Commands::Bolt11Receive { description, description_hash, expiry_secs, amount } => {
			let amount_msat = amount.map(|a| a.to_msat());
			let invoice_description =
				parse_bolt11_invoice_description(description, description_hash);

			let expiry_secs = expiry_secs.unwrap_or(DEFAULT_EXPIRY_SECS);
			let request =
				Bolt11ReceiveRequest { description: invoice_description, expiry_secs, amount_msat };

			handle_response_result::<_, Bolt11ReceiveResponse>(
				client.bolt11_receive(request).await,
			);
		},
		Commands::Bolt11ReceiveForHash {
			payment_hash,
			amount,
			description,
			description_hash,
			expiry_secs,
			min_final_cltv_expiry_delta,
		} => {
			let amount_msat = amount.map(|a| a.to_msat());
			let invoice_description = match (description, description_hash) {
				(Some(desc), None) => Some(Bolt11InvoiceDescription {
					kind: Some(bolt11_invoice_description::Kind::Direct(desc)),
				}),
				(None, Some(hash)) => Some(Bolt11InvoiceDescription {
					kind: Some(bolt11_invoice_description::Kind::Hash(hash)),
				}),
				(Some(_), Some(_)) => {
					handle_error(LdkServerError::new(
						InvalidRequestError,
						"Only one of description or description_hash can be set.".to_string(),
					));
				},
				(None, None) => None,
			};

			let expiry_secs = expiry_secs.unwrap_or(DEFAULT_EXPIRY_SECS);
			let request = Bolt11ReceiveForHashRequest {
				description: invoice_description,
				expiry_secs,
				amount_msat,
				payment_hash,
				min_final_cltv_expiry_delta: min_final_cltv_expiry_delta.map(u32::from),
			};

			handle_response_result::<_, Bolt11ReceiveForHashResponse>(
				client.bolt11_receive_for_hash(request).await,
			);
		},
		Commands::Bolt11ClaimForId { payment_id, preimage } => {
			handle_response_result::<_, Bolt11ClaimForIdResponse>(
				client.bolt11_claim_for_id(Bolt11ClaimForIdRequest { payment_id, preimage }).await,
			);
		},
		Commands::Bolt11FailForId { payment_id } => {
			handle_response_result::<_, Bolt11FailForIdResponse>(
				client.bolt11_fail_for_id(Bolt11FailForIdRequest { payment_id }).await,
			);
		},
		Commands::Bolt11ReceiveViaJitChannel {
			amount,
			description,
			description_hash,
			expiry_secs,
		} => {
			let request = Bolt11ReceiveViaJitChannelRequest {
				amount_msat: amount.to_msat(),
				description: parse_bolt11_invoice_description(description, description_hash),
				expiry_secs: expiry_secs.unwrap_or(DEFAULT_EXPIRY_SECS),
			};

			handle_response_result::<_, Bolt11ReceiveViaJitChannelResponse>(
				client.bolt11_receive_via_jit_channel(request).await,
			);
		},
		Commands::Bolt11ReceiveVariableAmountViaJitChannel {
			description,
			description_hash,
			expiry_secs,
		} => {
			let request = Bolt11ReceiveVariableAmountViaJitChannelRequest {
				description: parse_bolt11_invoice_description(description, description_hash),
				expiry_secs: expiry_secs.unwrap_or(DEFAULT_EXPIRY_SECS),
			};

			handle_response_result::<_, Bolt11ReceiveVariableAmountViaJitChannelResponse>(
				client.bolt11_receive_variable_amount_via_jit_channel(request).await,
			);
		},
		Commands::Bolt11ReceiveViaJitChannelForHash {
			amount,
			description,
			description_hash,
			expiry_secs,
			payment_hash,
		} => {
			let request = Bolt11ReceiveViaJitChannelForHashRequest {
				amount_msat: amount.to_msat(),
				description: parse_bolt11_invoice_description(description, description_hash),
				expiry_secs: expiry_secs.unwrap_or(DEFAULT_EXPIRY_SECS),
				payment_hash,
			};
			handle_response_result::<_, Bolt11ReceiveViaJitChannelForHashResponse>(
				client.bolt11_receive_via_jit_channel_for_hash(request).await,
			);
		},
		Commands::Bolt11ReceiveVariableAmountViaJitChannelForHash {
			description,
			description_hash,
			expiry_secs,
			payment_hash,
		} => {
			let request = Bolt11ReceiveVariableAmountViaJitChannelForHashRequest {
				description: parse_bolt11_invoice_description(description, description_hash),
				expiry_secs: expiry_secs.unwrap_or(DEFAULT_EXPIRY_SECS),
				payment_hash,
			};
			handle_response_result::<_, Bolt11ReceiveVariableAmountViaJitChannelForHashResponse>(
				client.bolt11_receive_variable_amount_via_jit_channel_for_hash(request).await,
			);
		},
		Commands::Bolt11Send {
			invoice,
			amount,
			max_total_routing_fee,
			max_total_cltv_expiry_delta,
			max_path_count,
			max_channel_saturation_power_of_half,
		} => {
			let amount_msat = amount.map(|a| a.to_msat());
			let max_total_routing_fee_msat = max_total_routing_fee.map(|a| a.to_msat());
			let route_parameters = RouteParametersConfig {
				max_total_routing_fee_msat,
				max_total_cltv_expiry_delta: max_total_cltv_expiry_delta
					.unwrap_or(DEFAULT_MAX_TOTAL_CLTV_EXPIRY_DELTA),
				max_path_count: max_path_count.unwrap_or(DEFAULT_MAX_PATH_COUNT),
				max_channel_saturation_power_of_half: max_channel_saturation_power_of_half
					.unwrap_or(DEFAULT_MAX_CHANNEL_SATURATION_POWER_OF_HALF),
			};
			handle_response_result::<_, Bolt11SendResponse>(
				client
					.bolt11_send(Bolt11SendRequest {
						invoice,
						amount_msat,
						route_parameters: Some(route_parameters),
					})
					.await,
			);
		},
		Commands::Bolt11SendProbes {
			invoice,
			amount,
			max_total_routing_fee,
			max_total_cltv_expiry_delta,
			max_path_count,
			max_channel_saturation_power_of_half,
		} => {
			let route_parameters = RouteParametersConfig {
				max_total_routing_fee_msat: max_total_routing_fee.map(|amount| amount.to_msat()),
				max_total_cltv_expiry_delta: max_total_cltv_expiry_delta
					.unwrap_or(DEFAULT_MAX_TOTAL_CLTV_EXPIRY_DELTA),
				max_path_count: max_path_count.unwrap_or(DEFAULT_MAX_PATH_COUNT),
				max_channel_saturation_power_of_half: max_channel_saturation_power_of_half
					.unwrap_or(DEFAULT_MAX_CHANNEL_SATURATION_POWER_OF_HALF),
			};
			handle_response_result::<_, Bolt11SendProbesResponse>(
				client
					.bolt11_send_probes(Bolt11SendProbesRequest {
						invoice,
						amount_msat: amount.map(|amount| amount.to_msat()),
						route_parameters: Some(route_parameters),
					})
					.await,
			);
		},
		Commands::Bolt11SendUnderpaying {
			invoice,
			amount,
			max_total_routing_fee,
			max_total_cltv_expiry_delta,
			max_path_count,
			max_channel_saturation_power_of_half,
		} => {
			let amount_msat = amount.to_msat();
			let max_total_routing_fee_msat = max_total_routing_fee.map(|a| a.to_msat());
			let route_parameters = RouteParametersConfig {
				max_total_routing_fee_msat,
				max_total_cltv_expiry_delta: max_total_cltv_expiry_delta
					.unwrap_or(DEFAULT_MAX_TOTAL_CLTV_EXPIRY_DELTA),
				max_path_count: max_path_count.unwrap_or(DEFAULT_MAX_PATH_COUNT),
				max_channel_saturation_power_of_half: max_channel_saturation_power_of_half
					.unwrap_or(DEFAULT_MAX_CHANNEL_SATURATION_POWER_OF_HALF),
			};
			handle_response_result::<_, Bolt11SendUnderpayingResponse>(
				client
					.bolt11_send_underpaying(Bolt11SendUnderpayingRequest {
						invoice,
						amount_msat,
						route_parameters: Some(route_parameters),
					})
					.await,
			);
		},
		Commands::Bolt12Receive { amount, description, expiry_secs, quantity } => {
			let amount_msat = amount.map(|a| a.to_msat());
			handle_response_result::<_, Bolt12ReceiveResponse>(
				client
					.bolt12_receive(Bolt12ReceiveRequest {
						description: description.unwrap_or_default(),
						amount_msat,
						expiry_secs,
						quantity,
					})
					.await,
			);
		},
		Commands::Bolt12ReceiveAsync => {
			handle_response_result::<_, Bolt12ReceiveAsyncResponse>(
				client.bolt12_receive_async(Bolt12ReceiveAsyncRequest {}).await,
			);
		},
		Commands::Bolt12SetPathsToStaticInvoiceServer { blinded_paths } => {
			let blinded_paths = Vec::<u8>::from_hex(&blinded_paths)
				.unwrap_or_else(|e| handle_error_msg(format!("invalid blinded_paths hex: {e}")));
			handle_response_result::<_, Bolt12SetPathsToStaticInvoiceServerResponse>(
				client
					.bolt12_set_paths_to_static_invoice_server(
						Bolt12SetPathsToStaticInvoiceServerRequest {
							blinded_paths: blinded_paths.into(),
						},
					)
					.await,
			);
		},
		Commands::Bolt12BlindedPathsForAsyncRecipient { recipient_id } => {
			let recipient_id = Vec::<u8>::from_hex(&recipient_id)
				.unwrap_or_else(|e| handle_error_msg(format!("invalid recipient_id hex: {e}")));
			handle_response_result::<_, Bolt12BlindedPathsForAsyncRecipientResponse>(
				client
					.bolt12_blinded_paths_for_async_recipient(
						Bolt12BlindedPathsForAsyncRecipientRequest {
							recipient_id: recipient_id.into(),
						},
					)
					.await,
			);
		},
		Commands::Bolt12Send {
			offer,
			amount,
			quantity,
			payer_note,
			max_total_routing_fee,
			max_total_cltv_expiry_delta,
			max_path_count,
			max_channel_saturation_power_of_half,
		} => {
			let amount_msat = amount.map(|a| a.to_msat());
			let max_total_routing_fee_msat = max_total_routing_fee.map(|a| a.to_msat());
			let route_parameters = RouteParametersConfig {
				max_total_routing_fee_msat,
				max_total_cltv_expiry_delta: max_total_cltv_expiry_delta
					.unwrap_or(DEFAULT_MAX_TOTAL_CLTV_EXPIRY_DELTA),
				max_path_count: max_path_count.unwrap_or(DEFAULT_MAX_PATH_COUNT),
				max_channel_saturation_power_of_half: max_channel_saturation_power_of_half
					.unwrap_or(DEFAULT_MAX_CHANNEL_SATURATION_POWER_OF_HALF),
			};

			handle_response_result::<_, Bolt12SendResponse>(
				client
					.bolt12_send(Bolt12SendRequest {
						offer,
						amount_msat,
						quantity,
						payer_note,
						route_parameters: Some(route_parameters),
					})
					.await,
			);
		},
		Commands::Bolt12SendRefund {
			amount,
			expiry_secs,
			quantity,
			payer_note,
			max_total_routing_fee,
			max_total_cltv_expiry_delta,
			max_path_count,
			max_channel_saturation_power_of_half,
		} => {
			let max_total_routing_fee_msat = max_total_routing_fee.map(|a| a.to_msat());
			let route_parameters = RouteParametersConfig {
				max_total_routing_fee_msat,
				max_total_cltv_expiry_delta: max_total_cltv_expiry_delta
					.unwrap_or(DEFAULT_MAX_TOTAL_CLTV_EXPIRY_DELTA),
				max_path_count: max_path_count.unwrap_or(DEFAULT_MAX_PATH_COUNT),
				max_channel_saturation_power_of_half: max_channel_saturation_power_of_half
					.unwrap_or(DEFAULT_MAX_CHANNEL_SATURATION_POWER_OF_HALF),
			};

			handle_response_result::<_, Bolt12SendRefundResponse>(
				client
					.bolt12_send_refund(Bolt12SendRefundRequest {
						amount_msat: amount.to_msat(),
						expiry_secs,
						quantity,
						payer_note,
						route_parameters: Some(route_parameters),
					})
					.await,
			);
		},
		Commands::Bolt12ReceiveRefund { refund } => {
			handle_response_result::<_, Bolt12ReceiveRefundResponse>(
				client.bolt12_receive_refund(Bolt12ReceiveRefundRequest { refund }).await,
			);
		},
		Commands::Bolt12CreatePayerProof {
			payment_id,
			payment_preimage,
			invoice,
			note,
			include_offer_description,
			include_offer_issuer,
			include_invoice_amount,
			include_invoice_created_at,
			extra_tlv_types,
		} => {
			let options = PayerProofOptions {
				note,
				include_offer_description,
				include_offer_issuer,
				include_invoice_amount,
				include_invoice_created_at,
				extra_tlv_types,
			};
			handle_response_result::<_, Bolt12CreatePayerProofResponse>(
				client
					.bolt12_create_payer_proof(Bolt12CreatePayerProofRequest {
						payment_id,
						payment_preimage,
						invoice,
						options: Some(options),
					})
					.await,
			);
		},
		Commands::SpontaneousSend {
			node_id,
			amount,
			max_total_routing_fee,
			max_total_cltv_expiry_delta,
			max_path_count,
			max_channel_saturation_power_of_half,
			custom_tlvs,
			preimage,
		} => {
			let amount_msat = amount.to_msat();
			let max_total_routing_fee_msat = max_total_routing_fee.map(|a| a.to_msat());
			let route_parameters = RouteParametersConfig {
				max_total_routing_fee_msat,
				max_total_cltv_expiry_delta: max_total_cltv_expiry_delta
					.unwrap_or(DEFAULT_MAX_TOTAL_CLTV_EXPIRY_DELTA),
				max_path_count: max_path_count.unwrap_or(DEFAULT_MAX_PATH_COUNT),
				max_channel_saturation_power_of_half: max_channel_saturation_power_of_half
					.unwrap_or(DEFAULT_MAX_CHANNEL_SATURATION_POWER_OF_HALF),
			};

			let proto_custom_tlvs: Vec<_> = custom_tlvs
				.into_iter()
				.map(|(type_num, value)| CustomTlvRecord { type_num, value: value.into() })
				.collect();

			handle_response_result::<_, SpontaneousSendResponse>(
				client
					.spontaneous_send(SpontaneousSendRequest {
						amount_msat,
						node_id,
						route_parameters: Some(route_parameters),
						custom_tlvs: proto_custom_tlvs,
						preimage: preimage.map(|p| p.to_hex_string()),
					})
					.await,
			);
		},
		Commands::SpontaneousSendProbes { node_id, amount } => {
			handle_response_result::<_, SpontaneousSendProbesResponse>(
				client
					.spontaneous_send_probes(SpontaneousSendProbesRequest {
						amount_msat: amount.to_msat(),
						node_id,
					})
					.await,
			);
		},
		Commands::Pay {
			uri,
			amount,
			max_total_routing_fee,
			max_total_cltv_expiry_delta,
			max_path_count,
			max_channel_saturation_power_of_half,
			wait,
			wait_timeout,
		} => {
			let amount_msat = amount.map(|a| a.to_msat());
			let max_total_routing_fee_msat = max_total_routing_fee.map(|a| a.to_msat());
			let route_parameters = RouteParametersConfig {
				max_total_routing_fee_msat,
				max_total_cltv_expiry_delta: max_total_cltv_expiry_delta
					.unwrap_or(DEFAULT_MAX_TOTAL_CLTV_EXPIRY_DELTA),
				max_path_count: max_path_count.unwrap_or(DEFAULT_MAX_PATH_COUNT),
				max_channel_saturation_power_of_half: max_channel_saturation_power_of_half
					.unwrap_or(DEFAULT_MAX_CHANNEL_SATURATION_POWER_OF_HALF),
			};
			let request =
				UnifiedSendRequest { uri, amount_msat, route_parameters: Some(route_parameters) };
			if wait {
				let timeout = wait_timeout.map(std::time::Duration::from_secs);
				pay_wait::pay_and_wait(&client, request, timeout).await;
			} else {
				handle_response_result::<_, UnifiedSendResponse>(
					client.unified_send(request).await,
				);
			}
		},
		Commands::DecodeInvoice { invoice } => {
			handle_response_result::<_, DecodeInvoiceResponse>(
				client.decode_invoice(DecodeInvoiceRequest { invoice }).await,
			);
		},
		Commands::DecodeOffer { offer } => {
			handle_response_result::<_, DecodeOfferResponse>(
				client.decode_offer(DecodeOfferRequest { offer }).await,
			);
		},
		Commands::CloseChannel { user_channel_id, counterparty_node_id } => {
			handle_response_result::<_, CloseChannelResponse>(
				client
					.close_channel(CloseChannelRequest { user_channel_id, counterparty_node_id })
					.await,
			);
		},
		Commands::ForceCloseChannel {
			user_channel_id,
			counterparty_node_id,
			force_close_reason,
		} => {
			handle_response_result::<_, ForceCloseChannelResponse>(
				client
					.force_close_channel(ForceCloseChannelRequest {
						user_channel_id,
						counterparty_node_id,
						force_close_reason,
					})
					.await,
			);
		},
		Commands::OpenChannel {
			node_pubkey,
			address,
			channel_amount,
			push_to_counterparty,
			announce_channel,
			disable_counterparty_reserve,
			fee_rate_sat_per_vb,
			forwarding_fee_proportional_millionths,
			forwarding_fee_base_msat,
			cltv_expiry_delta,
			wait,
			wait_timeout,
		} => {
			let amount = match channel_amount.to_sat().unwrap_or_else(|e| handle_error_msg(e)) {
				Some(amount_sats) => open_channel_request::Amount::ChannelAmountSats(amount_sats),
				None => open_channel_request::Amount::AllFunds(AllFunds {}),
			};
			let push_to_counterparty_msat = push_to_counterparty.map(|a| a.to_msat());
			let channel_config = build_open_channel_config(
				forwarding_fee_proportional_millionths,
				forwarding_fee_base_msat,
				cltv_expiry_delta,
			);
			if announce_channel && disable_counterparty_reserve {
				handle_error(LdkServerError::new(
					InvalidRequestError,
					"Cannot set both `announce_channel` and `disable_counterparty_reserve`",
				));
			}

			let request = OpenChannelRequest {
				node_pubkey,
				address,
				amount: Some(amount),
				push_to_counterparty_msat,
				channel_config,
				announce_channel,
				disable_counterparty_reserve,
				fee_rate_sat_per_vb,
			};
			if wait {
				let timeout = wait_timeout.map(std::time::Duration::from_secs);
				open_channel_wait::open_channel_and_wait(&client, request, timeout).await;
			} else {
				handle_response_result::<_, OpenChannelResponse>(
					client.open_channel(request).await,
				);
			}
		},
		Commands::SpliceIn {
			user_channel_id,
			counterparty_node_id,
			splice_amount,
			min_fee_rate_sat_per_vb,
		} => {
			let amount = match splice_amount.to_sat().unwrap_or_else(|e| handle_error_msg(e)) {
				Some(amount_sats) => splice_in_request::Amount::SpliceAmountSats(amount_sats),
				None => splice_in_request::Amount::AllFunds(AllFunds {}),
			};
			handle_response_result::<_, SpliceInResponse>(
				client
					.splice_in(SpliceInRequest {
						user_channel_id,
						counterparty_node_id,
						amount: Some(amount),
						min_fee_rate_sat_per_vb,
					})
					.await,
			);
		},
		Commands::SpliceOut {
			user_channel_id,
			counterparty_node_id,
			address,
			splice_amount,
			min_fee_rate_sat_per_vb,
		} => {
			let amount = match splice_amount.to_sat().unwrap_or_else(|e| handle_error_msg(e)) {
				Some(amount_sats) => splice_out_request::Amount::SpliceAmountSats(amount_sats),
				None => splice_out_request::Amount::AllFunds(AllFunds {}),
			};
			handle_response_result::<_, SpliceOutResponse>(
				client
					.splice_out(SpliceOutRequest {
						user_channel_id,
						counterparty_node_id,
						address,
						amount: Some(amount),
						min_fee_rate_sat_per_vb,
					})
					.await,
			);
		},
		Commands::BumpChannelFundingFee {
			user_channel_id,
			counterparty_node_id,
			min_fee_rate_sat_per_vb,
		} => {
			handle_response_result::<_, BumpChannelFundingFeeResponse>(
				client
					.bump_channel_funding_fee(BumpChannelFundingFeeRequest {
						user_channel_id,
						counterparty_node_id,
						min_fee_rate_sat_per_vb,
					})
					.await,
			);
		},
		Commands::ListChannels => {
			handle_response_result::<_, ListChannelsResponse>(
				client.list_channels(ListChannelsRequest {}).await,
			);
		},
		Commands::ListPayments { number_of_payments, page_token } => {
			handle_response_result::<_, CliListPaymentsResponse>(
				fetch_paginated(
					number_of_payments,
					page_token,
					|pt| client.list_payments(ListPaymentsRequest { page_token: pt }),
					|r| (r.payments, r.next_page_token),
				)
				.await,
			);
		},
		Commands::GetPaymentDetails { payment_id } => {
			handle_response_result::<_, GetPaymentDetailsResponse>(
				client.get_payment_details(GetPaymentDetailsRequest { payment_id }).await,
			);
		},
		Commands::GetForwardedPaymentDetails { forwarded_payment_id } => {
			handle_response_result::<_, GetForwardedPaymentDetailsResponse>(
				client
					.get_forwarded_payment_details(GetForwardedPaymentDetailsRequest {
						forwarded_payment_id,
					})
					.await,
			);
		},
		Commands::GetForwardedPaymentTrackingMode => {
			handle_response_result::<_, GetForwardedPaymentTrackingModeResponse>(
				client
					.get_forwarded_payment_tracking_mode(GetForwardedPaymentTrackingModeRequest {})
					.await,
			);
		},
		Commands::GetChannelForwardingStats { channel_id } => {
			handle_response_result::<_, GetChannelForwardingStatsResponse>(
				client
					.get_channel_forwarding_stats(GetChannelForwardingStatsRequest { channel_id })
					.await,
			);
		},
		Commands::ListChannelForwardingStats { number_of_records, page_token } => {
			handle_response_result::<
				_,
				CliPaginatedResponse<
					ldk_server_client::ldk_server_grpc::types::ChannelForwardingStats,
				>,
			>(
				fetch_paginated(
					number_of_records,
					page_token,
					|page_token| {
						client.list_channel_forwarding_stats(ListChannelForwardingStatsRequest {
							page_token,
						})
					},
					|r| (r.stats, r.next_page_token),
				)
				.await,
			);
		},
		Commands::ListChannelPairForwardingStats { number_of_records, page_token } => {
			handle_response_result::<
				_,
				CliPaginatedResponse<
					ldk_server_client::ldk_server_grpc::types::ChannelPairForwardingStats,
				>,
			>(
				fetch_paginated(
					number_of_records,
					page_token,
					|page_token| {
						client.list_channel_pair_forwarding_stats(
							ListChannelPairForwardingStatsRequest { page_token },
						)
					},
					|r| (r.stats, r.next_page_token),
				)
				.await,
			);
		},
		Commands::ListForwardedPayments { number_of_payments, page_token } => {
			handle_response_result::<_, CliListForwardedPaymentsResponse>(
				fetch_paginated(
					number_of_payments,
					page_token,
					|pt| {
						client.list_forwarded_payments(ListForwardedPaymentsRequest {
							page_token: pt,
						})
					},
					|r| (r.forwarded_payments, r.next_page_token),
				)
				.await,
			);
		},
		Commands::UpdateChannelConfig {
			user_channel_id,
			counterparty_node_id,
			forwarding_fee_proportional_millionths,
			forwarding_fee_base_msat,
			cltv_expiry_delta,
		} => {
			let channel_config = ChannelConfig {
				forwarding_fee_proportional_millionths,
				forwarding_fee_base_msat,
				cltv_expiry_delta,
				force_close_avoidance_max_fee_satoshis: None,
				accept_underpaying_htlcs: None,
				max_dust_htlc_exposure: None,
			};

			handle_response_result::<_, UpdateChannelConfigResponse>(
				client
					.update_channel_config(UpdateChannelConfigRequest {
						user_channel_id,
						counterparty_node_id,
						channel_config: Some(channel_config),
					})
					.await,
			);
		},
		Commands::ConnectPeer { node_pubkey, address, persist } => {
			let (node_pubkey, address) = if let Some(address) = address {
				(node_pubkey, address)
			} else if let Some((pubkey, addr)) = node_pubkey.split_once('@') {
				(pubkey.to_string(), addr.to_string())
			} else {
				eprintln!("Error: address is required. Provide it as pubkey@address or as a separate argument.");
				std::process::exit(1);
			};
			handle_response_result::<_, ConnectPeerResponse>(
				client.connect_peer(ConnectPeerRequest { node_pubkey, address, persist }).await,
			);
		},
		Commands::DisconnectPeer { node_pubkey } => {
			handle_response_result::<_, DisconnectPeerResponse>(
				client.disconnect_peer(DisconnectPeerRequest { node_pubkey }).await,
			);
		},
		Commands::ListPeers => {
			handle_response_result::<_, ListPeersResponse>(
				client.list_peers(ListPeersRequest {}).await,
			);
		},
		Commands::SignMessage { message } => {
			handle_response_result::<_, SignMessageResponse>(
				client
					.sign_message(SignMessageRequest { message: message.into_bytes().into() })
					.await,
			);
		},
		Commands::VerifySignature { message, signature, public_key } => {
			handle_response_result::<_, VerifySignatureResponse>(
				client
					.verify_signature(VerifySignatureRequest {
						message: message.into_bytes().into(),
						signature,
						public_key,
					})
					.await,
			);
		},
		Commands::ExportPathfindingScores => {
			handle_response_result::<_, Value>(
				client.export_pathfinding_scores(ExportPathfindingScoresRequest {}).await.map(
					|s| {
						let scores_hex = s.scores.as_hex().to_string();
						json!({ "pathfinding_scores": scores_hex })
					},
				),
			);
		},
		Commands::GraphListChannels => {
			handle_response_result::<_, GraphListChannelsResponse>(
				client.graph_list_channels(GraphListChannelsRequest {}).await,
			);
		},
		Commands::GraphGetChannel { short_channel_id } => {
			handle_response_result::<_, GraphGetChannelResponse>(
				client.graph_get_channel(GraphGetChannelRequest { short_channel_id }).await,
			);
		},
		Commands::GraphListNodes => {
			handle_response_result::<_, GraphListNodesResponse>(
				client.graph_list_nodes(GraphListNodesRequest {}).await,
			);
		},
		Commands::GraphGetNode { node_id } => {
			handle_response_result::<_, GraphGetNodeResponse>(
				client.graph_get_node(GraphGetNodeRequest { node_id }).await,
			);
		},
		Commands::CreateMacaroon { name, permissions, preset } => {
			let permissions = preset.map(MacaroonPreset::permissions).unwrap_or(permissions);
			handle_response_result::<_, CreateMacaroonResponse>(
				client.create_macaroon(CreateMacaroonRequest { name, permissions }).await,
			);
		},
		Commands::ListMacaroons => {
			handle_response_result::<_, ListMacaroonsResponse>(
				client.list_macaroons(ListMacaroonsRequest {}).await,
			);
		},
		Commands::RevokeMacaroon { id } => {
			handle_response_result::<_, RevokeMacaroonResponse>(
				client.revoke_macaroon(RevokeMacaroonRequest { id }).await,
			);
		},
		Commands::GetPermissions => {
			handle_response_result::<_, GetPermissionsResponse>(
				client.get_permissions(GetPermissionsRequest {}).await,
			);
		},
		Commands::DeriveMacaroon { .. } => unreachable!("Handled before connecting"),
		Commands::Completions { .. } => unreachable!("Handled above"),
	}
}

fn load_client_config(explicit_path: Option<PathBuf>) -> Result<Option<Config>, String> {
	let config_path = explicit_path.clone().or_else(get_default_config_path);
	match config_path {
		Some(path) if path.is_file() => load_config(&path).map(Some),
		Some(path) if explicit_path.is_some() => {
			Err(format!("Config file '{}' does not exist or is not a file", path.display()))
		},
		_ => Ok(None),
	}
}

fn build_open_channel_config(
	forwarding_fee_proportional_millionths: Option<u32>, forwarding_fee_base_msat: Option<u32>,
	cltv_expiry_delta: Option<u32>,
) -> Option<ChannelConfig> {
	// Only create a config if at least one field is set
	if forwarding_fee_proportional_millionths.is_none()
		&& forwarding_fee_base_msat.is_none()
		&& cltv_expiry_delta.is_none()
	{
		return None;
	}

	Some(ChannelConfig {
		forwarding_fee_proportional_millionths,
		forwarding_fee_base_msat,
		cltv_expiry_delta,
		force_close_avoidance_max_fee_satoshis: None,
		accept_underpaying_htlcs: None,
		max_dust_htlc_exposure: None,
	})
}

async fn fetch_paginated<T, R, Fut>(
	target_count: Option<u64>, initial_page_token: Option<String>,
	fetch_page: impl Fn(Option<String>) -> Fut, extract: impl Fn(R) -> (Vec<T>, Option<String>),
) -> Result<CliPaginatedResponse<T>, LdkServerError>
where
	Fut: std::future::Future<Output = Result<R, LdkServerError>>,
{
	match target_count {
		Some(count) => {
			let mut items = Vec::with_capacity(count as usize);
			let mut page_token = initial_page_token;
			let mut next_page_token;

			loop {
				let response = fetch_page(page_token).await?;
				let (new_items, new_next_page_token) = extract(response);
				items.extend(new_items);
				next_page_token = new_next_page_token;

				if items.len() >= count as usize || next_page_token.is_none() {
					break;
				}
				page_token = next_page_token;
			}

			Ok(CliPaginatedResponse::new(items, next_page_token))
		},
		None => {
			let response = fetch_page(initial_page_token).await?;
			let (items, next_page_token) = extract(response);
			Ok(CliPaginatedResponse::new(items, next_page_token))
		},
	}
}

/// Escapes Unicode bidirectional control characters as `\uXXXX` so they are visible
/// in terminal output rather than silently reordering displayed text.
/// serde_json already escapes ASCII control characters (U+0000–U+001F), but bidi
/// overrides (U+200E–U+2069) pass through unescaped.
pub(crate) fn sanitize_for_terminal(s: String) -> String {
	fn is_bidi_control(c: char) -> bool {
		matches!(
			c,
			'\u{200E}' // LEFT-TO-RIGHT MARK
			| '\u{200F}' // RIGHT-TO-LEFT MARK
			| '\u{202A}' // LEFT-TO-RIGHT EMBEDDING
			| '\u{202B}' // RIGHT-TO-LEFT EMBEDDING
			| '\u{202C}' // POP DIRECTIONAL FORMATTING
			| '\u{202D}' // LEFT-TO-RIGHT OVERRIDE
			| '\u{202E}' // RIGHT-TO-LEFT OVERRIDE
			| '\u{2066}' // LEFT-TO-RIGHT ISOLATE
			| '\u{2067}' // RIGHT-TO-LEFT ISOLATE
			| '\u{2068}' // FIRST STRONG ISOLATE
			| '\u{2069}' // POP DIRECTIONAL ISOLATE
		)
	}
	if !s.chars().any(is_bidi_control) {
		return s;
	}
	let mut out = String::with_capacity(s.len());
	for c in s.chars() {
		if is_bidi_control(c) {
			write!(out, "\\u{:04X}", c as u32).unwrap();
		} else {
			out.push(c);
		}
	}
	out
}

pub(crate) fn print_response<T: Serialize + std::fmt::Debug>(value: &T) {
	match serde_json::to_string_pretty(value) {
		Ok(json) => println!("{}", sanitize_for_terminal(json)),
		Err(e) => {
			eprintln!("Error serializing response ({value:?}) to JSON: {e}");
			std::process::exit(1);
		},
	}
}

pub(crate) fn handle_response_result<Rs, Js>(response: Result<Rs, LdkServerError>)
where
	Rs: Into<Js>,
	Js: Serialize + std::fmt::Debug,
{
	match response {
		Ok(response) => {
			let json_response: Js = response.into();
			print_response(&json_response);
		},
		Err(e) => {
			handle_error(e);
		},
	}
}

fn parse_bolt11_invoice_description(
	description: Option<String>, description_hash: Option<String>,
) -> Option<Bolt11InvoiceDescription> {
	match (description, description_hash) {
		(Some(desc), None) => Some(Bolt11InvoiceDescription {
			kind: Some(bolt11_invoice_description::Kind::Direct(desc)),
		}),
		(None, Some(hash)) => Some(Bolt11InvoiceDescription {
			kind: Some(bolt11_invoice_description::Kind::Hash(hash)),
		}),
		(Some(_), Some(_)) => handle_error(LdkServerError::new(
			InvalidRequestError,
			"Only one of description or description_hash can be set.".to_string(),
		)),
		(None, None) => None,
	}
}

fn parse_custom_tlv(s: &str) -> Result<(u64, Vec<u8>), String> {
	let (type_str, hex_str) =
		s.split_once(':').ok_or_else(|| format!("expected <type_num>:<hex_value>, got '{s}'"))?;
	let type_num: u64 =
		type_str.parse().map_err(|e| format!("invalid type number '{type_str}': {e}"))?;
	if type_num < 65536 {
		return Err(format!("type number must be >= 65536, got {type_num}"));
	}
	let value =
		Vec::<u8>::from_hex(hex_str).map_err(|e| format!("invalid hex value '{hex_str}': {e}"))?;
	Ok((type_num, value))
}

fn handle_error_msg(msg: String) -> ! {
	eprintln!("Error: {}", sanitize_for_terminal(msg));
	std::process::exit(1);
}

pub(crate) fn handle_error(e: LdkServerError) -> ! {
	let error_type = match e.error_code {
		InvalidRequestError => "Invalid Request",
		AuthError => "Authentication Error",
		AuthorizationError => "Permission Denied",
		LightningError => "Lightning Error",
		InternalServerError => "Internal Server Error",
		InternalError => "Internal Error",
	};
	eprintln!("Error ({}): {}", error_type, sanitize_for_terminal(e.message));
	std::process::exit(1); // Exit with status code 1 on error.
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn macaroon_presets_parse_and_appear_in_help() {
		for (name, expected) in [
			("readonly", MacaroonPreset::Readonly),
			("invoice", MacaroonPreset::Invoice),
			("admin", MacaroonPreset::Admin),
		] {
			let cli = Cli::try_parse_from([
				"ldk-server-cli",
				"create-macaroon",
				"test",
				"--preset",
				name,
			])
			.unwrap();
			let Commands::CreateMacaroon { preset, .. } = cli.command else {
				panic!("Expected CreateMacaroon");
			};
			assert_eq!(preset, Some(expected));
		}
		assert!(Cli::try_parse_from([
			"ldk-server-cli",
			"create-macaroon",
			"test",
			"--preset",
			"unknown",
		])
		.is_err());
		let help = Cli::try_parse_from(["ldk-server-cli", "create-macaroon", "--help"])
			.err()
			.unwrap()
			.to_string();
		assert!(help.contains("[possible values: readonly, invoice, admin]"));
	}

	#[test]
	fn onchain_bump_fee_arguments() {
		for rate in [None, Some("12")] {
			let mut args = vec!["ldk-server-cli", "onchain-bump-fee", "payment"];
			if let Some(rate) = rate {
				args.extend(["--fee-rate-sat-per-vb", rate]);
			}
			let cli = Cli::try_parse_from(args).unwrap();
			match cli.command {
				Commands::OnchainBumpFee { payment_id, fee_rate_sat_per_vb } => {
					assert_eq!(payment_id, "payment");
					assert_eq!(fee_rate_sat_per_vb, rate.map(|r| r.parse().unwrap()));
				},
				_ => panic!("wrong command"),
			}
		}
		for rate in ["-1", "1.5", "18446744073709551616"] {
			assert!(Cli::try_parse_from([
				"ldk-server-cli",
				"onchain-bump-fee",
				"payment",
				"--fee-rate-sat-per-vb",
				rate
			])
			.is_err());
		}
	}

	#[test]
	fn bump_channel_funding_fee_arguments() {
		for rate in [None, Some("12")] {
			let mut args = vec!["ldk-server-cli", "bump-channel-funding-fee", "42", "peer"];
			if let Some(rate) = rate {
				args.extend(["--min-fee-rate-sat-per-vb", rate]);
			}
			let cli = Cli::try_parse_from(args).unwrap();
			match cli.command {
				Commands::BumpChannelFundingFee {
					user_channel_id,
					counterparty_node_id,
					min_fee_rate_sat_per_vb,
				} => {
					assert_eq!(user_channel_id, "42");
					assert_eq!(counterparty_node_id, "peer");
					assert_eq!(min_fee_rate_sat_per_vb, rate.map(|r| r.parse().unwrap()));
				},
				_ => panic!("wrong command"),
			}
		}
		assert!(Cli::try_parse_from([
			"ldk-server-cli",
			"bump-channel-funding-fee",
			"42",
			"peer",
			"--min-fee-rate-sat-per-vb",
			"1.5"
		])
		.is_err());
	}

	#[test]
	fn splice_out_arguments() {
		for (amount, expected, rate) in [("50sat", Some(50), None), ("all", None, Some("3"))] {
			let mut args = vec!["ldk-server-cli", "splice-out", "42", "peer", amount];
			if let Some(rate) = rate {
				args.extend(["--min-fee-rate-sat-per-vb", rate]);
			}
			let cli = Cli::try_parse_from(args).unwrap();
			match cli.command {
				Commands::SpliceOut { splice_amount, min_fee_rate_sat_per_vb, .. } => {
					assert_eq!(splice_amount.to_sat().unwrap(), expected);
					assert_eq!(min_fee_rate_sat_per_vb, rate.map(|r| r.parse().unwrap()));
				},
				_ => panic!("wrong command"),
			}
		}
	}

	#[tokio::test]
	async fn fetch_paginated_collects_multiple_pages() {
		let response = fetch_paginated(
			Some(3),
			None,
			|page_token| async move {
				match page_token {
					None => {
						Ok::<_, LdkServerError>((vec![1, 2], Some("store:v2:cursor:7".to_string())))
					},
					Some(token) => {
						assert_eq!(token, "store:v2:cursor:7");
						Ok((vec![3], None))
					},
				}
			},
			|response| response,
		)
		.await
		.unwrap();

		assert_eq!(response.list, vec![1, 2, 3]);
		assert!(response.next_page_token.is_none());
	}

	#[test]
	fn load_client_config_rejects_missing_explicit_path() {
		let nonce =
			std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
		let path = std::env::temp_dir()
			.join(format!("ldk-server-cli-missing-config-{}-{nonce}.toml", std::process::id()));

		let error = load_client_config(Some(path.clone())).unwrap_err();

		assert!(error.contains(&path.display().to_string()));
	}

	#[test]
	fn parse_custom_tlv_accepts_valid_record() {
		let (type_num, value) = parse_custom_tlv("65537:deadbeef").unwrap();
		assert_eq!(type_num, 65537);
		assert_eq!(value, vec![0xde, 0xad, 0xbe, 0xef]);
	}

	#[test]
	fn parse_custom_tlv_rejects_missing_separator() {
		let err = parse_custom_tlv("65537").unwrap_err();
		assert!(err.contains("expected <type_num>:<hex_value>"));
	}

	#[test]
	fn parse_custom_tlv_rejects_reserved_type() {
		let err = parse_custom_tlv("65535:00").unwrap_err();
		assert!(err.contains("type number must be >= 65536"));
	}

	#[test]
	fn parse_custom_tlv_rejects_invalid_hex() {
		let err = parse_custom_tlv("65537:not-hex").unwrap_err();
		assert!(err.contains("invalid hex value"));
	}
}
