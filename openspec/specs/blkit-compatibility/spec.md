# blkit-compatibility Specification

## Purpose
Select a reproducible BLKit experiment-01 snapshot for source checks, local simulation and server jobs.

## Requirements

### Requirement: Bundled revision window
Studio SHALL resolve package version 0.1.0 to the bundled current snapshot aa41751 or previous snapshot 6964798 using the comment pin in blkit.toml.

#### Scenario: Unpinned manifest
- **WHEN** a supported manifest does not specify a revision
- **THEN** Studio selects aa41751 regardless of the .bl namespace version

#### Scenario: Choose a revision
- **WHEN** a user selects the previous snapshot
- **THEN** the editor records its full commit in a single # bl-studio-revision comment
- **AND** editor validation uses that revision and jobs use it once the manifest is saved

#### Scenario: Unsupported manifest
- **WHEN** a manifest specifies a different package version, unknown revision or multiple pins
- **THEN** Studio reports a diagnostic instead of downloading or silently substituting a compiler

### Requirement: Source and job inputs
Studio SHALL use the same revision policy on both sides while allowing source checks without a project manifest.

#### Scenario: Missing manifest
- **WHEN** a project contains .bl sources without blkit.toml
- **THEN** the editor checks the source with the current snapshot
- **AND** a project build requires a saved manifest

#### Scenario: Related source files
- **WHEN** files share a namespace and version
- **THEN** Studio validates their declarations together
- **AND** other namespace or version groups are checked separately
