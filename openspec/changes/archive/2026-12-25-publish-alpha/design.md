# Design

## Context
The WASM app calls three Axum endpoints. The server locates dist in the build tree. Both Rust packages already lock two BLKit revisions.

## Goals / Non-Goals
Ship a relocatable hosted server and a Linux desktop alpha. Leave the classic editor in development builds. Defer signing, store submission and additional desktop platforms.

## Decisions
- Select embedded assets at compile time. Keep the live filesystem option for development. Require a configured HTTPS origin for non-loopback listeners and keep the backend private behind Caddy.
- Keep the GPUI views and protocol. Dispatch desktop operations in process against local repositories. Use native file selection and explicit saves.
- Check release tags against Cargo versions. Build per architecture, test artifacts before drafting, and keep prereleases off latest. Use one binary per architecture in both archive and image.

## Risks / Trade-offs
Flatpak needs access to selected files and Git. Test the sandbox separately. Operators must persist and back up data outside the binary and stop the old instance before a replacement. Roll back using a previous binary and a consistent backup. Check redistribution terms and target hardware before publication.
