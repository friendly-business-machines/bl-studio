# distribution Specification

## Purpose
Let operators run a hosted editor from a release and let users edit local repositories in a native window.

## Requirements

### Requirement: Portable server
A release server SHALL contain the GPUI assets and keep writable project data outside the executable.

#### Scenario: Standalone or container upgrade
- **WHEN** an operator starts a replacement server in a clean directory using the previous workspace volume
- **THEN** the editor loads and the same account can reopen its saved project and history

#### Scenario: Listener configuration
- **WHEN** a non-loopback listener is requested without a hosted HTTPS origin
- **THEN** startup fails before accepting requests

### Requirement: Local desktop
The Linux desktop SHALL run GPUI directly and work with a local Git project without a web server.

#### Scenario: Edit in place
- **WHEN** the user opens a trusted repository, edits a process and saves
- **THEN** the updated file is in that repository and remains unstaged

#### Scenario: External edit
- **WHEN** another program changes the same file before Save
- **THEN** Studio preserves the disk copy and the editor draft

### Requirement: Versioned downloads
Release automation SHALL associate artifacts and checksums with one semantic version.

#### Scenario: Prerelease
- **WHEN** a matching prerelease tag completes the release checks
- **THEN** a draft GitHub prerelease offers server archives and Linux Flatpaks with checksums and identifies the corresponding container

#### Scenario: Wrong tag
- **WHEN** the tag disagrees with a package version
- **THEN** the release fails before publication
