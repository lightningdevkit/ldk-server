// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

use std::time::Duration;

use ldk_server_client::client::EventStream;
use ldk_server_client::error::LdkServerError;
use ldk_server_client::error::LdkServerErrorCode::{
	AuthError, AuthorizationError, InternalError, InternalServerError, InvalidRequestError,
	LightningError,
};
use ldk_server_client::ldk_server_grpc::events::event_envelope::Event;

pub(crate) const EXIT_WAIT_FAILED: i32 = 2;
pub(crate) const EXIT_WAIT_TIMEOUT: i32 = 3;

pub(crate) enum WaitOutcome<T> {
	Matched(T),
	TimedOut,
}

pub(crate) fn subscribe_error(stream_name: &str, err: LdkServerError) -> LdkServerError {
	LdkServerError::new(
		err.error_code,
		format!("Failed to subscribe to {stream_name} (nothing was sent): {}", err.message),
	)
}

pub(crate) fn submit_error(request_name: &str, err: LdkServerError) -> LdkServerError {
	let message = match err.error_code {
		InternalError => format!(
			"{request_name} failed without a clear reply (the daemon may have accepted it; check status before retrying): {}",
			err.message
		),
		InternalServerError => format!(
			"{request_name} returned an internal server error (the daemon may have accepted it; check status before retrying): {}",
			err.message
		),
		InvalidRequestError | AuthError | AuthorizationError | LightningError => format!(
			"{request_name} was rejected by the daemon (nothing was sent): {}",
			err.message
		),
	};
	LdkServerError::new(err.error_code, message)
}

fn stream_error(subject: &str, err: LdkServerError) -> LdkServerError {
	LdkServerError::new(
		err.error_code,
		format!(
			"Event stream failed while waiting for {subject} (the daemon accepted the request; check status before retrying): {}",
			err.message
		),
	)
}

pub(crate) async fn wait_for_event<T>(
	events: &mut EventStream, subject: &str, timeout: Option<Duration>,
	mut matcher: impl FnMut(Event) -> Option<T>,
) -> Result<WaitOutcome<T>, LdkServerError> {
	let deadline = timeout.map(|timeout| tokio::time::Instant::now() + timeout);

	loop {
		let next = events.next_message();
		let message = match deadline {
			Some(deadline) => match tokio::time::timeout_at(deadline, next).await {
				Ok(message) => message,
				Err(_) => return Ok(WaitOutcome::TimedOut),
			},
			None => next.await,
		};

		let envelope = match message {
			Some(Ok(envelope)) => envelope,
			Some(Err(e)) => return Err(stream_error(subject, e)),
			None => {
				return Err(LdkServerError::new(
					InternalError,
					format!(
						"Event stream ended before {subject} resolved (the daemon accepted the request; check status before retrying)"
					),
				))
			},
		};

		if let Some(event) = envelope.event {
			if let Some(matched) = matcher(event) {
				return Ok(WaitOutcome::Matched(matched));
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn subscribe_error_states_nothing_was_sent() {
		let err = subscribe_error(
			"payment events",
			LdkServerError::new(InternalError, "Unexpected HTTP status 404 Not Found"),
		);
		assert_eq!(err.error_code, InternalError);
		assert!(err.message.contains("nothing was sent"));
		assert!(err.message.contains("404"));
	}

	#[test]
	fn submit_error_distinguishes_lost_reply_from_rejection() {
		let lost =
			submit_error("Payment request", LdkServerError::new(InternalError, "connection reset"));
		assert_eq!(lost.error_code, InternalError);
		assert!(lost.message.contains("the daemon may have accepted it"));
		assert!(lost.message.contains("connection reset"));

		let server_err = submit_error(
			"Channel open request",
			LdkServerError::new(InternalServerError, "db error"),
		);
		assert_eq!(server_err.error_code, InternalServerError);
		assert!(server_err.message.contains("the daemon may have accepted it"));

		for code in [InvalidRequestError, AuthError, AuthorizationError, LightningError] {
			let rejected =
				submit_error("Payment request", LdkServerError::new(code.clone(), "bad invoice"));
			assert_eq!(rejected.error_code, code);
			assert!(rejected.message.contains("nothing was sent"));
			assert!(rejected.message.contains("bad invoice"));
		}
	}

	#[test]
	fn stream_error_includes_subject_and_retry_warning() {
		let err = stream_error(
			"payment abc123",
			LdkServerError::new(InternalError, "gRPC stream became unavailable"),
		);
		assert_eq!(err.error_code, InternalError);
		assert!(err.message.contains("payment abc123"));
		assert!(err.message.contains("check status before retrying"));
		assert!(err.message.contains("gRPC stream became unavailable"));
	}
}
