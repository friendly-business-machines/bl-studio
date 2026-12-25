## Why
The Linux alpha cannot use optional tools in Flatpak and native packages are missing on macOS and Windows. People need to see which tools are ready before submitting jobs or agent requests.

## What Changes
- Share local editing and native dialogs across Linux, Windows x64 and both Mac architectures.
- Detect optional Codex and Rust installations. Let Flatpak users install these independently inside the sandbox.
- Include tool status, explicit compile confirmation, installation help and versioned installer checks.
- Offer both tested Linux container images as release downloads and publish those images to GHCR.

## Capabilities
### New Capabilities
None.

### Modified Capabilities
- `distribution` extends the desktop targets and defines optional local tooling and release behaviour.

## Impact
Changes native Rust code, release automation, documentation and tests. Hosted builds retain the isolated runner requirement. Flatpak requests network access for optional tools.
