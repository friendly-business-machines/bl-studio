# Design

## Context
The desktop reuses the hosted editor's in-process services, with Linux dialogs and a queue that currently requires an operator runner.

## Goals / Non-Goals
Support local work on Linux, macOS and Windows. Keep Codex, Rust and network-dependent operations optional. The hosted server will never auto-discover a compiler. Store submission and obtaining publisher certificates are outside this change.

## Decisions
- Use native file and confirmation dialogs with shared GPUI text entry. Use platform data paths and Git-compatible relative paths.
- Select a desktop compiler explicitly at the service boundary. Build a freshly generated library with a portable pinned manifest only after confirmation. Preserve isolated server runners.
- Show tool versions and Codex login state via a background probe. Use the Codex CLI for login. Offer a checksum-pinned Flatpak install command and the matching Freedesktop Rust extension. Keep the CLI profile in app data.
- Build and test native packages on GitHub runners. Sign when configured and clearly disclose fallback builds.

## Risks / Trade-offs
Cargo can download and run dependency build scripts. Only compile trusted projects. Network access expands Flatpak permissions but avoids host command execution. App-local sign-in requires a separate user login. Revert to a prior release after backing up project data if upgrading fails.
