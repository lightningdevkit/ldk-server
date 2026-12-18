# Configuration

LDK Server can be configured via a TOML file, environment variables, or CLI arguments.
The [annotated config template](../contrib/ldk-server-config.toml) shows every available
option with comments and is the canonical reference for individual fields.

## Precedence

When the same option is set in multiple places, the highest-priority source wins:

1. **CLI arguments** (highest)
2. **Environment variables** (`LDK_SERVER_*` prefix)
3. **TOML config file**
4. **Built-in defaults** (lowest)

## CLI Arguments

All CLI flags use long-form hyphenated names derived from the TOML keys. For example,
`node.network` becomes `--node-network`, `bitcoind.rpc_address` becomes
`--bitcoind-rpc-address`, etc. See `ldk-server --help` for the full list of options.

```bash
ldk-server path/to/config.toml --node-network signet
```

## Environment Variables

All environment variables use the `LDK_SERVER_` prefix. For example, `node.network` in the
TOML becomes `LDK_SERVER_NODE_NETWORK`, `bitcoind.rpc_address` becomes
`LDK_SERVER_BITCOIND_RPC_ADDRESS`, etc. See `ldk-server --help` for the full list of options
and their corresponding environment variables.

```bash
LDK_SERVER_NODE_NETWORK=signet ldk-server /path/to/config.toml
```

## Config File

Pass a TOML file as a positional argument:

```bash
ldk-server /path/to/config.toml
```

If no file is provided, the server looks for `config.toml` in the default storage directory
(`~/.ldk-server/config.toml` on Linux, `~/Library/Application Support/ldk-server/config.toml`
on macOS).

## Config Sections

### `[node]`

Core node settings: which Bitcoin network to use, Lightning peer listening and announcement
addresses, the gRPC bind address, node alias, optional Rapid Gossip Sync / pathfinding
scores URLs, the async payments role, zero-fee commitment channels, and the per-channel
anchor reserve.

Set `async_payments_role = "client"` to ask peers to hold HTLCs where possible, allowing
this node to go offline. Set `async_payments_role = "server"` to hold async payment HTLCs
and onion messages for peers. The server role requires an announceable node configuration.
Leave the field unset to disable async payments.

Set `enable_zero_fee_commitments = true` to prefer zero-fee commitment channels,
falling back to other channel types supported by the peer. Enabling this setting requires a chain
source that supports Bitcoin Core's `submitpackage` RPC, and relays TRUC, P2A, and ephemeral
dust. The default is `false`.

Set `anchor_per_channel_reserve_sats` to the amount of on-chain funds, in satoshis, that LDK
keeps available per anchor channel to fee-bump the commitment and closing transactions. The
default is `25000`, matching LDK Node. The reserve scales with the number of anchor channels,
reduces the spendable on-chain balance, is kept back from send-all transactions, and also applies
to outbound channel opens. Lowering it on a node with existing anchor channels makes some of
their previously reserved funds withdrawable.

Inbound anchor channels are rejected while the node's spendable on-chain balance is below the
required reserve, which blocks LSP-funded channels (such as LSPS1 purchases or LSPS2 JIT
channels) on a wallet that has not been funded yet. Set the value to `0` to accept inbound
anchor channels with zero on-chain balance while keeping LDK's fee-bump handling enabled for
funds that arrive later. This differs from LDK Node's
`trusted_peers_no_reserve` (not currently configurable in LDK Server), which additionally
makes LDK rely on the peer to confirm channel closing transactions.

> **Warning:** Anchor-channel HTLC claim transactions are signed with zero fee and need wallet
> inputs to confirm. With no on-chain funds, in-flight HTLC value can be lost if the counterparty
> claims via the other path first. A zero (or very low) reserve can also delay an urgent channel
> close. If `enable_zero_fee_commitments = true` results in a zero-fee commitment, a zero reserve
> on an empty wallet means a force-close cannot confirm at all until funds arrive.

The same setting is available as `--node-anchor-per-channel-reserve-sats` or
`LDK_SERVER_NODE_ANCHOR_PER_CHANNEL_RESERVE_SATS`.

Set `forwarded_payment_tracking_mode = "detailed"` to store individual
forwards. LDK Node retains these records for the current and previous one-hour buckets, then
aggregates them into hourly channel-pair statistics and removes the individual records.
Set it to `"stats"` (the default, matching LDK Node) to update per-channel totals directly without
storing individual forwards. Values are case-insensitive.
The same setting is available as `--node-forwarded-payment-tracking-mode` or
`LDK_SERVER_NODE_FORWARDED_PAYMENT_TRACKING_MODE`.

Set `payment_retry_timeout_secs` to keep retrying a failed outbound payment over other routes
until that many seconds have passed, or `payment_retry_attempts` to retry at most that many
times. Only one of the two can be set. The default, matching LDK Node, is a timeout of 10
seconds. The same settings are available as `--node-payment-retry-timeout-secs` or
`LDK_SERVER_NODE_PAYMENT_RETRY_TIMEOUT_SECS`, and `--node-payment-retry-attempts` or
`LDK_SERVER_NODE_PAYMENT_RETRY_ATTEMPTS`. Setting either of them replaces the strategy from the
configuration file, whichever of the two options it uses. Likewise, either flag replaces a
strategy set through the environment variables.

Set `disable_lightning_connections = true` to disable all Lightning peer-to-peer connections:
the node neither listens for nor reconnects to peers, and explicit connection attempts fail.
Chain synchronization and the gRPC API are unaffected. The default is `false`. The same setting
is available as `--node-disable-lightning-connections` or
`LDK_SERVER_NODE_DISABLE_LIGHTNING_CONNECTIONS`.

When enabling it, clear `listening_addresses`, `announcement_addresses`, and `alias`: the node
cannot announce itself without listening for peers, so it fails to start while any of them is
set. Note that the sample configuration sets an `alias`.

### `[probing]`

Enables LDK Node's background probing service to train the payment scorer with current
channel-liquidity information. Probing is disabled when this section and the corresponding
CLI/environment options are absent.

The `strategy` field selects one of two path-selection methods:

- **`"high_degree"`** probes toward highly connected public nodes. The service uses the
  payment scorer to select a path.
- **`"random_walk"`** constructs random paths through the public graph. This strategy does
  not use the payment scorer to select a path.

The section accepts these fields:

| Field | Requirement and default | Description |
| --- | --- | --- |
| `strategy` | Required. No default. | Selects `"high_degree"` or `"random_walk"`. Start with `"random_walk"` for a payment node. Use `"high_degree"` for a dedicated probing node. |
| `top_node_count` | Required for `"high_degree"`. No default. Start with `100`. | Sets the number of highly connected public nodes in the destination set. The strategy cycles through this set. The value must be greater than `0`. |
| `max_hops` | Required for `"random_walk"`. No default. Start with `5`. | Sets the maximum number of hops in a random path. The value must be at least `2`. LDK Node changes values greater than `19` to `19`. |
| `interval_secs` | Optional. The default is `10`. | Sets the number of seconds between probe attempts. LDK Node changes `0` to its minimum interval of 100 milliseconds. |
| `max_locked_msat` | Optional. The default is `100000000` (100,000 satoshis). | Limits the total amount and pending fees of in-flight probes. The service skips a probe whose amount and routing fees exceed the remaining limit. By default, built-in probes use 1,000,000 through 10,000,000 millisatoshis before routing fees; see `min_amount_msat` and `max_amount_msat`. |
| `diversity_penalty_msat` | Optional. The default is `0`. | Adds a virtual routing cost to recently probed channels. The service does not pay this amount. The cost decreases to zero over 24 hours and encourages different paths. This field only affects `"high_degree"`. |
| `cooldown_secs` | Optional. The default is `3600`. | Sets the time before `"high_degree"` can select the same destination again. The strategy starts a new cycle immediately after it probes all destinations. |
| `min_amount_msat`, `max_amount_msat` | Optional, but must be set together. The defaults are `1000000` and `10000000`. | Set the bounds each built-in probe's amount is uniformly drawn from, before routing fees. Larger amounts teach the scorer about liquidity for larger payments but lock more liquidity per probe, so size `max_locked_msat` accordingly. The minimum must not exceed the maximum. |

```toml
[probing]
strategy = "high_degree"
top_node_count = 100
interval_secs = 30
max_locked_msat = 100000000
diversity_penalty_msat = 250
cooldown_secs = 3600
```

> [!CAUTION]
> Probes send real HTLCs over real channels. A probe can lock outbound liquidity
> until its HTLC expires. Use `max_locked_msat` to limit this risk.

### `[storage.disk]`

Where local ldk-server data is stored. Defaults to `~/.ldk-server/` on Linux and
`~/Library/Application Support/ldk-server/` on macOS. This directory is still used for
the node mnemonic, macaroon credentials, TLS material, and logs when LDK Node state and history
use PostgreSQL.

### `[storage.postgres]`

Optional PostgreSQL storage for LDK Node wallet state, channel state, payment history,
and forwarding history.

```toml
[storage.postgres]
connection_string = "postgresql://postgres:postgres@localhost:5432"
db_name = "ldk_db"
kv_table_name = "ldk_data"
certificate_path = "/path/to/postgres-ca.pem"
```

Only `connection_string` is required. `db_name` and `kv_table_name` are optional. If
`db_name` is set, do not also include a database name in the connection string.

`certificate_path` is optional, but **required to enable PostgreSQL TLS**. The file must
contain a PEM-encoded CA certificate, which is added to the system's default trusted roots.
Without `certificate_path`, the default `sslmode=prefer` uses plaintext even when PostgreSQL
supports TLS, and `sslmode=require` fails to connect. System trust alone does not enable TLS.

When `certificate_path` is set, TLS is required, including with the default `sslmode=prefer`.
Combining it with `sslmode=disable` is rejected.

Storage migration is not supported. ldk-server refuses to start with PostgreSQL when an existing
`ldk_node_data.sqlite` file is present. After the first successful PostgreSQL node build,
ldk-server creates `<network_dir>/ldk_node_postgres.lock` and refuses to start with SQLite while
that file exists.

### `[log]`

Controls logging behavior. By default, `log_to_file` is `true` and logs are also written 
to `stdout`/`stderr`.

If `log_to_file` is enabled, logs are written to the configured file while still keeping 
the `stdout`/`stderr` logs available too. Logs files are automatically rotated at 
`max_size_mb` or `rotation_interval_hours`. To disable the internal rotation and keep 
logging to file, set `max_size_mb` and `rotation_interval_hours` params to `0`.

The server will also reopen the log file on `SIGHUP` for compatibility with external 
tools like `logrotate`.

`level` and `file` are also available as `--log-level` / `LDK_SERVER_LOG_LEVEL` and
`--log-file` / `LDK_SERVER_LOG_FILE`.

### `[tls]`

TLS certificate and key paths, plus additional hostnames/IPs for the certificate's Subject
Alternative Names. If no certificate exists, the server auto-generates a self-signed ECDSA
P-256 cert. `localhost` and `127.0.0.1` are always included in the SANs. Add your server's
public hostname or IP to `hosts` if clients connect remotely.

To bring your own certificate (for example, from a public CA), set `cert_path` and
`key_path`. The server reads these files on startup, so renewals require a restart.
See [Operations - TLS](operations.md#tls) for a recommended CA-signed flow.

### Bitcoin Backend

You must configure **exactly one** of the following sections:

- **`[bitcoind]`** - Bitcoin Core RPC. **Recommended.** Most reliable and private option.
  Required for production deployments. Optionally set `rest_address` to source
  block/header/tx data from Bitcoin Core's REST interface instead of RPC; RPC is still used
  for calls REST doesn't support (e.g. transaction broadcast). `rest_address` is normally
  the same host:port as `rpc_address`. The server only starts once it has fetched the current
  chain tip, so Bitcoin Core must be reachable at every startup.
- **`[esplora]`** - Esplora HTTP API. Convenient for quick testing with a public block
  explorer (e.g., mempool.space), but not recommended for production use.

> **Warning:** When using Esplora, LDK cannot verify Lightning gossip messages
> against the blockchain. This means a malicious peer could flood your node with fake channel
> announcements, consuming memory and disk. If your node is publicly reachable, use bitcoind.

### `[liquidity]`

Set `lsps2_max_total_lsp_fee_limit_msat` to the maximum total fee, in millisatoshis, that an
LSPS2 liquidity provider may deduct for opening a just-in-time channel. The limit applies to
all configured LSPS2 liquidity sources, in addition to the fee negotiated for a payment, and to
both BOLT11 and BOLT12 payments received via JIT channels. If unset, a payment whose amount is
chosen by the payer is limited by the negotiated offer alone: the greater of the offer's minimum
opening fee and its proportional fee on the amount paid, rounded up. For small payments, the
minimum opening fee exceeds the proportional fee.

When the amount is known, an LSP's offer is only used if its total fee is within the limit; the
fee can never exceed the payment amount either way. For a variable-amount BOLT11 invoice, the
fee an LSP may deduct is limited by the offer as described above and additionally by this
option. An outstanding invoice keeps the limit that was in effect when it was issued, so changing
this option only affects invoices created afterwards.

```toml
[liquidity]
lsps2_max_total_lsp_fee_limit_msat = 5000000
```

### `[[liquidity.lsps_client]]`

Registers a Liquidity Service Provider to source inbound liquidity from. Repeat the section
to register several LSPs. Each LSP's supported protocols are discovered on startup via
[bLIP-50 / LSPS0](https://github.com/lightning/blips/blob/master/blip-0050.md). LDK Server
currently supports LSPS2 only, so an LSP that does not advertise it is registered but unused.

When at least one LSPS2-capable LSP is configured, the `Bolt11ReceiveViaJitChannel`, 
`Bolt11ReceiveVariableAmountViaJitChannel`, `Bolt11ReceiveViaJitChannelForHash` and `Bolt11ReceiveVariableAmountViaJitChannelForHash` RPCs become available. An invoice
uses a JIT channel lease negotiated ahead of time if a suitable one is on hand. Otherwise, the
cheapest offer across all LSPS2-capable LSPs is selected: by total fee when the amount is known,
and by proportional fee rate for a variable-amount BOLT11 invoice. BOLT12 offers are then also received
through a JIT channel when existing inbound liquidity is insufficient, with the LSP's opening
fee deducted from the amount received.

Requires each LSP's public key and address. Some LSPs also require an authentication token.
`trust_peer_0conf` is required and controls whether 0-confirmation channels from that LSP are
accepted. Setting it to `true` is generally necessary for JIT channels to be usable before
the funding transaction confirms. Each entry must name a distinct `node_pubkey` as duplicates
are rejected at startup.

On a 0-confirmation channel, a splice the counterparty contributes funds to requires six
confirmations before it locks, unless that counterparty is an LSP with `trust_peer_0conf = true`.

### `[liquidity.lsps2_service]`

> Requires building with `--features experimental-lsps2-support`.
> See [Build Features](getting-started.md#build-features).

Configures the node to act as an LSPS2 liquidity service provider, opening JIT channels on
behalf of clients. This involves setting fee parameters (opening fee, minimum fee, overprovisioning
ratio), channel lifetime guarantees, payment size limits, and the trust model.

A JIT channel open fails if the client's `to_self_delay` exceeds `max_client_to_self_delay`.
LDK-based clients use 144 blocks by default, so a lower value prevents JIT opens to them.

The `client_trusts_lsp` flag controls when the funding transaction is broadcast: when enabled,
the LSP delays broadcasting until the client has claimed enough HTLC parts to cover the
channel opening cost.

### `[metrics]`

Enables a [Prometheus](https://prometheus.io/) metrics endpoint at `GET /metrics` on the gRPC port, with optional
Basic Auth. See [Operations](operations.md) for scrape configuration.

### `[tor]`

SOCKS proxy address for outbound Tor connections. **Only connections to OnionV3 peers** are
routed through the proxy, other connections (IPv4 peers, Esplora endpoints)
are not proxied. This does not set up inbound connections, to make your node reachable as a
hidden service, you need to configure Tor separately. See the [Tor guide](tor.md) for the
full setup.

### `[hrn]`

Configures how the node resolves [BIP 353](https://github.com/bitcoin/bips/blob/master/bip-0353.mediawiki)
Human-Readable Names (e.g., `₿alice@example.com`) to Lightning payment destinations.

Two resolution methods are supported via the `mode` field:

- **`"dns"`** (default) - Resolve names locally using a DNS server. The server is set via
  `dns_server_address` (default: `8.8.8.8:53`, Google Public DNS). The port defaults to
  `53` if omitted. When `enable_resolution_service = true`, the node additionally offers
  HRN resolution to the rest of the network over Onion Messages. This requires the node
  to be announceable so resolution requests can be routed to it, and is therefore
  disabled by default.
- **`"blip32"`** - Ask other nodes to resolve names on our behalf via
  [bLIP-32](https://github.com/lightning/blips/blob/master/blip-0032.md). `dns_server_address`
  and `enable_resolution_service` only apply in `"dns"` mode and are rejected here.

## Storage Layout

```
<storage_dir>/
  keys_mnemonic          # BIP39 mnemonic (default for new installs)
  tls.crt                # TLS certificate (PEM)
  tls.key                # TLS private key (PEM)
  <network>/                # e.g., bitcoin/, regtest/, signet/
    macaroons/
      admin.macaroon       # Admin token (0400)
      roots/               # Private root keys (0700)
        admin.toml         # Admin root key and permissions (0400)
        <id>.toml          # Root key and permissions from CreateMacaroon (0400)
    ldk-server.log         # Log file
    ldk_node_postgres.lock  # Present when LDK Node state uses PostgreSQL
    ldk_node_data.sqlite   # LDK Node state, payments, and forwarding history
```

The mnemonic is the node's master secret, required to recover on-chain funds. On first start,
ldk-server generates a fresh 24-word BIP39 mnemonic at `<storage_dir>/keys_mnemonic` if the file
does not already exist. `ldk_node_data.sqlite` holds channel state and payment history. Both files
are required to recover channel funds. See [Operations - Backups](operations.md#backups) for backup
guidance.

When `[storage.postgres]` is configured, LDK Node wallet state, channel state, payment
history, and forwarding history are stored in PostgreSQL instead of `ldk_node_data.sqlite`.
The storage directory remains required for the mnemonic, macaroon credentials, TLS material, and logs.
