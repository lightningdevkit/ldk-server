// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

#[cfg(genproto)]
extern crate prost_build;

#[cfg(genproto)]
use std::{env, fs, io::Write, path::Path};

#[cfg(genproto)]
const COPYRIGHT_HEADER: &str =
	"// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

";

/// To generate updated proto objects, run `RUSTFLAGS="--cfg genproto" cargo build`
fn main() {
	#[cfg(genproto)]
	generate_protos();
}

#[cfg(genproto)]
fn generate_protos() {
	prost_build::Config::new()
		.bytes(&["."])
		.btree_map(&[
			"api.GetNodeInfoResponse.features",
			"api.DecodeInvoiceResponse.features",
			"api.DecodeOfferResponse.features",
			"types.Channel.channel_type",
			"types.Channel.counterparty_features",
			"types.GraphNodeAnnouncement.features",
		])
		.type_attribute(
			".",
			"#[cfg_attr(feature = \"serde\", derive(serde::Serialize, serde::Deserialize))]",
		)
		.type_attribute(".", "#[cfg_attr(feature = \"serde\", serde(rename_all = \"snake_case\"))]")
		.message_attribute(".", "#[cfg_attr(feature = \"serde\", serde(default))]")
		.message_attribute(
			"types.RouteParametersConfig",
			"#[cfg_attr(feature = \"serde\", serde(deny_unknown_fields))]",
		)
		.field_attribute(
			"types.Bolt11.secret",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_opt_bytes_hex\"))]",
		)
		.field_attribute(
			"types.Bolt12Offer.secret",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_opt_bytes_hex\"))]",
		)
		.field_attribute(
			"types.Bolt12Refund.secret",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_opt_bytes_hex\"))]",
		)
		.field_attribute(
			"types.Payment.direction",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_payment_direction\"))]",
		)
		.field_attribute(
			"types.Payment.status",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_payment_status\"))]",
		)
		.field_attribute(
			"events.PaymentFailed.reason",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_payment_failure_reason\"))]",
		)
		.field_attribute(
			"events.SpliceNegotiationFailed.reason",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_splice_failure_reason\"))]",
		)
		.field_attribute(
			"types.InboundHtlcDetails.state",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_inbound_htlc_state\"))]",
		)
		.field_attribute(
			"types.OutboundHtlcDetails.state",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_outbound_htlc_state\"))]",
		)
		.field_attribute(
			"types.ClaimableAwaitingConfirmations.source",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_balance_source\"))]",
		)
        .field_attribute(
            "api.GetNodeInfoResponse.network",
            "#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_network\"))]",
        )
		.field_attribute(
			"types.DirectedShortChannelId.direction",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_channel_direction\"))]",
		)
		.field_attribute(
			"api.UnifiedSendResponse.payment_result",
			"#[cfg_attr(feature = \"serde\", serde(flatten))]",
		)
		.field_attribute(
			"api.GetForwardedPaymentTrackingModeResponse.mode",
			"#[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::serde_utils::serialize_forwarded_payment_tracking_mode\"))]",
		)
		.compile_protos(
			&[
				"src/proto/api.proto",
				"src/proto/types.proto",
				"src/proto/events.proto",
			],
			&["src/proto/"],
		)
		.expect("protobuf compilation failed");
	let out_dir = env::var("OUT_DIR").unwrap();
	println!("OUT_DIR: {}", &out_dir);
	for file in &["api.rs", "types.rs", "events.rs"] {
		let from_path = Path::new(&out_dir).join(file);
		let content = fs::read(&from_path).unwrap();
		let mut dest = fs::File::create(Path::new("src").join(file)).unwrap();
		dest.write_all(COPYRIGHT_HEADER.as_bytes()).unwrap();
		dest.write_all(&content).unwrap();
	}
}
