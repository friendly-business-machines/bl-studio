## ADDED Requirements

### Requirement: Optional desktop tools
Desktop Studio SHALL report local Git, Codex, sign-in and Rust availability and support optional agent and compile operations without a hosted backend.

#### Scenario: Missing optional tools
- **WHEN** a user opens desktop settings without Codex or Cargo
- **THEN** Studio shows setup guidance and permits editing, tests and transpilation

#### Scenario: Flatpak
- **WHEN** the user installs the optional CLI and Rust SDK extension and signs in using Codex
- **THEN** the Flatpak can invoke them in its sandbox without granting host command access

#### Scenario: Trusted compilation
- **WHEN** a user confirms compilation with local Rust available
- **THEN** Studio builds a generated library from saved files with the selected BLKit revision
- **AND** declining the prompt submits no compile job

## MODIFIED Requirements

### Requirement: Local desktop
The Linux, macOS and Windows desktop editions SHALL run GPUI directly and work with a local Git project without a web server.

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
- **THEN** a draft GitHub prerelease offers server archives, Docker image archives, Linux Flatpaks, Apple Silicon and Intel macOS disk images and a Windows x64 MSI with checksums and identifies the corresponding container

#### Scenario: Wrong tag
- **WHEN** the tag disagrees with a package version
- **THEN** the release fails before publication
