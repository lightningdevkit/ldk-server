# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

See [CONTRIBUTING.md](CONTRIBUTING.md) for build commands, testing, code style, and development workflow.

## Workspace Structure

- **ldk-server** - Main daemon server (entry point: `src/main.rs`)
- **ldk-server-cli** - CLI client using clap
- **ldk-server-client** - Reqwest-based client library
- **ldk-server-grpc** - Protocol buffer definitions, generated Rust code, and shared gRPC primitives

## Development Rules

- Always ensure tests pass and lints are fixed before committing
- Run `cargo fmt --all` and `cargo fmt --manifest-path e2e-tests/Cargo.toml --all` after every code change.
  The `e2e-tests` crate is excluded from the workspace, so it must be formatted separately.
- Never add new dependencies unless explicitly requested
- Limit each commit message line, including the subject, to 72 characters.
  Explain what changed and why. Leave implementation details to the diff.
- Please always disclose the use of any AI tools in commit messages and PR descriptions
