# ldk-server-mcp

An [MCP (Model Context Protocol)](https://spec.modelcontextprotocol.io/) server that
exposes [LDK Server](https://github.com/lightningdevkit/ldk-server) operations as
tools for AI agents. It implements the stateless MCP `2026-07-28` protocol over
JSON-RPC 2.0 via stdio and connects to an LDK Server instance over TLS using the
[`ldk-server-client`](https://github.com/lightningdevkit/ldk-server/tree/main/ldk-server-client)
library.

This crate lives inside the `ldk-server` workspace.

## Building

```bash
cargo build -p ldk-server-mcp --release
```

## Configuration

The server reads configuration in this precedence order (highest wins):

1. **Environment variables**: `LDK_BASE_URL`, `LDK_MACAROON`, `LDK_TLS_CERT_PATH`
2. **CLI argument**: `--config <path>` pointing to a TOML config file
3. **Default paths**: `~/.ldk-server/config.toml`, `~/.ldk-server/tls.crt`, `~/.ldk-server/{network}/macaroons/admin.macaroon`

The TOML config format is the same as used by [
`ldk-server-cli`](https://github.com/lightningdevkit/ldk-server/tree/main/ldk-server-cli):

```toml
[node]
grpc_service_address = "127.0.0.1:3536"
network = "signet"

[tls]
cert_path = "/path/to/tls.crt"
```

## Usage

### Standalone

```bash
export LDK_BASE_URL="localhost:3000"
export LDK_MACAROON="your_hex_encoded_macaroon"
export LDK_TLS_CERT_PATH="/path/to/tls.crt"
cargo run -p ldk-server-mcp --release
```

Or using a config file:

```bash
cargo run -p ldk-server-mcp -- --config /path/to/config.toml
```

If `--config` is omitted, `ldk-server-mcp` falls back to the same default config path as
`ldk-server` and `ldk-server-cli`: `~/.ldk-server/config.toml`.

### With Claude Desktop

Add the following to your Claude Desktop MCP configuration (`claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "ldk-server": {
      "command": "/path/to/ldk-server-mcp",
      "env": {
        "LDK_BASE_URL": "localhost:3000",
        "LDK_MACAROON": "your_hex_encoded_macaroon",
        "LDK_TLS_CERT_PATH": "/path/to/tls.crt"
      }
    }
  }
}
```

### With Claude Code

Add to your Claude Code MCP settings (`.claude/settings.json`):

```json
{
  "mcpServers": {
    "ldk-server": {
      "command": "/path/to/ldk-server-mcp",
      "env": {
        "LDK_BASE_URL": "localhost:3000",
        "LDK_MACAROON": "your_hex_encoded_macaroon",
        "LDK_TLS_CERT_PATH": "/path/to/tls.crt"
      }
    }
  }
}
```

## Available Tools

All unary LDK Server RPCs are exposed as MCP tools. Use `tools/list` to discover the current set.

On startup the server calls `get_permissions` and only lists the tools the configured macaroon is
allowed to call, so a restricted macaroon is not offered tools the server would deny. If the
permissions cannot be fetched, every tool is listed.

Streaming RPCs such as `subscribe_events` and non-RPC HTTP endpoints such as `metrics` are not exposed as tools.

The `create_macaroon` tool returns a private token that may be saved in chat history or tool logs.
To keep it out of that history, create it with the CLI and supply it through `LDK_MACAROON`.

See the [API Guide](../docs/api-guide.md#endpoint-reference) for the available operations.

## MCP Protocol

- **Protocol version**: `2026-07-28`
- **Transport**: stdio (one JSON-RPC 2.0 message per line)
- **Methods**: `server/discover`, `tools/list`, `tools/call`

The protocol is stateless: there is no initialization handshake or server-side
session. Every request must carry the protocol version and client capabilities in
`params._meta`. Client information is optional.

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "server/discover",
  "params": {
    "_meta": {
      "io.modelcontextprotocol/protocolVersion": "2026-07-28",
      "io.modelcontextprotocol/clientCapabilities": {},
      "io.modelcontextprotocol/clientInfo": {
        "name": "example-client",
        "version": "1.0.0"
      }
    }
  }
}
```

`server/discover` reports the supported version and server capabilities.
Both `server/discover` and `tools/list` are cacheable for the returned `ttlMs`. Discovery
results are public, while tool lists are private because they only contain the tools the
configured macaroon may call. All successful results include `resultType` and server
information in `_meta`.

This server intentionally supports only MCP `2026-07-28`. The legacy `initialize`
and `ping` methods are not implemented, so clients using the stateful MCP lifecycle
must be upgraded before connecting.

## Testing

```bash
cargo test -p ldk-server-mcp

# MCP end-to-end sanity checks against a live ldk-server
cargo test --manifest-path e2e-tests/Cargo.toml mcp -- --nocapture
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/lightningdevkit/ldk-server/blob/main/LICENSE-APACHE)
  or http://www.apache.org/licenses/LICENSE-2.0)
- MIT License ([LICENSE-MIT](https://github.com/lightningdevkit/ldk-server/blob/main/LICENSE-MIT)
  or http://opensource.org/licenses/MIT)

at your option.
