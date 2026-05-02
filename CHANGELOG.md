# Changelog

All notable changes to this project will be documented in this file.

This project follows the spirit of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Version numbers are expected to track Zed extension releases.

## [Unreleased]

### Added

- Initial Zed MCP extension manifest for `fff`.
- Rust extension entrypoint that launches the existing `fff-mcp` binary.
- Startup validation that runs `fff-mcp --version` and returns an actionable error when the binary is missing or misconfigured.
- Settings for binary path, explicit base path, frecency database, history database, log file, log level, warmup, update checks, and max cached files.
- README installation, configuration, project-root behavior, troubleshooting, and manual acceptance-test documentation.

### Not Included

- Automatic `fff-mcp` installation or download.
- Custom file search, ranking, grep, fuzzy matching, or indexing behavior.
- Zed project-root inference beyond the explicit `settings.base_path` escape hatch.
