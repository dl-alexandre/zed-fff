# Dev Extension Acceptance Checklist

Use this checklist before cutting a release or opening upstream-facing issues.

## Prerequisites

- Zed is installed and can be launched.
- Rust is installed through `rustup`, not only through a system package manager. Zed calls `rustup target add` while compiling dev extensions.
- `wasm32-wasip2` is installed with `rustup target add wasm32-wasip2`.
- `fff-mcp` is already installed.
- `fff-mcp --version` exits successfully.
- `fff-mcp --healthcheck /absolute/path/to/test/repo` exits successfully.

## Local Build Checks

- Run `cargo fmt --check`.
- Run `cargo check`.
- Run `cargo check --target wasm32-wasip2`.

## Zed Dev Extension Install

1. Open the command palette.
2. Run `zed: install dev extension`.
3. Select this repository directory.
4. Open Zed logs with `zed: open log`.
5. Confirm the extension compiles without errors.
6. Confirm a live `fff-mcp` process exists and its current working directory matches the opened project, unless `settings.base_path` is configured explicitly.

## Agent Panel Check

1. Open a real Git repository in Zed.
2. Ensure the Zed settings contain either no `fff` override, or one of the examples in `examples/`.
3. Open Agent Panel settings.
4. Confirm the `FFF` context server is active.
5. Confirm the agent can see `fffind`, `ffgrep`, and `fff-multi-grep`.
6. Ask the agent to find a known file by approximate name.
7. Ask the agent to grep for a known symbol.
8. Ask the agent to multi-grep for two known literals.

## Evidence To Capture

- Screenshot of the Agent Panel showing the active `FFF` context server.
- Screenshot or short GIF showing the FFF tools available to the agent.
- Screenshot or short GIF of a successful `fffind` or `ffgrep` result.

Store captured media under `docs/assets/` before publishing.

## Publishing Checklist

1. Confirm `extension.toml` has the final public HTTPS repository URL.
2. Commit the release-ready source to the extension repository.
3. Push the repository to GitHub.
4. Open a PR to `zed-industries/extensions`.
5. In that PR, add the extension as an HTTPS submodule under `extensions/fff-mcp`.
6. Add this entry to the top-level `extensions.toml`:

```toml
[fff-mcp]
submodule = "extensions/fff-mcp"
version = "0.0.1"
```

7. Run `pnpm sort-extensions` in `zed-industries/extensions`.

## Follow-Up Decisions

- If tool names or descriptions look rough in Agent Panel, fix upstream `fff-mcp` metadata rather than adding behavior here.
- If root handling feels bad, open or track a Zed API issue requesting richer MCP extension access to project/worktree roots.
- If install friction is high, add binary discovery or download in a later release.
