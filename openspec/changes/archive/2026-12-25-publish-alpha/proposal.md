## Why
Studio currently needs a build checkout to serve the editor. Users need a versioned installation for a private server or a local Linux workstation.

## What Changes
- Embed the GPUI site in a relocatable server with persistent external storage.
- Run the same Rust workbench as a native desktop app on local projects.
- Package standalone servers, multi-architecture containers and Linux Flatpaks through a reviewed GitHub prerelease.

## Capabilities
### New Capabilities
- `distribution` — identify releases, install server and desktop editions, and operate on local projects.

### Modified Capabilities
None. Hosted workspace protocols and BLKit compatibility remain unchanged.

## Impact
Changes Rust entry points, workspace access, deployment examples, checks and packaging. Native macOS and Windows installers follow Linux validation in later alphas.
