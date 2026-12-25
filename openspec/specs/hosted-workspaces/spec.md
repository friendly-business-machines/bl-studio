# hosted-workspaces Specification

## Purpose
Give each account a persistent place to manage BL projects in the browser while keeping unsaved drafts under the editor's control.

## Requirements

### Requirement: Account boundary
The hosted server SHALL scope project repositories, active project, agent profile and queue to the account supplied by its authenticating proxy.

#### Scenario: Hosted session
- **WHEN** a hosted API request has a missing, invalid or repeated X-BL-User header
- **THEN** the server rejects the request

#### Scenario: Origin check
- **WHEN** the request Host or Origin differs from the configured origin or X-BL-Studio is missing
- **THEN** the API rejects the request

#### Scenario: Independent accounts
- **WHEN** two accounts create projects with the same name
- **THEN** each account sees its own files and Git history
- **AND** a workspace identifier belonging to the other account cannot be used to save files

#### Scenario: Local development
- **WHEN** the server starts without BL_STUDIO_ORIGIN
- **THEN** it uses the developer account under the development data directory

### Requirement: Project lifecycle
Studio SHALL open the last selected project for an account and support creating, importing and switching projects.

#### Scenario: First visit
- **WHEN** an account opens the editor for the first time
- **THEN** Studio creates the order-service example as a private Git repository on main

#### Scenario: New project
- **WHEN** a user creates a project with an unused valid name
- **THEN** the project opens with a manifest and a workflow linking a start event to an end event

#### Scenario: Cancel a switch
- **WHEN** opening a project would discard dirty files or chats and the user declines confirmation
- **THEN** the workbench keeps the current project and its drafts

#### Scenario: Open another project
- **WHEN** a user opens another existing project
- **THEN** Studio loads that repository's files and resets the previous tabs, chats and undo history
- **AND** a subsequent default open returns the newly selected project

#### Scenario: Existing name
- **WHEN** an import targets an existing project name
- **THEN** the server rejects it and preserves the existing project

### Requirement: Explicit import and export
Studio SHALL import supported files through explicit user selection and export the editor's current project as a ZIP.

#### Scenario: Folder import
- **WHEN** a selected folder contains nested .bl files, a root blkit.toml, Git metadata, hidden directories and target output
- **THEN** the new repository contains the .bl source paths and root manifest outside hidden and target directories
- **AND** it begins with a fresh initial commit

#### Scenario: Add individual files
- **WHEN** a user adds files that conflict with a loaded path
- **THEN** Studio rejects the addition without replacing that file

#### Scenario: Export a draft
- **WHEN** the editor contains unsaved changes and the user downloads a project ZIP
- **THEN** the archive includes the current file contents and paths without repository metadata

#### Scenario: Legacy workspace
- **WHEN** a user needs files from the optional classic editor
- **THEN** the user can export them from browser storage and import the extracted folder into a hosted project

### Requirement: Explicit saving
Studio SHALL keep unsaved edits in browser memory and compare each save with the file version originally loaded or last saved.

#### Scenario: Save one file
- **WHEN** two files are dirty and the user saves one
- **THEN** the server working tree receives that file
- **AND** the other file remains unsaved

#### Scenario: Concurrent save
- **WHEN** the server copy has changed since the editor loaded it
- **THEN** the save fails without overwriting the newer server copy
- **AND** the user's draft remains available for export
