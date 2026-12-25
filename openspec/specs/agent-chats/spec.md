# agent-chats Specification

## Purpose
Let users ask an optional model about the project and review proposed changes before modifying any files.

## Requirements

### Requirement: Conversation tabs
Studio SHALL list conversations in Agent Chats and open each conversation in a dedicated editor tab.

#### Scenario: Resume a chat
- **WHEN** the user closes a chat tab and reopens it from the list in the same project session
- **THEN** the conversation and its unsent draft remain available

#### Scenario: Split a chat
- **WHEN** a user splits the active chat to the right
- **THEN** the new group contains the chat with its draft and the original group shows its context file

#### Scenario: Project boundary
- **WHEN** a user opens another project or reloads the application
- **THEN** the old conversation history and drafts are no longer in the workbench

### Requirement: Provider requests
Studio SHALL offer OpenAI, Ollama and LM Studio via the server Codex bridge and send the selected provider the project context for each message.

#### Scenario: Request scope
- **WHEN** a user sends a message in a thread with more than twelve messages
- **THEN** the request contains the latest twelve messages, active path, diagnostics and all loaded .bl sources including unsaved edits
- **AND** it excludes the manifest contents

#### Scenario: Change provider
- **WHEN** the user selects another provider in a thread that already has messages
- **THEN** Studio starts a new conversation with that provider

#### Scenario: Account request limit
- **WHEN** an account already has a chat request in progress
- **THEN** the server refuses another simultaneous request from that account
- **AND** a request exceeding 150 seconds returns a timeout

#### Scenario: Unavailable provider
- **WHEN** hosted OpenAI chat lacks an account login
- **THEN** the server reports the connection problem and project editing remains available

### Requirement: Atomic proposal review
Studio SHALL stage ordered text replacements on a copy of the request snapshot and require an explicit decision before applying the proposal.

#### Scenario: Invalid replacement
- **WHEN** a replacement targets a missing or non-BL file or the search text is empty, missing or ambiguous at that step
- **THEN** the whole proposal fails without changing the project

#### Scenario: Review proposed edits
- **WHEN** a valid replacement set is returned
- **THEN** Studio shows the proposed changes and BLKit diagnostics before applying them
- **AND** discarding the proposal leaves the project unchanged

#### Scenario: Changed workspace
- **WHEN** any file differs from the request snapshot when the user applies the edits
- **THEN** Studio refuses the stale proposal without applying any edits

#### Scenario: Accept changes
- **WHEN** the user accepts a current proposal, including one with validation diagnostics
- **THEN** all replacements update the shared in-memory files and derived diagrams together
- **AND** one Undo restores the previous files and Save remains explicit
