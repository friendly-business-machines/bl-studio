# source-control Specification

## Purpose
Review and commit saved project changes using the server's Git checkout from a browser.

## Requirements

### Requirement: Working tree and index
Source Control SHALL distinguish in-memory drafts, saved working-tree changes and staged changes for the active repository.

#### Scenario: Save from Source Control
- **WHEN** the user saves an unsaved file in the sidebar
- **THEN** the file is written to the repository working tree without staging it

#### Scenario: Inspect changes
- **WHEN** the user selects a staged or unstaged file
- **THEN** Studio shows the corresponding diff, limited to the first 1,000 lines
- **AND** a new untracked file can be previewed as added content

#### Scenario: Stage and unstage
- **WHEN** the user stages a changed file and then unstages it
- **THEN** its saved edits return to the unstaged list

#### Scenario: Refresh
- **WHEN** the user refreshes Source Control
- **THEN** the displayed branch and file status reflect the server repository without replacing editor drafts

### Requirement: Reviewed commit
Studio SHALL require a non-empty message, staged changes and user confirmation to commit the reviewed index.

#### Scenario: Commit staged files
- **WHEN** the user confirms a message and the staged tree matches the previewed index
- **THEN** Git commits the staged contents and Studio refreshes status
- **AND** unstaged working-tree edits remain outside that commit

#### Scenario: Index conflict
- **WHEN** the index has changed since the staged files were reviewed
- **THEN** the server rejects the commit and asks the user to refresh and review again
