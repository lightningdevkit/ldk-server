// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use ldk_server_client::error::{LdkServerError, LdkServerErrorCode};
use serde::Serialize;
use serde_json::Value;

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;
pub const AUTHENTICATION_ERROR: i64 = -32001;
pub const PERMISSION_DENIED: i64 = -32002;
pub const UNSUPPORTED_PROTOCOL_VERSION: i64 = -32022;

#[derive(Debug, PartialEq)]
enum McpErrorKind {
	Protocol,
	ToolExecution,
}

/// Classified error produced by MCP tool handlers. The `code` is reused for JSON-RPC error
/// responses at the envelope level, and for categorising the error text that gets surfaced
/// through a `ToolCallResult` with `isError: true`.
#[derive(Debug)]
pub struct McpError {
	pub code: i64,
	pub message: String,
	kind: McpErrorKind,
}

impl McpError {
	/// Invalid tool arguments. Per the MCP spec these are reported as tool execution errors so
	/// the model can correct its input, not as JSON-RPC protocol errors.
	pub fn invalid_params(message: impl Into<String>) -> Self {
		Self { code: INVALID_PARAMS, message: message.into(), kind: McpErrorKind::ToolExecution }
	}

	pub fn unknown_tool(name: &str) -> Self {
		Self {
			code: INVALID_PARAMS,
			message: format!("Unknown tool: {name}"),
			kind: McpErrorKind::Protocol,
		}
	}

	pub fn internal(message: impl Into<String>) -> Self {
		Self { code: INTERNAL_ERROR, message: message.into(), kind: McpErrorKind::Protocol }
	}

	pub fn is_tool_execution(&self) -> bool {
		self.kind == McpErrorKind::ToolExecution
	}

	pub fn category(&self) -> &'static str {
		match self.code {
			INVALID_PARAMS => "Invalid params",
			INTERNAL_ERROR => "Internal error",
			AUTHENTICATION_ERROR => "Authentication error",
			PERMISSION_DENIED => "Permission denied",
			_ => "Error",
		}
	}
}

impl From<LdkServerError> for McpError {
	fn from(e: LdkServerError) -> Self {
		let code = match e.error_code {
			LdkServerErrorCode::InvalidRequestError => INVALID_PARAMS,
			LdkServerErrorCode::AuthError => AUTHENTICATION_ERROR,
			LdkServerErrorCode::AuthorizationError => PERMISSION_DENIED,
			LdkServerErrorCode::LightningError
			| LdkServerErrorCode::InternalServerError
			| LdkServerErrorCode::InternalError => INTERNAL_ERROR,
		};
		Self { code, message: e.message, kind: McpErrorKind::ToolExecution }
	}
}

#[derive(Debug)]
pub struct JsonRpcRequest {
	pub id: Value,
	pub method: String,
	pub params: Option<Value>,
}

impl JsonRpcRequest {
	pub fn from_value(value: Value) -> Result<Option<Self>, JsonRpcErrorResponse> {
		let Some(message) = value.as_object() else {
			return Err(JsonRpcErrorResponse::new(
				Value::Null,
				INVALID_REQUEST,
				"Invalid Request".to_string(),
			));
		};

		// JSON-RPC notifications must never be answered, even when malformed. A `null` id is
		// treated like an absent one so such messages are ignored rather than rejected.
		let Some(id) = message.get("id").filter(|id| !id.is_null()).cloned() else {
			return Ok(None);
		};
		let valid = message.get("jsonrpc").and_then(Value::as_str) == Some("2.0")
			&& message.get("method").is_some_and(Value::is_string)
			&& message.get("params").is_none_or(Value::is_object)
			&& (id.is_string() || id.is_number());
		if !valid {
			let response_id = if id.is_string() || id.is_number() { id } else { Value::Null };
			return Err(JsonRpcErrorResponse::new(
				response_id,
				INVALID_REQUEST,
				"Invalid Request".to_string(),
			));
		}

		Ok(Some(Self {
			id,
			method: message.get("method").and_then(Value::as_str).unwrap().to_string(),
			params: message.get("params").cloned(),
		}))
	}
}

#[derive(Debug, Serialize)]
pub struct JsonRpcResponse {
	pub jsonrpc: String,
	pub id: Value,
	pub result: Value,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcErrorResponse {
	pub jsonrpc: String,
	pub id: Value,
	pub error: JsonRpcError,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcError {
	pub code: i64,
	pub message: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub data: Option<Value>,
}

impl JsonRpcResponse {
	pub fn new(id: Value, result: Value) -> Self {
		Self { jsonrpc: "2.0".to_string(), id, result }
	}
}

impl JsonRpcErrorResponse {
	pub fn new(id: Value, code: i64, message: String) -> Self {
		Self { jsonrpc: "2.0".to_string(), id, error: JsonRpcError { code, message, data: None } }
	}

	pub fn with_data(id: Value, code: i64, message: String, data: Value) -> Self {
		Self {
			jsonrpc: "2.0".to_string(),
			id,
			error: JsonRpcError { code, message, data: Some(data) },
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn preserves_authentication_and_permission_errors() {
		let auth = McpError::from(LdkServerError::new(LdkServerErrorCode::AuthError, "bad key"));
		let permission = McpError::from(LdkServerError::new(
			LdkServerErrorCode::AuthorizationError,
			"missing scope",
		));
		assert_eq!(auth.code, AUTHENTICATION_ERROR);
		assert_eq!(auth.category(), "Authentication error");
		assert_eq!(permission.code, PERMISSION_DENIED);
		assert_eq!(permission.category(), "Permission denied");
		assert_eq!(permission.message, "missing scope");
	}
}
