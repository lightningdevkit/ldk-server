// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

/// Each message on an event subscription carries one node event.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct EventEnvelope {
	#[prost(oneof = "event_envelope::Event", tags = "1, 2, 3, 4, 5, 6, 7, 8")]
	pub event: ::core::option::Option<event_envelope::Event>,
}
/// Nested message and enum types in `EventEnvelope`.
pub mod event_envelope {
	#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
	#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
	#[allow(clippy::derive_partial_eq_without_eq)]
	#[derive(Clone, PartialEq, ::prost::Oneof)]
	pub enum Event {
		#[prost(message, tag = "1")]
		PaymentReceived(super::PaymentReceived),
		#[prost(message, tag = "2")]
		PaymentSuccessful(super::PaymentSuccessful),
		#[prost(message, tag = "3")]
		PaymentFailed(super::PaymentFailed),
		#[prost(message, tag = "4")]
		PaymentForwarded(super::PaymentForwarded),
		#[prost(message, tag = "5")]
		PaymentClaimable(super::PaymentClaimable),
		#[prost(message, tag = "6")]
		ChannelStateChanged(super::ChannelStateChanged),
		#[prost(message, tag = "7")]
		SpliceNegotiated(super::SpliceNegotiated),
		#[prost(message, tag = "8")]
		SpliceNegotiationFailed(super::SpliceNegotiationFailed),
	}
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct CounterpartyForceClosedDetails {
	#[prost(string, tag = "1")]
	pub peer_msg: ::prost::alloc::string::String,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct HolderForceClosedDetails {
	#[prost(bool, optional, tag = "1")]
	pub broadcasted_latest_txn: ::core::option::Option<bool>,
	#[prost(string, tag = "2")]
	pub message: ::prost::alloc::string::String,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct ProcessingErrorDetails {
	#[prost(string, tag = "1")]
	pub err: ::prost::alloc::string::String,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct HtlcsTimedOutDetails {
	#[prost(string, optional, tag = "1")]
	pub payment_hash: ::core::option::Option<::prost::alloc::string::String>,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct PeerFeerateTooLowDetails {
	#[prost(uint32, tag = "1")]
	pub peer_feerate_sat_per_kw: u32,
	#[prost(uint32, tag = "2")]
	pub required_feerate_sat_per_kw: u32,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct ChannelStateChangeReason {
	#[prost(enumeration = "ChannelStateChangeReasonKind", tag = "1")]
	pub kind: i32,
	#[prost(string, tag = "2")]
	pub message: ::prost::alloc::string::String,
	#[prost(oneof = "channel_state_change_reason::Details", tags = "3, 4, 5, 6, 7")]
	pub details: ::core::option::Option<channel_state_change_reason::Details>,
}
/// Nested message and enum types in `ChannelStateChangeReason`.
pub mod channel_state_change_reason {
	#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
	#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
	#[allow(clippy::derive_partial_eq_without_eq)]
	#[derive(Clone, PartialEq, ::prost::Oneof)]
	pub enum Details {
		#[prost(message, tag = "3")]
		CounterpartyForceClosed(super::CounterpartyForceClosedDetails),
		#[prost(message, tag = "4")]
		HolderForceClosed(super::HolderForceClosedDetails),
		#[prost(message, tag = "5")]
		ProcessingError(super::ProcessingErrorDetails),
		#[prost(message, tag = "6")]
		HtlcsTimedOut(super::HtlcsTimedOutDetails),
		#[prost(message, tag = "7")]
		PeerFeerateTooLow(super::PeerFeerateTooLowDetails),
	}
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct ChannelStateChanged {
	#[prost(string, tag = "1")]
	pub channel_id: ::prost::alloc::string::String,
	#[prost(string, tag = "2")]
	pub user_channel_id: ::prost::alloc::string::String,
	#[prost(string, optional, tag = "3")]
	pub counterparty_node_id: ::core::option::Option<::prost::alloc::string::String>,
	#[prost(enumeration = "ChannelState", tag = "4")]
	pub state: i32,
	#[prost(string, optional, tag = "5")]
	pub funding_txo: ::core::option::Option<::prost::alloc::string::String>,
	#[prost(message, optional, tag = "6")]
	pub reason: ::core::option::Option<ChannelStateChangeReason>,
	#[prost(enumeration = "ChannelClosureInitiator", tag = "7")]
	pub closure_initiator: i32,
	/// The `temporary_channel_id` this channel used to be known by during channel establishment.
	///
	/// Only set when `state` is `CHANNEL_STATE_PENDING`.
	#[prost(string, optional, tag = "8")]
	pub former_temporary_channel_id: ::core::option::Option<::prost::alloc::string::String>,
}
/// SpliceNegotiated indicates a channel splice has been negotiated and the funding
/// transaction is pending confirmation on-chain.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct SpliceNegotiated {
	#[prost(string, tag = "1")]
	pub channel_id: ::prost::alloc::string::String,
	#[prost(string, tag = "2")]
	pub user_channel_id: ::prost::alloc::string::String,
	#[prost(string, tag = "3")]
	pub counterparty_node_id: ::prost::alloc::string::String,
	/// The outpoint of the channel's splice funding transaction.
	#[prost(string, tag = "4")]
	pub new_funding_txo: ::prost::alloc::string::String,
}
/// The parameters of a splice adding funds to a channel.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct SpliceInParameters {
	/// The amount added to the channel, in satoshis, net of fees and change.
	#[prost(uint64, tag = "1")]
	pub amount_sats: u64,
}
/// An output paid from a channel by a splice-out.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct SpliceOutput {
	/// The amount paid to the output, in satoshis.
	#[prost(uint64, tag = "1")]
	pub amount_sats: u64,
	/// The hex-encoded script the output pays to.
	#[prost(string, tag = "2")]
	pub script_pubkey: ::prost::alloc::string::String,
}
/// The parameters of a splice removing funds from a channel.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct SpliceOutParameters {
	/// The outputs paid from the channel.
	#[prost(message, repeated, tag = "1")]
	pub outputs: ::prost::alloc::vec::Vec<SpliceOutput>,
}
/// SpliceNegotiationFailed indicates a channel splice negotiation round, or a fee bump of a
/// splice's funding transaction, has failed. A failed fee bump leaves the splice it meant to
/// bump unaffected.
///
/// This is the only report of a failure that follows a successful splice or fee bump RPC. Events
/// are not replayed, so subscribe before making the request.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct SpliceNegotiationFailed {
	#[prost(string, tag = "1")]
	pub channel_id: ::prost::alloc::string::String,
	#[prost(string, tag = "2")]
	pub user_channel_id: ::prost::alloc::string::String,
	#[prost(string, tag = "3")]
	pub counterparty_node_id: ::prost::alloc::string::String,
	/// Why the negotiation failed. Unset if no reason was recorded, or if the reason is not known
	/// to this version.
	#[prost(enumeration = "SpliceFailureReason", optional, tag = "4")]
	#[cfg_attr(
		feature = "serde",
		serde(serialize_with = "crate::serde_utils::serialize_splice_failure_reason")
	)]
	pub reason: ::core::option::Option<i32>,
	/// The counterparty's abort message for `SPLICE_FAILURE_REASON_COUNTERPARTY_ABORTED`, or a
	/// developer-readable error message for `SPLICE_FAILURE_REASON_NEGOTIATION_ERROR`.
	///
	/// **Caution**: The abort message comes from an untrusted source. All non-printable characters
	/// are sanitized and replaced with safe characters.
	#[prost(string, optional, tag = "5")]
	pub reason_message: ::core::option::Option<::prost::alloc::string::String>,
	/// What the failed splice would have done with this node's funds, so that it may be retried.
	/// A failed fee bump describes the splice it meant to bump. Unset if not recorded.
	#[prost(oneof = "splice_negotiation_failed::Parameters", tags = "6, 7")]
	pub parameters: ::core::option::Option<splice_negotiation_failed::Parameters>,
}
/// Nested message and enum types in `SpliceNegotiationFailed`.
pub mod splice_negotiation_failed {
	/// What the failed splice would have done with this node's funds, so that it may be retried.
	/// A failed fee bump describes the splice it meant to bump. Unset if not recorded.
	#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
	#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
	#[allow(clippy::derive_partial_eq_without_eq)]
	#[derive(Clone, PartialEq, ::prost::Oneof)]
	pub enum Parameters {
		/// The splice was adding funds to the channel.
		#[prost(message, tag = "6")]
		SpliceIn(super::SpliceInParameters),
		/// The splice was removing funds from the channel.
		#[prost(message, tag = "7")]
		SpliceOut(super::SpliceOutParameters),
	}
}
/// PaymentReceived indicates a payment has been received.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct PaymentReceived {
	/// The local identifier used to track the payment, in hex-encoded form.
	#[prost(string, tag = "1")]
	pub payment_id: ::prost::alloc::string::String,
	/// Current payment details, if available from the payment store.
	#[prost(message, optional, tag = "2")]
	pub payment: ::core::option::Option<super::types::Payment>,
	/// Custom TLV records attached to the incoming payment, if any.
	#[prost(message, repeated, tag = "3")]
	pub custom_records: ::prost::alloc::vec::Vec<super::types::CustomTlvRecord>,
	/// The hex-encoded payment hash.
	#[prost(string, tag = "4")]
	pub payment_hash: ::prost::alloc::string::String,
	/// The amount received in millisatoshis.
	#[prost(uint64, tag = "5")]
	pub amount_msat: u64,
}
/// PaymentSuccessful indicates a sent payment was successful.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct PaymentSuccessful {
	/// The local identifier used to track the payment, in hex-encoded form.
	#[prost(string, tag = "1")]
	pub payment_id: ::prost::alloc::string::String,
	/// Current payment details, if available from the payment store.
	#[prost(message, optional, tag = "2")]
	pub payment: ::core::option::Option<super::types::Payment>,
	/// The hex-encoded payment preimage, if supplied by LDK Node.
	/// Keep it to build a BOLT 12 payer proof.
	#[prost(string, optional, tag = "3")]
	pub payment_preimage: ::core::option::Option<::prost::alloc::string::String>,
	/// The hex-encoded paid BOLT 12 invoice, when the payment was for a standard BOLT 12 invoice.
	/// Unset for non-BOLT12 payments and for static invoices used in async payments.
	#[prost(string, optional, tag = "4")]
	pub bolt12_invoice: ::core::option::Option<::prost::alloc::string::String>,
	/// The hex-encoded payment hash.
	#[prost(string, tag = "5")]
	pub payment_hash: ::prost::alloc::string::String,
	/// The routing fee paid in millisatoshis, if known.
	#[prost(uint64, optional, tag = "6")]
	pub fee_paid_msat: ::core::option::Option<u64>,
}
/// PaymentFailed indicates a sent payment has failed.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct PaymentFailed {
	/// The local identifier used to track the payment, in hex-encoded form.
	#[prost(string, tag = "1")]
	pub payment_id: ::prost::alloc::string::String,
	/// Current payment details, if available from the payment store.
	#[prost(message, optional, tag = "2")]
	pub payment: ::core::option::Option<super::types::Payment>,
	/// The reason the payment failed, if known.
	///
	/// This is only available on the emitted event; `GetPaymentDetails` cannot
	/// recover it as LDK Node does not currently persist the failure reason in
	/// `PaymentDetails`.
	#[prost(enumeration = "PaymentFailureReason", optional, tag = "3")]
	#[cfg_attr(
		feature = "serde",
		serde(serialize_with = "crate::serde_utils::serialize_payment_failure_reason")
	)]
	pub reason: ::core::option::Option<i32>,
	/// The hex-encoded payment hash, if known when the payment failed.
	#[prost(string, optional, tag = "4")]
	pub payment_hash: ::core::option::Option<::prost::alloc::string::String>,
}
/// PaymentClaimable indicates a payment has arrived and is waiting to be manually claimed or failed.
/// LDK Node requests a decision for an inbound BOLT11 payment with a user-provided hash.
/// Resolve each payment by ID promptly, before `claim_deadline` when supplied.
/// The same invoice can produce more than one event. Fail unexpected duplicate or late payments.
/// Delivery through SubscribeEvents is best-effort and is not replayed. If the event is missed and
/// the payment is not otherwise claimed or failed, LDK Node automatically fails the HTLC backward at
/// claim_deadline.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct PaymentClaimable {
	/// The local identifier used to track the payment, in hex-encoded form.
	#[prost(string, tag = "1")]
	pub payment_id: ::prost::alloc::string::String,
	/// Current payment details, if available from the payment store.
	#[prost(message, optional, tag = "2")]
	pub payment: ::core::option::Option<super::types::Payment>,
	/// Custom TLV records attached to the claimable payment, if any.
	#[prost(message, repeated, tag = "3")]
	pub custom_records: ::prost::alloc::vec::Vec<super::types::CustomTlvRecord>,
	/// The block height at which this payment fails back, if known.
	#[prost(uint32, optional, tag = "4")]
	pub claim_deadline: ::core::option::Option<u32>,
	/// The amount in millisatoshis that is claimable. Validate this against the amount you expect
	/// before calling Bolt11ClaimForId, as claiming approves this amount. For a payment received
	/// via a JIT channel, this is net of the fee withheld by the LSP.
	#[prost(uint64, tag = "5")]
	pub claimable_amount_msat: u64,
	/// The hex-encoded payment hash.
	#[prost(string, tag = "6")]
	pub payment_hash: ::prost::alloc::string::String,
}
/// A payment was forwarded through the node.
/// Events can contain multiple HTLCs and do not always have a stored history record.
/// LDK Node does not supply a history record ID with the event.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "serde", serde(default))]
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct PaymentForwarded {
	/// The incoming HTLCs. May contain multiple entries for trampoline payments.
	/// Indices do not imply pairwise correspondence with next_htlcs.
	#[prost(message, repeated, tag = "1")]
	pub prev_htlcs: ::prost::alloc::vec::Vec<super::types::HtlcLocator>,
	/// The outgoing HTLCs. May contain multiple entries for trampoline payments.
	#[prost(message, repeated, tag = "2")]
	pub next_htlcs: ::prost::alloc::vec::Vec<super::types::HtlcLocator>,
	/// The total fee earned, in millisatoshis, if known.
	/// An on-chain claim by the next hop rounds its amount down to whole satoshis,
	/// which can increase this fee. In that case claim_from_onchain_tx is true.
	/// If the incoming channel was force-closed, the fee is unknown until the
	/// on-chain transaction fees are known.
	#[prost(uint64, optional, tag = "3")]
	pub total_fee_earned_msat: ::core::option::Option<u64>,
	/// The share of the total fee withheld in addition to the forwarding fee.
	/// Set only for an intercepted HTLC forwarded with less than the expected amount,
	/// if the fee is known. This is included in total_fee_earned_msat; do not add the two.
	#[prost(uint64, optional, tag = "4")]
	pub skimmed_fee_msat: ::core::option::Option<u64>,
	/// Whether the next hop claimed the forwarded HTLC through an on-chain transaction.
	#[prost(bool, tag = "5")]
	pub claim_from_onchain_tx: bool,
	/// The total outgoing amount after fees, in millisatoshis.
	#[prost(uint64, tag = "6")]
	pub outbound_amount_forwarded_msat: u64,
	/// The time the server handles the event, in seconds since the Unix epoch.
	/// This can be later than the stored forwarding time, including after a restart.
	#[prost(uint64, tag = "7")]
	pub observed_at_timestamp: u64,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum ChannelState {
	Unspecified = 0,
	Pending = 1,
	Ready = 2,
	/// Includes channels that closed before becoming ready.
	Closed = 3,
}
impl ChannelState {
	/// String value of the enum field names used in the ProtoBuf definition.
	///
	/// The values are not transformed in any way and thus are considered stable
	/// (if the ProtoBuf definition does not change) and safe for programmatic use.
	pub fn as_str_name(&self) -> &'static str {
		match self {
			ChannelState::Unspecified => "CHANNEL_STATE_UNSPECIFIED",
			ChannelState::Pending => "CHANNEL_STATE_PENDING",
			ChannelState::Ready => "CHANNEL_STATE_READY",
			ChannelState::Closed => "CHANNEL_STATE_CLOSED",
		}
	}
	/// Creates an enum from field names used in the ProtoBuf definition.
	pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
		match value {
			"CHANNEL_STATE_UNSPECIFIED" => Some(Self::Unspecified),
			"CHANNEL_STATE_PENDING" => Some(Self::Pending),
			"CHANNEL_STATE_READY" => Some(Self::Ready),
			"CHANNEL_STATE_CLOSED" => Some(Self::Closed),
			_ => None,
		}
	}
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum ChannelClosureInitiator {
	Unspecified = 0,
	Local = 1,
	Remote = 2,
	Unknown = 3,
}
impl ChannelClosureInitiator {
	/// String value of the enum field names used in the ProtoBuf definition.
	///
	/// The values are not transformed in any way and thus are considered stable
	/// (if the ProtoBuf definition does not change) and safe for programmatic use.
	pub fn as_str_name(&self) -> &'static str {
		match self {
			ChannelClosureInitiator::Unspecified => "CHANNEL_CLOSURE_INITIATOR_UNSPECIFIED",
			ChannelClosureInitiator::Local => "CHANNEL_CLOSURE_INITIATOR_LOCAL",
			ChannelClosureInitiator::Remote => "CHANNEL_CLOSURE_INITIATOR_REMOTE",
			ChannelClosureInitiator::Unknown => "CHANNEL_CLOSURE_INITIATOR_UNKNOWN",
		}
	}
	/// Creates an enum from field names used in the ProtoBuf definition.
	pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
		match value {
			"CHANNEL_CLOSURE_INITIATOR_UNSPECIFIED" => Some(Self::Unspecified),
			"CHANNEL_CLOSURE_INITIATOR_LOCAL" => Some(Self::Local),
			"CHANNEL_CLOSURE_INITIATOR_REMOTE" => Some(Self::Remote),
			"CHANNEL_CLOSURE_INITIATOR_UNKNOWN" => Some(Self::Unknown),
			_ => None,
		}
	}
}
/// PaymentFailureReason mirrors LDK's `lightning::events::PaymentFailureReason`,
/// indicating why a sent payment failed.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum PaymentFailureReason {
	Unspecified = 0,
	/// The intended recipient rejected our payment.
	RecipientRejected = 1,
	/// The user chose to abandon this payment by calling `abandon_payment`.
	UserAbandoned = 2,
	/// We exhausted all of our retry attempts while trying to send the payment,
	/// or we exhausted the configured retry timeout.
	RetriesExhausted = 3,
	/// Either the BOLT12 invoice was expired by the time we received it or the
	/// payment expired while retrying.
	PaymentExpired = 4,
	/// We failed to find a route while sending or retrying the payment.
	RouteNotFound = 5,
	/// An unexpected error occurred, generally indicating a problem with the router.
	UnexpectedError = 6,
	/// An invoice was received that required unknown features.
	UnknownRequiredFeatures = 7,
	/// A BOLT12 invoice was not received in a reasonable amount of time.
	InvoiceRequestExpired = 8,
	/// An invoice request for the payment was rejected by the recipient.
	InvoiceRequestRejected = 9,
	/// Failed to create a blinded path back to ourselves.
	BlindedPathCreationFailed = 10,
}
impl PaymentFailureReason {
	/// String value of the enum field names used in the ProtoBuf definition.
	///
	/// The values are not transformed in any way and thus are considered stable
	/// (if the ProtoBuf definition does not change) and safe for programmatic use.
	pub fn as_str_name(&self) -> &'static str {
		match self {
			PaymentFailureReason::Unspecified => "PAYMENT_FAILURE_REASON_UNSPECIFIED",
			PaymentFailureReason::RecipientRejected => "PAYMENT_FAILURE_REASON_RECIPIENT_REJECTED",
			PaymentFailureReason::UserAbandoned => "PAYMENT_FAILURE_REASON_USER_ABANDONED",
			PaymentFailureReason::RetriesExhausted => "PAYMENT_FAILURE_REASON_RETRIES_EXHAUSTED",
			PaymentFailureReason::PaymentExpired => "PAYMENT_FAILURE_REASON_PAYMENT_EXPIRED",
			PaymentFailureReason::RouteNotFound => "PAYMENT_FAILURE_REASON_ROUTE_NOT_FOUND",
			PaymentFailureReason::UnexpectedError => "PAYMENT_FAILURE_REASON_UNEXPECTED_ERROR",
			PaymentFailureReason::UnknownRequiredFeatures => {
				"PAYMENT_FAILURE_REASON_UNKNOWN_REQUIRED_FEATURES"
			},
			PaymentFailureReason::InvoiceRequestExpired => {
				"PAYMENT_FAILURE_REASON_INVOICE_REQUEST_EXPIRED"
			},
			PaymentFailureReason::InvoiceRequestRejected => {
				"PAYMENT_FAILURE_REASON_INVOICE_REQUEST_REJECTED"
			},
			PaymentFailureReason::BlindedPathCreationFailed => {
				"PAYMENT_FAILURE_REASON_BLINDED_PATH_CREATION_FAILED"
			},
		}
	}
	/// Creates an enum from field names used in the ProtoBuf definition.
	pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
		match value {
			"PAYMENT_FAILURE_REASON_UNSPECIFIED" => Some(Self::Unspecified),
			"PAYMENT_FAILURE_REASON_RECIPIENT_REJECTED" => Some(Self::RecipientRejected),
			"PAYMENT_FAILURE_REASON_USER_ABANDONED" => Some(Self::UserAbandoned),
			"PAYMENT_FAILURE_REASON_RETRIES_EXHAUSTED" => Some(Self::RetriesExhausted),
			"PAYMENT_FAILURE_REASON_PAYMENT_EXPIRED" => Some(Self::PaymentExpired),
			"PAYMENT_FAILURE_REASON_ROUTE_NOT_FOUND" => Some(Self::RouteNotFound),
			"PAYMENT_FAILURE_REASON_UNEXPECTED_ERROR" => Some(Self::UnexpectedError),
			"PAYMENT_FAILURE_REASON_UNKNOWN_REQUIRED_FEATURES" => {
				Some(Self::UnknownRequiredFeatures)
			},
			"PAYMENT_FAILURE_REASON_INVOICE_REQUEST_EXPIRED" => Some(Self::InvoiceRequestExpired),
			"PAYMENT_FAILURE_REASON_INVOICE_REQUEST_REJECTED" => Some(Self::InvoiceRequestRejected),
			"PAYMENT_FAILURE_REASON_BLINDED_PATH_CREATION_FAILED" => {
				Some(Self::BlindedPathCreationFailed)
			},
			_ => None,
		}
	}
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum ChannelStateChangeReasonKind {
	Unspecified = 0,
	CounterpartyForceClosed = 1,
	HolderForceClosed = 2,
	LegacyCooperativeClosure = 3,
	CounterpartyInitiatedCooperativeClosure = 4,
	LocallyInitiatedCooperativeClosure = 5,
	CommitmentTxConfirmed = 6,
	FundingTimedOut = 7,
	ProcessingError = 8,
	DisconnectedPeer = 9,
	OutdatedChannelManager = 10,
	CounterpartyCoopClosedUnfundedChannel = 11,
	LocallyCoopClosedUnfundedChannel = 12,
	FundingBatchClosure = 13,
	HtlcsTimedOut = 14,
	PeerFeerateTooLow = 15,
}
impl ChannelStateChangeReasonKind {
	/// String value of the enum field names used in the ProtoBuf definition.
	///
	/// The values are not transformed in any way and thus are considered stable
	/// (if the ProtoBuf definition does not change) and safe for programmatic use.
	pub fn as_str_name(&self) -> &'static str {
		match self {
			ChannelStateChangeReasonKind::Unspecified => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_UNSPECIFIED"
			},
			ChannelStateChangeReasonKind::CounterpartyForceClosed => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_COUNTERPARTY_FORCE_CLOSED"
			},
			ChannelStateChangeReasonKind::HolderForceClosed => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_HOLDER_FORCE_CLOSED"
			},
			ChannelStateChangeReasonKind::LegacyCooperativeClosure => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_LEGACY_COOPERATIVE_CLOSURE"
			},
			ChannelStateChangeReasonKind::CounterpartyInitiatedCooperativeClosure => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_COUNTERPARTY_INITIATED_COOPERATIVE_CLOSURE"
			},
			ChannelStateChangeReasonKind::LocallyInitiatedCooperativeClosure => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_LOCALLY_INITIATED_COOPERATIVE_CLOSURE"
			},
			ChannelStateChangeReasonKind::CommitmentTxConfirmed => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_COMMITMENT_TX_CONFIRMED"
			},
			ChannelStateChangeReasonKind::FundingTimedOut => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_FUNDING_TIMED_OUT"
			},
			ChannelStateChangeReasonKind::ProcessingError => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_PROCESSING_ERROR"
			},
			ChannelStateChangeReasonKind::DisconnectedPeer => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_DISCONNECTED_PEER"
			},
			ChannelStateChangeReasonKind::OutdatedChannelManager => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_OUTDATED_CHANNEL_MANAGER"
			},
			ChannelStateChangeReasonKind::CounterpartyCoopClosedUnfundedChannel => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_COUNTERPARTY_COOP_CLOSED_UNFUNDED_CHANNEL"
			},
			ChannelStateChangeReasonKind::LocallyCoopClosedUnfundedChannel => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_LOCALLY_COOP_CLOSED_UNFUNDED_CHANNEL"
			},
			ChannelStateChangeReasonKind::FundingBatchClosure => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_FUNDING_BATCH_CLOSURE"
			},
			ChannelStateChangeReasonKind::HtlcsTimedOut => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_HTLCS_TIMED_OUT"
			},
			ChannelStateChangeReasonKind::PeerFeerateTooLow => {
				"CHANNEL_STATE_CHANGE_REASON_KIND_PEER_FEERATE_TOO_LOW"
			},
		}
	}
	/// Creates an enum from field names used in the ProtoBuf definition.
	pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
		match value {
			"CHANNEL_STATE_CHANGE_REASON_KIND_UNSPECIFIED" => Some(Self::Unspecified),
			"CHANNEL_STATE_CHANGE_REASON_KIND_COUNTERPARTY_FORCE_CLOSED" => {
				Some(Self::CounterpartyForceClosed)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_HOLDER_FORCE_CLOSED" => Some(Self::HolderForceClosed),
			"CHANNEL_STATE_CHANGE_REASON_KIND_LEGACY_COOPERATIVE_CLOSURE" => {
				Some(Self::LegacyCooperativeClosure)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_COUNTERPARTY_INITIATED_COOPERATIVE_CLOSURE" => {
				Some(Self::CounterpartyInitiatedCooperativeClosure)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_LOCALLY_INITIATED_COOPERATIVE_CLOSURE" => {
				Some(Self::LocallyInitiatedCooperativeClosure)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_COMMITMENT_TX_CONFIRMED" => {
				Some(Self::CommitmentTxConfirmed)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_FUNDING_TIMED_OUT" => Some(Self::FundingTimedOut),
			"CHANNEL_STATE_CHANGE_REASON_KIND_PROCESSING_ERROR" => Some(Self::ProcessingError),
			"CHANNEL_STATE_CHANGE_REASON_KIND_DISCONNECTED_PEER" => Some(Self::DisconnectedPeer),
			"CHANNEL_STATE_CHANGE_REASON_KIND_OUTDATED_CHANNEL_MANAGER" => {
				Some(Self::OutdatedChannelManager)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_COUNTERPARTY_COOP_CLOSED_UNFUNDED_CHANNEL" => {
				Some(Self::CounterpartyCoopClosedUnfundedChannel)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_LOCALLY_COOP_CLOSED_UNFUNDED_CHANNEL" => {
				Some(Self::LocallyCoopClosedUnfundedChannel)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_FUNDING_BATCH_CLOSURE" => {
				Some(Self::FundingBatchClosure)
			},
			"CHANNEL_STATE_CHANGE_REASON_KIND_HTLCS_TIMED_OUT" => Some(Self::HtlcsTimedOut),
			"CHANNEL_STATE_CHANGE_REASON_KIND_PEER_FEERATE_TOO_LOW" => {
				Some(Self::PeerFeerateTooLow)
			},
			_ => None,
		}
	}
}
/// The reason a splice negotiation round failed.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum SpliceFailureReason {
	Unspecified = 0,
	/// The reason was not available.
	Unknown = 1,
	/// The peer disconnected during negotiation. The splice may be re-initiated once the peer
	/// reconnects.
	PeerDisconnected = 2,
	/// The counterparty explicitly aborted the negotiation. Re-initiating with the same parameters
	/// is unlikely to succeed.
	CounterpartyAborted = 3,
	/// An error occurred during interactive transaction negotiation.
	NegotiationError = 4,
	/// The funding contribution was invalid, e.g., due to insufficient balance for the splice
	/// amount. The splice may be re-initiated with adjusted parameters.
	ContributionInvalid = 5,
	/// The negotiation was canceled by this node.
	LocallyCanceled = 6,
	/// The channel is closing, so the negotiation cannot continue.
	ChannelClosing = 7,
	/// The contribution's fee rate was too low to replace the splice's in-flight funding
	/// transaction. The fee bump may be re-initiated once fee rates allow it.
	FeeRateTooLow = 8,
	/// A fee bump could not be initiated, e.g., as a prior splice funding transaction already
	/// confirmed. The channel remains operational.
	CannotInitiateRbf = 9,
}
impl SpliceFailureReason {
	/// String value of the enum field names used in the ProtoBuf definition.
	///
	/// The values are not transformed in any way and thus are considered stable
	/// (if the ProtoBuf definition does not change) and safe for programmatic use.
	pub fn as_str_name(&self) -> &'static str {
		match self {
			SpliceFailureReason::Unspecified => "SPLICE_FAILURE_REASON_UNSPECIFIED",
			SpliceFailureReason::Unknown => "SPLICE_FAILURE_REASON_UNKNOWN",
			SpliceFailureReason::PeerDisconnected => "SPLICE_FAILURE_REASON_PEER_DISCONNECTED",
			SpliceFailureReason::CounterpartyAborted => {
				"SPLICE_FAILURE_REASON_COUNTERPARTY_ABORTED"
			},
			SpliceFailureReason::NegotiationError => "SPLICE_FAILURE_REASON_NEGOTIATION_ERROR",
			SpliceFailureReason::ContributionInvalid => {
				"SPLICE_FAILURE_REASON_CONTRIBUTION_INVALID"
			},
			SpliceFailureReason::LocallyCanceled => "SPLICE_FAILURE_REASON_LOCALLY_CANCELED",
			SpliceFailureReason::ChannelClosing => "SPLICE_FAILURE_REASON_CHANNEL_CLOSING",
			SpliceFailureReason::FeeRateTooLow => "SPLICE_FAILURE_REASON_FEE_RATE_TOO_LOW",
			SpliceFailureReason::CannotInitiateRbf => "SPLICE_FAILURE_REASON_CANNOT_INITIATE_RBF",
		}
	}
	/// Creates an enum from field names used in the ProtoBuf definition.
	pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
		match value {
			"SPLICE_FAILURE_REASON_UNSPECIFIED" => Some(Self::Unspecified),
			"SPLICE_FAILURE_REASON_UNKNOWN" => Some(Self::Unknown),
			"SPLICE_FAILURE_REASON_PEER_DISCONNECTED" => Some(Self::PeerDisconnected),
			"SPLICE_FAILURE_REASON_COUNTERPARTY_ABORTED" => Some(Self::CounterpartyAborted),
			"SPLICE_FAILURE_REASON_NEGOTIATION_ERROR" => Some(Self::NegotiationError),
			"SPLICE_FAILURE_REASON_CONTRIBUTION_INVALID" => Some(Self::ContributionInvalid),
			"SPLICE_FAILURE_REASON_LOCALLY_CANCELED" => Some(Self::LocallyCanceled),
			"SPLICE_FAILURE_REASON_CHANNEL_CLOSING" => Some(Self::ChannelClosing),
			"SPLICE_FAILURE_REASON_FEE_RATE_TOO_LOW" => Some(Self::FeeRateTooLow),
			"SPLICE_FAILURE_REASON_CANNOT_INITIATE_RBF" => Some(Self::CannotInitiateRbf),
			_ => None,
		}
	}
}
