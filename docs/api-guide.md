# API Guide

LDK Server exposes a gRPC API over HTTP/2 with TLS. This guide covers transport, authentication,
and provides an index of all available RPCs. For field-level details on each request and response,
refer to the proto definitions, which are the canonical reference and include links to the
underlying LDK Node documentation.

## Transport

- **Protocol:** gRPC over HTTP/2 with TLS (self-signed by default)
- **Default address:** `127.0.0.1:3536`
- **Content-Type:** `application/grpc+proto`
- **Service name:** `api.LightningNode`
- **Full RPC path format:** `/api.LightningNode/<MethodName>`

## Authentication

Each request needs a hex-encoded v2 macaroon in the `macaroon` header:

```text
macaroon: <hex-encoded-request-macaroon>
```

Keep your original macaroon private. The client uses it to make a token for each request,
as described below. All requests use TLS.

You can add caveats to make a restricted copy of your macaroon without contacting the server.
A caveat limits its permissions, allowed methods, or expiry time. Added caveats can only reduce
access. See [Restrictions](#restrictions) for examples.

### Request binding

The Rust client, CLI, and MCP handle request binding automatically. They keep your macaroon
private and send a copy tied to the request's method, body, and time.

Custom clients must add one final caveat:

```text
request = <unix-seconds> <RpcMethod> <body-sha256>
```

Use Unix time in seconds, a method name such as `OnchainSend`, and the lowercase SHA-256 hash
of the exact gRPC body, including its five-byte frame header. Rust clients can use
`macaroon::bind_macaroon_to_request`.

Client and server clocks must be within 60 seconds. The token cannot authorize a different
request, but the same request can still be replayed while the token is valid.

See [Request proof format](request-binding.md) for exact encoding rules and an example.

### Restrictions

A caveat is a condition that limits what a macaroon can do. All caveats must pass:

| Caveat | Meaning |
|--------|---------|
| `permissions = node:read,payments:read` | Allow only these permissions |
| `method = GetNodeInfo` | Allow this RPC method and `GetPermissions` |
| `time-before = 1800000000` | Expire at this Unix time in seconds |

Added caveats can only reduce access. They cannot restore permissions or extend the expiry time.
`GetPermissions` ignores method restrictions, but still requires a valid, unexpired macaroon.

Derive a restricted copy without contacting the server:

```bash
ldk-server-cli derive-macaroon "$MACAROON" \
  --caveat 'permissions = node:read' \
  --caveat 'method = GetNodeInfo' \
  --caveat "time-before = $EXPIRY_UNIX_SECONDS"
```

The command prints a hex token. Rust clients can use `macaroon::derive_macaroon`.
Give the copy to the application and keep the original private.

### Create and revoke tokens

Use `CreateMacaroon` to give each client a token you can revoke separately. New tokens keep
all the caller's restrictions. Revoking the caller's token does not revoke these new tokens.

Copies made with `derive-macaroon` share the original token's ID. Revoking that ID blocks
all those copies. The server cannot list copies made locally.

Revocation and expiry block new requests. They also end existing event streams: the server
closes the stream with `UNAUTHENTICATED` ("Macaroon revoked") or `PERMISSION_DENIED`
("Macaroon expired") and does not send later events. Reconnecting requires a valid token.

See [Macaroon Management](#macaroon-management) for the RPCs and
[Operations](operations.md#macaroons) for storage and recovery.

### Macaroon Permissions

Choose the permissions each client needs, or use `admin` by itself for full access.
The CLI also has `readonly`, `invoice`, and `admin` presets.
RPCs with no permission mapping return `UNIMPLEMENTED`, even for admin tokens.

| Permission | Access |
| ---------- | ------ |
| `node:read` | Node information, balances, and pathfinding scores |
| `onchain:receive` | Create on-chain receive addresses |
| `onchain:send` | Send on-chain funds or bump an on-chain payment fee |
| `invoices:create` | Create BOLT11/BOLT12 invoices and incoming refund requests |
| `payments:read` | Read payments, forwarded payments, and forwarding statistics |
| `payments:claim` | Claim or fail held BOLT11 payments |
| `payments:send` | Send BOLT11, BOLT12, spontaneous and unified payments and probes; splice out |
| `channels:read` | List channels |
| `channels:manage` | Open, configure, cooperatively close, splice funds into channels, or bump pending splice fees. Opening a channel can push funds to the counterparty, so this permission can move funds out of the node |
| `channels:force_close` | Force-close channels |
| `peers:read` | List peers |
| `peers:manage` | Connect or disconnect peers |
| `messages:sign` | Sign messages and create BOLT12 payer proofs |
| `messages:verify` | Verify message signatures |
| `graph:read` | Read network graph data |
| `utilities:read` | Decode invoices and offers |
| `events:read` | Subscribe to the event streams |
| `macaroons:manage` | Create, list, and revoke macaroons within your permissions |

MCP provides token management through `create_macaroon`, `list_macaroons`, `revoke_macaroon`,
and `get_permissions`.

## TLS

The server auto-generates a self-signed ECDSA P-256 certificate on first startup, stored at
`<storage_dir>/tls.crt`. Clients must pin this certificate (not rely on system trust roots)
since it is self-signed.

For the Rust client library, pass the PEM contents to `LdkServerClient::new()`. For other
languages, configure your gRPC channel to trust the server's certificate file.

## Proto Definitions

The canonical API definitions live in `ldk-server-grpc/src/proto/`:

| File           | Contents                                            |
|----------------|-----------------------------------------------------|
| `api.proto`    | All RPC request/response messages and documentation |
| `types.proto`  | Shared types (Payment, Channel, Peer, etc.)         |
| `events.proto` | Event envelope and event types for streaming        |

### Generating Client Stubs

Any standard `protoc` toolchain can generate clients from these proto files. The proto directory
path is `ldk-server-grpc/src/proto/`. Generate bindings from the revision you deploy.
Protobuf decoders skip unknown fields, so an RPC can succeed even if the daemon ignores
a request option. The `ldk-server-client` crate provides an async client for Rust.

## Error Model

Errors are returned as standard gRPC status codes:

| gRPC Code                 | Meaning                                                          |
|---------------------------|------------------------------------------------------------------|
| `INVALID_ARGUMENT` (3)    | Malformed request or invalid parameters                          |
| `PERMISSION_DENIED` (7)   | Missing permission or a caveat that does not pass                    |
| `FAILED_PRECONDITION` (9) | Lightning operation error (e.g., insufficient balance, no route) |
| `INTERNAL` (13)           | Server-side bug                                                  |
| `UNAUTHENTICATED` (16)    | Missing, invalid, or revoked macaroon                               |

The `grpc-message` trailer contains a human-readable error description.

## Endpoint Reference

All RPCs are unary (single request, single response) unless noted otherwise.

### Node Information

| RPC           | Description                                                                                          |
|---------------|------------------------------------------------------------------------------------------------------|
| `GetNodeInfo` | Node ID, best block, sync timestamps, listening/announcement addresses, alias, URIs, server version  |
| `GetBalances` | On-chain, Lightning channel, and claimable balance breakdown                                         |

### On-Chain

| RPC              | Description                                                          |
|------------------|----------------------------------------------------------------------|
| `OnchainReceive` | Generate a new on-chain funding address                              |
| `OnchainSend`    | Send to a Bitcoin address (with optional fee rate and send-all mode) |
| `OnchainBumpFee` | Raise the fee of an unconfirmed outbound on-chain payment using RBF  |

`OnchainBumpFee` replaces a payment's transaction while preserving its payment ID and recipient
amount. Use the `payment_id` from `ListPayments`. The optional `fee_rate_sat_per_vb` sets the new
total fee rate in sat/vB; omit it to use an automatic rate. The response contains the replacement
`txid`. Confirmed, inbound, Lightning, and channel funding payments are not eligible.

### BOLT11 Payments

| RPC                     | Description                                                       |
|-------------------------|-------------------------------------------------------------------|
| `Bolt11Receive`         | Create an invoice (fixed or variable amount) with automatic claim |
| `Bolt11Send`            | Pay a BOLT11 invoice (with optional routing config)               |
| `Bolt11SendProbes`      | Send preflight probes for a BOLT11 invoice                        |
| `Bolt11SendUnderpaying` | Send part of the amount for a fixed-amount BOLT11 invoice         |

Preflight probes send temporary HTLCs along the paths of the route that would be used to pay and
update the scorer. They do not make a payment, but can temporarily lock channel liquidity. Probing
is useful only if the probes have time to settle before the actual payment; otherwise, they may tie
up liquidity the payment needs. For variable-amount invoices, provide `amount_msat` to probe using
the intended amount.

> [!NOTE]
> `Bolt11SendUnderpaying` sends one part of a multi-part payment (MPP) for a fixed-amount
> BOLT11 invoice. Other nodes must send compatible partial payments for the same invoice
> until the combined amount equals the invoice amount. Without those payments, the
> receiver holds the incomplete MPP payment and eventually fails it.

### BOLT11 Hodl Invoices

These RPCs support a manual claim/fail workflow for held payments. See
[Hodl Invoice Lifecycle](#hodl-invoice-lifecycle) below.

| RPC                    | Description                                                        |
|------------------------|--------------------------------------------------------------------|
| `Bolt11ReceiveForHash` | Create an invoice for a given payment hash (manual claim required) |
| `Bolt11ClaimForId`      | Claim a held payment by its payment ID and preimage                |
| `Bolt11FailForId`       | Reject a held payment by its payment ID                            |

### BOLT11 JIT Channels (LSPS2)

Requires at least one `[[liquidity.lsps_client]]` entry for an LSPS2-capable LSP. The LSP opens
a channel just-in-time when the invoice is paid. To cap the opening fee, configure
`liquidity.lsps2_max_total_lsp_fee_limit_msat` on the daemon before issuing the invoice.
The daemon applies this policy to all four RPCs.

| RPC                                        | Description                                               |
|--------------------------------------------|-----------------------------------------------------------|
| `Bolt11ReceiveViaJitChannel`               | Create a fixed-amount invoice with JIT channel opening    |
| `Bolt11ReceiveVariableAmountViaJitChannel` | Create a variable-amount invoice with JIT channel opening |
| `Bolt11ReceiveViaJitChannelForHash`        | Create a fixed-amount invoice with JIT channel opening for a given payment hash (manual claim required) |
| `Bolt11ReceiveVariableAmountViaJitChannelForHash` | Create a variable-amount invoice with JIT channel opening for a given payment hash (manual claim required) |

### BOLT12 Offers and Refunds

| RPC                      | Description                                                             |
|--------------------------|-------------------------------------------------------------------------|
| `Bolt12Receive`          | Create a BOLT12 offer (fixed or variable amount)                        |
| `Bolt12Send`             | Pay a BOLT12 offer (with optional quantity, payer note, routing config) |
| `Bolt12SendRefund`       | Create a BOLT12 refund that this node will pay                          |
| `Bolt12ReceiveRefund`    | Request an incoming payment for a BOLT12 refund                         |
| `Bolt12CreatePayerProof` | Create a BOLT 12 payer proof from a successful payment                  |

`Bolt12Receive` has no separate JIT variant. If an LSPS2-capable LSP is configured (see
[`[[liquidity.lsps_client]]`](configuration.md#liquiditylsps_client)), the node decides each time a
payer requests an invoice for the offer: if its existing channels can receive the amount, they are
used; otherwise the payment is received through a JIT channel. The LSP's opening fee is then
deducted from the amount received and reported as `counterparty_skimmed_fee_msat` on the payment.
If neither can receive the amount, the invoice request is rejected. Getting a JIT payment path when
the invoice is requested does not guarantee that the LSP will open the channel when the payment
arrives: if it does not, the payment fails. Receiving a refund (`Bolt12ReceiveRefund`) never opens a
new JIT channel, but it can use inbound liquidity left on a JIT channel opened earlier.

### Spontaneous and Unified Send

| RPC                       | Description                                                                    |
|---------------------------|--------------------------------------------------------------------------------|
| `SpontaneousSend`         | Send a keysend payment to a node ID                                            |
| `SpontaneousSendProbes`   | Send preflight probes for a spontaneous payment to a node ID                   |
| `UnifiedSend`             | Pay a BIP 21 URI, BIP 353 Human-Readable Name, BOLT11 invoice, or BOLT12 offer |

### Channel Management

| RPC                     | Description                                                            |
| ----------------------- | ---------------------------------------------------------------------- |
| `OpenChannel`           | Open a new outbound channel (with optional push amount, funding fee rate, and fee config) |
| `CloseChannel`          | Cooperatively close a channel                                          |
| `ForceCloseChannel`     | Force-close a channel unilaterally                                     |
| `SpliceIn`              | Add on-chain funds to an existing channel                              |
| `SpliceOut`             | Remove a given amount, or the maximum available, from a channel back on-chain |
| `BumpChannelFundingFee` | Raise the fee of a pending splice transaction                          |
| `UpdateChannelConfig`   | Update forwarding fees and CLTV expiry delta                           |
| `ListChannels`          | List all channels with balances, configuration, and pending HTLCs      |

`SpliceOut` with `all_funds` withdraws the channel's `next_splice_out_maximum_sat`, as reported by
`ListChannels`, less the splice transaction fee. The channel stays open and keeps its reserve.

A successful `SpliceIn`, `SpliceOut`, or `BumpChannelFundingFee` response only means the request
was accepted; a request rejected right away returns an error and emits no event. Subscribe to
[channel events](#event-streaming) before calling them, as a negotiation that fails later is only
reported through `SpliceNegotiationFailed`. That event carries the failure reason and the
parameters of the splice when they are known, so that it can be retried.

`OpenChannel` accepts an optional `fee_rate_sat_per_vb` for the funding transaction. `SpliceIn`,
`SpliceOut`, and `BumpChannelFundingFee` accept an optional `min_fee_rate_sat_per_vb` for this
node's contribution to the splice transaction; up to 1.5 times that rate may be paid when a
pending splice is replaced or the counterparty splices concurrently. Without them, a fee rate
estimate from the chain source is used.

> [!NOTE]
> `BumpChannelFundingFee` supports pending splices only. General channel-opening fee bumps are
> not supported.

A fee bump preserves the splice's amount and destination. For a splice-out, including one of
`all_funds`, the withdrawal output is never reduced to pay the higher fee: if the channel balance
cannot cover it, the on-chain wallet may fund the entire output and fee instead, leaving the
channel balance unwithdrawn. The bump fails if it would spend part of the anchor reserve. A
`SpliceIn` of `all_funds` has no amount to preserve, so bumping it can change how much is added
to the channel.

Call it on the node that contributed to the splice, using the channel's `user_channel_id` and
`counterparty_node_id`. A channel with no pending splice returns an error. An empty response means
the fee bump has started; use [channel events](#event-streaming) to follow its progress.

The automatic increase can be below Bitcoin Core 29's minimum relay fee increase. Check that the
replacement transaction reaches the mempool; a successful RPC does not guarantee relay or confirmation.

### Payment History

| RPC                     | Description                                    |
|-------------------------|------------------------------------------------|
| `GetPaymentDetails`     | Get details for a specific payment by ID       |
| `ListPayments`          | List all payments (paginated)                  |
| `GetForwardedPaymentDetails` | Get a stored forwarded payment by its ID |
| `GetForwardedPaymentTrackingMode` | Get the configured forwarding history tracking mode |
| `GetChannelForwardingStats` | Get forwarding statistics for a channel |
| `ListChannelForwardingStats` | List channel forwarding statistics (paginated) |
| `ListChannelPairForwardingStats` | List channel-pair forwarding statistics (paginated) |
| `ListForwardedPayments` | List forwarded payments (paginated) |

See [Pagination](#pagination) below for how to page through results.

### Peer Management

| RPC              | Description                                              |
|------------------|----------------------------------------------------------|
| `ConnectPeer`    | Connect to a peer (optionally persist the connection)    |
| `DisconnectPeer` | Disconnect from a peer and remove it from the peer store |
| `ListPeers`      | List all connected peers                                 |

### Cryptography

| RPC               | Description                                         |
|-------------------|-----------------------------------------------------|
| `SignMessage`     | Sign a message with the node's private key          |
| `VerifySignature` | Verify a signature against a message and public key |

### Network Graph

| RPC                 | Description                                           |
|---------------------|-------------------------------------------------------|
| `GraphListChannels` | List all known short channel IDs in the network graph |
| `GraphGetChannel`   | Get channel details by short channel ID               |
| `GraphListNodes`    | List all known node IDs in the network graph          |
| `GraphGetNode`      | Get node details by node ID                           |

### Routing

| RPC                       | Description                                          |
|---------------------------|------------------------------------------------------|
| `ExportPathfindingScores` | Export the router's pathfinding score cache          |
| `DecodeInvoice`           | Decode a BOLT11 invoice and return its parsed fields |
| `DecodeOffer`             | Decode a BOLT12 offer and return its parsed fields   |

Set only the routing limits you need in `route_parameters`. For example,
`route_parameters { max_total_routing_fee_msat: 50000 }` caps fees at 50 sats.
Omitted fields use LDK defaults. The default fee cap is 1% of the payment amount + 50 sats.
An explicitly encoded zero is honored.

### Event Streaming

| RPC                         | Description                                                                 |
|-----------------------------|-----------------------------------------------------------------------------|
| `SubscribeEvents`           | **Server-streaming.** Subscribe to all real-time events                     |
| `SubscribeChannelEvents`    | **Server-streaming.** Subscribe to real-time channel events only            |
| `SubscribePaymentEvents`    | **Server-streaming.** Subscribe to real-time payment events only            |
| `SubscribeForwardingEvents` | **Server-streaming.** Subscribe to real-time payment forwarding events only |

`SubscribeEvents` returns a stream of `EventEnvelope` messages. Each envelope contains one of the
events below. `SubscribePaymentEvents` delivers only `PaymentReceived`, `PaymentSuccessful`,
`PaymentFailed`, and `PaymentClaimable`. `SubscribeForwardingEvents` delivers only
`PaymentForwarded`. `SubscribeChannelEvents` delivers only `ChannelStateChanged`,
`SpliceNegotiated`, and `SpliceNegotiationFailed`.

| Event               | When                                                                  |
|---------------------|-----------------------------------------------------------------------|
| `PaymentReceived`   | An inbound payment was received and auto-claimed                      |
| `PaymentSuccessful` | An outbound payment succeeded                                         |
| `PaymentFailed`     | An outbound payment failed                                            |
| `PaymentClaimable`  | A hodl invoice payment arrived and is waiting to be claimed or failed |
| `PaymentForwarded`  | A payment was routed through this node                                |
| `ChannelStateChanged` | A channel changed state (pending, ready, closed)      |
| `SpliceNegotiated` | A channel splice was negotiated and the funding transaction is pending confirmation |
| `SpliceNegotiationFailed` | A channel splice negotiation round failed                       |

> [!WARNING]
> All event streams are best-effort streams of new events. Events are not persisted for
> subscribers, cannot be replayed after reconnecting, and have no client acknowledgement.
> Acceptance by the server's broadcast channel does not guarantee that a client received or
> processed an event.

Events are broadcast to all currently connected subscribers. The server uses a bounded broadcast
channel (capacity 1024), so a slow subscriber that falls behind will miss events. Disconnected
clients also miss events and receive only new events after reconnecting.

Payment events carry the fields supplied by LDK Node. The additional `payment` snapshot is
present when the server can read the current payment record.

Use events as notifications. After reconnecting, reconcile recoverable state with APIs such as
`GetPaymentDetails`, `ListPayments`, `ListForwardedPayments`, and `ListChannels`. Some event fields
cannot be recovered through these APIs.

To track a channel from opening to closure, call `SubscribeChannelEvents` before `OpenChannel`
and match events using the `user_channel_id` returned by `OpenChannel`. A `CHANNEL_STATE_READY`
event or a `ListChannels` entry with `is_channel_ready` set confirms the channel became ready.
`CHANNEL_STATE_CLOSED` can occur before or after readiness. If you missed events, you may be
unable to tell which happened even when the closure reason is available.

### Macaroon Management

| RPC | Description |
|-----|-------------|
| `CreateMacaroon` | Create a macaroon and return its private hex token in `token` |
| `ListMacaroons` | List IDs, names, permissions, and caveats, without secrets |
| `RevokeMacaroon` | Revoke a macaroon by ID |
| `GetPermissions` | Show the caller's ID, name, usable permissions, and caveats |

The first three RPCs require `macaroons:manage` or `admin`. You can only create or revoke
tokens whose permissions you have. The last unrestricted admin token cannot be revoked.

### Metrics

Metrics are served as a plain HTTP GET endpoint (not gRPC):

```
GET /metrics
```

Returns Prometheus-format text. Requires `[metrics] enabled = true` in the config. Supports
optional Basic Auth. See [Configuration](configuration.md#metrics) for setup.

## BOLT 12 Payer-Proof Lifecycle

Subscribe with `SubscribeEvents` before you send a BOLT 12 payment. Events are not replayed.

Save the `PaymentSuccessful` event before processing other events. To create a payer proof,
the receipt must contain both `payment_preimage` and `bolt12_invoice`. Pass them and the
`payment_id` to `Bolt12CreatePayerProof`. The request can also select the optional invoice
fields that the proof discloses. Payment history APIs cannot recover all the proof inputs.

With the CLI, `pay --wait` subscribes before sending and prints the full `PaymentSuccessful`
event on success. Save its JSON output to retain the proof inputs:

```bash
ldk-server-cli pay --wait "$OFFER" > payment-receipt.json &&
  payment_id=$(jq -er '.payment_id' payment-receipt.json) &&
  preimage=$(jq -er '.payment_preimage' payment-receipt.json) &&
  invoice=$(jq -er '.bolt12_invoice' payment-receipt.json) &&
  ldk-server-cli bolt12-create-payer-proof "$payment_id" "$preimage" "$invoice" \
    --include-offer-description --include-invoice-amount
```

Run proof creation against the same node that made the payment. The receipt file is saved by
shell redirection; the CLI does not automatically store it.

The `bolt12_invoice` field is absent for static-invoice payments. These asynchronous payments
cannot produce payer proofs.

## Hodl Invoice Lifecycle

Hodl invoices allow you to inspect and conditionally accept incoming payments:

1. **Subscribe:** Call `SubscribeEvents` before you create or share the invoice. Events are not
   replayed.
2. **Create the invoice:** Generate a new payment hash. Call `Bolt11ReceiveForHash`, `Bolt11ReceiveViaJitChannelForHash` or `Bolt11ReceiveVariableAmountViaJitChannelForHash` with this hash.
   Never reuse a payment hash. Reuse is unsafe and can cause loss of funds.
   For fixed-amount `Bolt11ReceiveForHash` invoices, set `min_final_cltv_expiry_delta` to require
   more blocks until the held HTLC expires, giving you more time to obtain the preimage.
3. **Handle each payment:** Save the payment ID from each `PaymentClaimable` event. A payer can pay
   the same invoice more than once. Each payment has a separate event and payment ID.
4. **Resolve the payment promptly, before `claim_deadline` when supplied:**
    - **Accept an expected payment:** Check the event's `claimable_amount_msat` against the amount
      you expect. For an invoice received via a JIT channel, this amount is net of the fee the
      LSP withheld for opening the channel, so compare it against what you expect to receive
      after that fee. Call `Bolt11ClaimForId` with its payment ID and preimage.
    - **Reject an unexpected payment:** Call `Bolt11FailForId` with its payment ID. Reject duplicate
      and late payments instead of ignoring or claiming them.

Calling `Bolt11ClaimForId` approves claiming the payment reported by the event. The server does not
check the amount for you, so always validate the event's amount before you claim the payment.

The payment is held in a pending state until you claim it, fail it, or its `claim_deadline` is
reached. `PaymentClaimable` notifications are best-effort and are not replayed. If you miss the
event or do not act before the deadline, LDK Node automatically fails the HTLC backward and the
payment can no longer be claimed. Keep the subscriber healthy and resolve reported persistence
errors before accepting further payments.

## Pagination

`ListPayments`, `ListForwardedPayments`, `ListChannelForwardingStats`, and
`ListChannelPairForwardingStats` support cursor-based pagination:

1. Make the first request without a `page_token`. The server controls the page size.
2. If the response includes a `next_page_token`, pass it as `page_token` in the next request.
3. When `next_page_token` is absent, you have reached the end of the results.

The page token is one opaque string. Do not parse or modify it. Results are ordered by creation
time (most recent first).

The CLI `--number-of-payments` option combines multiple pages. It does not set the gRPC page size.
