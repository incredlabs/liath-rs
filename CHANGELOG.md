# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Embedded key-value storage with namespaces (on fjall), vector similarity search
  (usearch) and built-in embeddings (fastembed), driven from a Rust library
  (`EmbeddedLiath`) or the `liath` binary.
- Sandboxed Lua as the query language.
- Agent memory, conversation and tool-state APIs.
- A terminal UI with history, an HTTP API (`server` feature), an MCP server for AI
  assistants, and Python bindings (`python` feature, built with maturin).
- A documentation site under `documentation/`.
- MIT LICENSE file (the crate metadata and README already said MIT).

[Unreleased]: https://github.com/incredlabs/liath-rs/commits/main
