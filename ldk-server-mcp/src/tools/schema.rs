// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use serde_json::{json, Value};

// Shared fragment: `Bolt11InvoiceDescription` oneof mirrors the prost-generated shape,
// i.e. {"kind": {"direct": "..."}} or {"kind": {"hash": "..."}}.
fn bolt11_invoice_description_schema() -> Value {
	json!({
		"type": "object",
		"description": "Invoice description (mutually exclusive direct text or SHA-256 hash of a longer description)",
		"additionalProperties": false,
		"properties": {
			"kind": {
				"oneOf": [
					{
						"type": "object",
						"additionalProperties": false,
						"properties": {
							"direct": {
								"type": "string",
								"description": "The description text to include directly in the invoice"
							}
						},
						"required": ["direct"]
					},
					{
						"type": "object",
						"additionalProperties": false,
						"properties": {
							"hash": {
								"type": "string",
								"description": "SHA-256 hash of the description, hex-encoded"
							}
						},
						"required": ["hash"]
					}
				]
			}
		}
	})
}

// Shared fragment: `RouteParametersConfig` mirrors the proto shape.
fn route_parameters_config_schema() -> Value {
	json!({
		"type": "object",
		"description": "Routing and pathfinding constraints",
		"additionalProperties": false,
		"properties": {
			"max_total_routing_fee_msat": {
				"type": "integer",
				"description": "Maximum total routing fee in millisatoshis. Defaults to 1% of the payment amount + 50 sats"
			},
			"max_total_cltv_expiry_delta": {
				"type": "integer",
				"description": "Maximum total CLTV delta for the route (default: 1008)"
			},
			"max_path_count": {
				"type": "integer",
				"description": "Maximum number of paths for MPP payments (default: 10)"
			},
			"max_channel_saturation_power_of_half": {
				"type": "integer",
				"description": "Maximum channel capacity share as power of 1/2 (default: 2)"
			}
		}
	})
}

// Shared fragment: `ChannelConfig` mirrors the proto shape.
fn channel_config_schema() -> Value {
	json!({
		"type": "object",
		"description": "Forwarding fee, CLTV delta, and dust-HTLC configuration for the channel",
		"additionalProperties": false,
		"properties": {
			"forwarding_fee_proportional_millionths": {
				"type": "integer",
				"description": "Fee in millionths of a satoshi charged per satoshi forwarded"
			},
			"forwarding_fee_base_msat": {
				"type": "integer",
				"description": "Base fee in millisatoshis for forwarded payments"
			},
			"cltv_expiry_delta": {
				"type": "integer",
				"description": "CLTV delta between incoming and outbound HTLCs"
			},
			"force_close_avoidance_max_fee_satoshis": {
				"type": "integer",
				"description": "The maximum additional fee we are willing to pay to avoid waiting for the counterparty's to_self_delay to reclaim funds"
			},
			"accept_underpaying_htlcs": {
				"type": "boolean",
				"description": "If set, allows the channel counterparty to skim an additional fee off inbound HTLCs"
			},
			"max_dust_htlc_exposure": {
				"type": "object",
				"description": "Cap on total dust HTLC exposure. Provide exactly one variant.",
				"oneOf": [
					{
						"type": "object",
						"additionalProperties": false,
						"properties": {
							"fixed_limit_msat": {
								"type": "integer",
								"description": "Fixed exposure limit in millisatoshis"
							}
						},
						"required": ["fixed_limit_msat"]
					},
					{
						"type": "object",
						"additionalProperties": false,
						"properties": {
							"fee_rate_multiplier": {
								"type": "integer",
								"description": "Multiplier on the on-chain sweep feerate"
							}
						},
						"required": ["fee_rate_multiplier"]
					}
				]
			}
		}
	})
}

fn page_token_schema() -> Value {
	json!({
		"type": "string",
		"description": "Opaque pagination token from a previous response"
	})
}

pub fn create_macaroon_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"name": {"type": "string", "minLength": 1, "maxLength": 64, "pattern": "^[A-Za-z0-9_-]+$"},
			"permissions": {"type": "array", "minItems": 1, "items": {
				"type": "string", "enum": ldk_server_client::ldk_server_grpc::permissions::ALL_PERMISSIONS
			}, "description": "Permissions to grant. Use admin by itself for unrestricted access."}
		},
		"required": ["name", "permissions"]
	})
}

pub fn list_macaroons_schema() -> Value {
	json!({"type": "object", "additionalProperties": false, "properties": {}, "required": []})
}

pub fn revoke_macaroon_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {"id": {"type": "string", "pattern": "^[0-9a-fA-F]{32}$"}},
		"required": ["id"]
	})
}

pub fn get_permissions_schema() -> Value {
	json!({"type": "object", "additionalProperties": false, "properties": {}, "required": []})
}

pub fn get_node_info_schema() -> Value {
	json!({ "type": "object", "additionalProperties": false, "properties": {}, "required": [] })
}

pub fn get_balances_schema() -> Value {
	json!({ "type": "object", "additionalProperties": false, "properties": {}, "required": [] })
}

pub fn onchain_receive_schema() -> Value {
	json!({ "type": "object", "additionalProperties": false, "properties": {}, "required": [] })
}

pub fn onchain_send_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"address": {
				"type": "string",
				"description": "The Bitcoin address to send coins to"
			},
			"amount_sats": {
				"oneOf": [
					{"type": "integer"},
					{"type": "string", "const": "all"}
				],
				"description": "The amount in satoshis to send, or 'all' to use all available on-chain funds. Respects on-chain reserve for anchor channels"
			},
			"fee_rate_sat_per_vb": {
				"type": "integer",
				"description": "Fee rate in satoshis per virtual byte. If not set, a reasonable estimate will be used"
			}
		},
		"required": ["address", "amount_sats"]
	})
}

/// Replace an eligible on-chain payment using RBF.
pub fn onchain_bump_fee_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"payment_id": {
				"type": "string",
				"pattern": "^[0-9a-fA-F]{64}$",
				"description": "Payment ID from list_payments: 32 bytes encoded as hex, not the transaction ID"
			},
			"fee_rate_sat_per_vb": {
				"type": "integer",
				"minimum": 1,
				"description": "Absolute fee rate in sat/vB, not an increment. Must meet the RBF minimum. If omitted, LDK Node selects the rate"
			}
		},
		"required": ["payment_id"]
	})
}

pub fn bolt11_receive_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"amount_msat": {
				"type": "integer",
				"description": "Amount in millisatoshis to request. If unset, a variable-amount invoice is returned"
			},
			"description": bolt11_invoice_description_schema(),
			"expiry_secs": {
				"type": "integer",
				"description": "Invoice expiry time in seconds (defaults to 86400 if omitted or 0)"
			}
		},
		"required": []
	})
}

pub fn bolt11_receive_for_hash_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"amount_msat": {
				"type": "integer",
				"description": "Amount in millisatoshis to request. If unset, a variable-amount invoice is returned"
			},
			"description": bolt11_invoice_description_schema(),
			"expiry_secs": {
				"type": "integer",
				"description": "Invoice expiry time in seconds (defaults to 86400 if omitted or 0)"
			},
			"payment_hash": {
				"type": "string",
				"description": "The hex-encoded 32-byte payment hash to use for the invoice"
			},
			"min_final_cltv_expiry_delta": {
				"type": "integer",
				"minimum": 0,
				"maximum": 65535,
				"description": "Minimum number of blocks the final HTLC must leave until it expires, giving that much more time to obtain the preimage. Requires amount_msat"
			}
		},
		"required": ["payment_hash"]
	})
}

pub fn bolt11_claim_for_id_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"payment_id": {
				"type": "string",
				"description": "The hex-encoded 32-byte payment ID from PaymentClaimable. Validate the event's claimable_amount_msat before claiming"
			},
			"preimage": {
				"type": "string",
				"description": "The hex-encoded 32-byte payment preimage"
			}
		},
		"required": ["payment_id", "preimage"]
	})
}

pub fn bolt11_fail_for_id_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"payment_id": {
				"type": "string",
				"description": "The hex-encoded 32-byte payment ID from PaymentClaimable"
			}
		},
		"required": ["payment_id"]
	})
}

pub fn bolt11_receive_via_jit_channel_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"amount_msat": {
				"type": "integer",
				"description": "The amount in millisatoshis to request"
			},
			"description": bolt11_invoice_description_schema(),
			"expiry_secs": {
				"type": "integer",
				"description": "Invoice expiry time in seconds (defaults to 86400 if omitted or 0)"
			}
		},
		"required": ["amount_msat"]
	})
}

pub fn bolt11_receive_variable_amount_via_jit_channel_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"description": bolt11_invoice_description_schema(),
			"expiry_secs": {
				"type": "integer",
				"description": "Invoice expiry time in seconds (defaults to 86400 if omitted or 0)"
			}
		},
		"required": []
	})
}

pub fn bolt11_receive_via_jit_channel_for_hash_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"amount_msat": {
				"type": "integer",
				"description": "The amount in millisatoshis to request"
			},
			"description": bolt11_invoice_description_schema(),
			"expiry_secs": {
				"type": "integer",
				"description": "Invoice expiry time in seconds (defaults to 86400 if omitted or 0)"
			},
			"payment_hash": {
				"type": "string",
				"description": "The hex-encoded 32-byte payment hash to use for the invoice"
			}
		},
		"required": ["amount_msat", "payment_hash"]
	})
}

pub fn bolt11_receive_variable_amount_via_jit_channel_for_hash_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"description": bolt11_invoice_description_schema(),
			"expiry_secs": {
				"type": "integer",
				"description": "Invoice expiry time in seconds (defaults to 86400 if omitted or 0)"
			},
			"payment_hash": {
				"type": "string",
				"description": "The hex-encoded 32-byte payment hash to use for the invoice"
			}
		},
		"required": ["payment_hash"]
	})
}

pub fn bolt11_send_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"invoice": {
				"type": "string",
				"description": "A BOLT11 invoice string to pay"
			},
			"amount_msat": {
				"type": "integer",
				"description": "Amount in millisatoshis. Required when paying a zero-amount invoice"
			},
			"route_parameters": route_parameters_config_schema()
		},
		"required": ["invoice"]
	})
}

pub fn bolt11_send_probes_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"invoice": {
				"type": "string",
				"description": "A BOLT11 invoice to probe routes for"
			},
			"amount_msat": {
				"type": "integer",
				"description": "Optional amount in millisatoshis to probe with; set this for a variable-amount invoice"
			},
			"route_parameters": route_parameters_config_schema()
		},
		"required": ["invoice"]
	})
}

pub fn bolt11_send_underpaying_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"invoice": {
				"type": "string",
				"description": "The fixed-amount BOLT11 invoice that all payers use"
			},
			"amount_msat": {
				"type": "integer",
				"description": "Amount in millisatoshis from this payer. Must be less than the invoice amount"
			},
			"route_parameters": route_parameters_config_schema()
		},
		"required": ["invoice", "amount_msat"]
	})
}

pub fn bolt12_receive_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"description": {
				"type": "string",
				"description": "Description to attach to the offer"
			},
			"amount_msat": {
				"type": "integer",
				"description": "Amount in millisatoshis to request per item. If unset, a variable-amount offer is returned"
			},
			"expiry_secs": {
				"type": "integer",
				"description": "Offer expiry time in seconds. If unset, the offer never expires"
			},
			"quantity": {
				"type": "integer",
				"description": "Maximum number of items a payer may request in a single payment. Does not limit how many times the offer can be paid. Can only be set for fixed-amount offers"
			}
		}
	})
}

pub fn bolt12_send_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"offer": {
				"type": "string",
				"description": "A BOLT12 offer string to pay"
			},
			"amount_msat": {
				"type": "integer",
				"description": "Amount in millisatoshis. Required when paying a zero-amount offer"
			},
			"quantity": {
				"type": "integer",
				"description": "Number of items requested"
			},
			"payer_note": {
				"type": "string",
				"description": "Note to include for the payee. Reflected back in the invoice"
			},
			"route_parameters": route_parameters_config_schema()
		},
		"required": ["offer"]
	})
}

pub fn bolt12_send_refund_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"amount_msat": {
				"type": "integer",
				"description": "Amount in millisatoshis to refund"
			},
			"expiry_secs": {
				"type": "integer",
				"description": "Refund expiry time in seconds (defaults to 86400 if omitted or 0)"
			},
			"quantity": {
				"type": "integer",
				"description": "Number of items being refunded"
			},
			"payer_note": {
				"type": "string",
				"description": "Note to include for the refund recipient"
			},
			"route_parameters": route_parameters_config_schema()
		},
		"required": ["amount_msat"]
	})
}

pub fn bolt12_receive_refund_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"refund": {
				"type": "string",
				"description": "A BOLT12 refund from the node that will send the payment"
			}
		},
		"required": ["refund"]
	})
}

pub fn bolt12_create_payer_proof_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"payment_id": {
				"type": "string",
				"description": "The hex-encoded payment id from PaymentSuccessful"
			},
			"payment_preimage": {
				"type": "string",
				"description": "The hex-encoded 32-byte payment preimage from PaymentSuccessful"
			},
			"invoice": {
				"type": "string",
				"description": "The hex-encoded BOLT 12 invoice from PaymentSuccessful"
			},
			"options": {
				"type": "object",
				"description": "Controls which optional invoice fields the proof discloses",
				"additionalProperties": false,
				"properties": {
					"note": {
						"type": "string",
						"description": "Optional note to attach to the payer proof"
					},
					"include_offer_description": {
						"type": "boolean",
						"description": "Disclose the offer description"
					},
					"include_offer_issuer": {
						"type": "boolean",
						"description": "Disclose the offer issuer"
					},
					"include_invoice_amount": {
						"type": "boolean",
						"description": "Disclose the invoice amount"
					},
					"include_invoice_created_at": {
						"type": "boolean",
						"description": "Disclose the invoice creation timestamp"
					},
					"extra_tlv_types": {
						"type": "array",
						"items": { "type": "integer" },
						"description": "Additional TLV types to disclose"
					}
				}
			}
		},
		"required": ["payment_id", "payment_preimage", "invoice"]
	})
}

pub fn spontaneous_send_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"amount_msat": {
				"type": "integer",
				"description": "The amount in millisatoshis to send"
			},
			"node_id": {
				"type": "string",
				"description": "The hex-encoded public key of the destination node"
			},
			"custom_tlvs": {
				"type": "array",
				"description": "Custom TLV records included in the payment",
				"items": {
					"type": "object",
					"additionalProperties": false,
					"properties": {
						"type_num": {"type": "integer"},
						"value": {"type": "array", "items": {"type": "integer", "minimum": 0, "maximum": 255}}
					},
					"required": ["type_num", "value"]
				}
			},
			"route_parameters": route_parameters_config_schema(),
			"preimage": {
				"type": "string",
				"description": "The hex-encoded 32-byte payment preimage"
			}
		},
		"required": ["amount_msat", "node_id"]
	})
}

pub fn spontaneous_send_probes_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"amount_msat": {
				"type": "integer",
				"description": "The amount in millisatoshis to probe with"
			},
			"node_id": {
				"type": "string",
				"description": "The hex-encoded public key of the destination node"
			}
		},
		"required": ["amount_msat", "node_id"]
	})
}

pub fn unified_send_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"uri": {
				"type": "string",
				"description": "A BIP 21 URI or BIP 353 Human-Readable Name to pay"
			},
			"amount_msat": {
				"type": "integer",
				"description": "The amount in millisatoshis to send. Required for zero-amount or variable-amount URIs"
			},
			"route_parameters": route_parameters_config_schema()
		},
		"required": ["uri"]
	})
}

pub fn open_channel_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"node_pubkey": {
				"type": "string",
				"description": "The hex-encoded public key of the node to open a channel with"
			},
			"address": {
				"type": "string",
				"description": "Address of the remote peer (IPv4:port, IPv6:port, OnionV3:port, or hostname:port)"
			},
			"channel_amount_sats": {
				"oneOf": [
					{"type": "integer"},
					{"type": "string", "const": "all"}
				],
				"description": "The amount in satoshis to commit to the channel, or 'all' to use all available on-chain funds"
			},
			"push_to_counterparty_msat": {
				"type": "integer",
				"description": "Amount in millisatoshis to push to the remote side"
			},
			"announce_channel": {
				"type": "boolean",
				"description": "Whether the channel should be public (default: false)"
			},
			"disable_counterparty_reserve": {
				"type": "boolean",
				"description": "Allow the counterparty to spend all its channel balance. Cannot be set together with announce_channel"
			},
			"fee_rate_sat_per_vb": {
				"type": "integer",
				"minimum": 1,
				"description": "Fee rate in satoshis per virtual byte for the funding transaction. If omitted, a fee rate estimate is used"
			},
			"channel_config": channel_config_schema()
		},
		"required": ["node_pubkey", "address", "channel_amount_sats"]
	})
}

pub fn splice_in_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"user_channel_id": {
				"type": "string",
				"description": "The local user_channel_id of the channel"
			},
			"counterparty_node_id": {
				"type": "string",
				"description": "The hex-encoded public key of the channel's counterparty node"
			},
			"splice_amount_sats": {
				"oneOf": [
					{"type": "integer"},
					{"type": "string", "const": "all"}
				],
				"description": "The amount in satoshis to splice into the channel, or 'all' to use all available on-chain funds"
			},
			"min_fee_rate_sat_per_vb": {
				"type": "integer",
				"minimum": 1,
				"description": "Minimum fee rate in satoshis per virtual byte for our contribution to the splice transaction. If omitted, a fee rate estimate is used"
			}
		},
		"required": ["user_channel_id", "counterparty_node_id", "splice_amount_sats"]
	})
}

pub fn splice_out_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"user_channel_id": {
				"type": "string",
				"description": "The local user_channel_id of the channel"
			},
			"counterparty_node_id": {
				"type": "string",
				"description": "The hex-encoded public key of the channel's counterparty node"
			},
			"splice_amount_sats": {
				"oneOf": [
					{"type": "integer"},
					{"type": "string", "const": "all"}
				],
				"description": "The amount in satoshis to splice out of the channel, or 'all' to splice out the maximum available channel balance"
			},
			"address": {
				"type": "string",
				"description": "Bitcoin address for the spliced-out funds. If not set, uses the node's on-chain wallet"
			},
			"min_fee_rate_sat_per_vb": {
				"type": "integer",
				"minimum": 1,
				"description": "Minimum fee rate in satoshis per virtual byte for our contribution to the splice transaction. If omitted, a fee rate estimate is used"
			}
		},
		"required": ["user_channel_id", "counterparty_node_id", "splice_amount_sats"]
	})
}

/// Only pending splices can be fee-bumped at the pinned LDK Node revision.
pub fn bump_channel_funding_fee_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"user_channel_id": {
				"type": "string",
				"description": "The local user channel ID as a decimal u128 string"
			},
			"counterparty_node_id": {
				"type": "string",
				"description": "The hex-encoded public key of the channel's peer"
			},
			"min_fee_rate_sat_per_vb": {
				"type": "integer",
				"minimum": 1,
				"description": "Minimum fee rate in satoshis per virtual byte for the replacement transaction. If omitted, a fee rate estimate is used"
			}
		},
		"required": ["user_channel_id", "counterparty_node_id"]
	})
}

pub fn close_channel_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"user_channel_id": {
				"type": "string",
				"description": "The local user_channel_id of the channel"
			},
			"counterparty_node_id": {
				"type": "string",
				"description": "The hex-encoded public key of the node to close the channel with"
			}
		},
		"required": ["user_channel_id", "counterparty_node_id"]
	})
}

pub fn force_close_channel_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"user_channel_id": {
				"type": "string",
				"description": "The local user_channel_id of the channel"
			},
			"counterparty_node_id": {
				"type": "string",
				"description": "The hex-encoded public key of the node to close the channel with"
			},
			"force_close_reason": {
				"type": "string",
				"description": "The reason for force-closing the channel"
			}
		},
		"required": ["user_channel_id", "counterparty_node_id"]
	})
}

pub fn list_channels_schema() -> Value {
	json!({ "type": "object", "additionalProperties": false, "properties": {}, "required": [] })
}

pub fn update_channel_config_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"user_channel_id": {
				"type": "string",
				"description": "The local user_channel_id of the channel"
			},
			"counterparty_node_id": {
				"type": "string",
				"description": "The hex-encoded public key of the counterparty node"
			},
			"channel_config": channel_config_schema()
		},
		"required": ["user_channel_id", "counterparty_node_id"]
	})
}

pub fn list_payments_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"page_token": page_token_schema()
		},
		"required": []
	})
}

pub fn get_payment_details_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"payment_id": {
				"type": "string",
				"description": "The payment ID in hex-encoded form"
			}
		},
		"required": ["payment_id"]
	})
}

pub fn get_forwarded_payment_details_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"forwarded_payment_id": {
				"type": "string",
				"description": "The 32-byte identifier in hex-encoded form"
			}
		},
		"required": ["forwarded_payment_id"]
	})
}

pub fn get_forwarded_payment_tracking_mode_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {},
		"required": []
	})
}

pub fn get_channel_forwarding_stats_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"channel_id": {
				"type": "string",
				"description": "The 32-byte identifier in hex-encoded form"
			}
		},
		"required": ["channel_id"]
	})
}

pub fn list_channel_forwarding_stats_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"page_token": page_token_schema()
		},
		"required": []
	})
}

pub fn list_channel_pair_forwarding_stats_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"page_token": page_token_schema()
		},
		"required": []
	})
}

pub fn list_forwarded_payments_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"page_token": page_token_schema()
		},
		"required": []
	})
}

pub fn connect_peer_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"node_pubkey": {
				"type": "string",
				"description": "The hex-encoded public key of the node to connect to"
			},
			"address": {
				"type": "string",
				"description": "Address of the remote peer (IPv4:port, IPv6:port, OnionV3:port, or hostname:port)"
			},
			"persist": {
				"type": "boolean",
				"description": "Whether to persist the connection for automatic reconnection on restart (default: false)"
			}
		},
		"required": ["node_pubkey", "address"]
	})
}

pub fn disconnect_peer_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"node_pubkey": {
				"type": "string",
				"description": "The hex-encoded public key of the node to disconnect from"
			}
		},
		"required": ["node_pubkey"]
	})
}

pub fn list_peers_schema() -> Value {
	json!({ "type": "object", "additionalProperties": false, "properties": {}, "required": [] })
}

pub fn decode_invoice_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"invoice": {
				"type": "string",
				"description": "The BOLT11 invoice string to decode"
			}
		},
		"required": ["invoice"]
	})
}

pub fn decode_offer_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"offer": {
				"type": "string",
				"description": "The BOLT12 offer string to decode"
			}
		},
		"required": ["offer"]
	})
}

pub fn sign_message_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"message": {
				"type": "string",
				"description": "The message to sign (will be sent as UTF-8 bytes)"
			}
		},
		"required": ["message"]
	})
}

pub fn verify_signature_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"message": {
				"type": "string",
				"description": "The message that was signed (sent as UTF-8 bytes)"
			},
			"signature": {
				"type": "string",
				"description": "The zbase32-encoded signature to verify"
			},
			"public_key": {
				"type": "string",
				"description": "The hex-encoded public key of the signer"
			}
		},
		"required": ["message", "signature", "public_key"]
	})
}

pub fn export_pathfinding_scores_schema() -> Value {
	json!({ "type": "object", "additionalProperties": false, "properties": {}, "required": [] })
}

pub fn graph_list_channels_schema() -> Value {
	json!({ "type": "object", "additionalProperties": false, "properties": {}, "required": [] })
}

pub fn graph_get_channel_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"short_channel_id": {
				"type": "integer",
				"description": "The short channel ID to look up"
			}
		},
		"required": ["short_channel_id"]
	})
}

pub fn graph_list_nodes_schema() -> Value {
	json!({ "type": "object", "additionalProperties": false, "properties": {}, "required": [] })
}

pub fn graph_get_node_schema() -> Value {
	json!({
		"type": "object",
		"additionalProperties": false,
		"properties": {
			"node_id": {
				"type": "string",
				"description": "The hex-encoded node ID to look up"
			}
		},
		"required": ["node_id"]
	})
}
