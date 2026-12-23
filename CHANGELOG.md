# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Security

- Namespace names must be 1-64 ASCII letters, digits, `_` or `-`, starting
  with a letter or digit. Creating or deleting a namespace with any other name
  fails; namespaces with such names in existing metadata are skipped with a
  warning at startup.
- `retrieve_file` / `FileStorage` accept only the UUID file ids that
  `store_file` returns.
- Lua tables with a few integer keys spread far apart (for example
  `{[1] = 1, [1000000] = 2}`) are returned as JSON objects instead of being
  expanded into long arrays full of `null`.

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
