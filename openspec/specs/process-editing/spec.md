# process-editing Specification

## Purpose
Keep the process diagram, properties and editable BL source consistent while allowing incomplete work to be corrected.

## Requirements

### Requirement: Coordinated views
Studio SHALL derive the current diagram from the selected process and related declarations and offer diagram, source and combined views.

#### Scenario: Select a process
- **WHEN** the user picks a process via the breadcrumb or Diagram menu
- **THEN** the editor displays that process's flows and connected nodes

#### Scenario: Inspect a node
- **WHEN** the user selects a node declared in the active file
- **THEN** properties describe that node and the source view reveals its declaration

#### Scenario: Source change
- **WHEN** an edit changes the current process flows
- **THEN** the diagram reflects the current source without a save

#### Scenario: Incomplete edit
- **WHEN** a source change introduces a BLKit diagnostic
- **THEN** the editor keeps the text editable and reports the problem
- **AND** correcting the source refreshes the diagnostics

### Requirement: Semantic edits
Studio SHALL apply supported property and diagram operations to the underlying .bl text.

#### Scenario: Rename a declaration
- **WHEN** a user changes a node ID to an unused valid identifier and confirms it
- **THEN** the declaration and references in the related sources change together
- **AND** unrelated string literals remain intact

#### Scenario: Reject a collision
- **WHEN** a proposed ID conflicts with an existing declaration
- **THEN** Studio reports the error and leaves the sources unchanged

#### Scenario: Change logic
- **WHEN** a user confirms an edited literal expression or route condition
- **THEN** the corresponding source text changes and validation runs again

#### Scenario: Insert a step
- **WHEN** the user inserts a supported node on a conditional flow
- **THEN** the original route condition is preserved on the path into the new step
- **AND** the new step leads to the former destination

#### Scenario: Delete a flow
- **WHEN** a user deletes a selected flow in Properties
- **THEN** the editor removes the flow statement and refreshes the diagram and diagnostics

#### Scenario: Connect nodes
- **WHEN** the user connects a selected node to another node
- **THEN** Studio inserts the corresponding flow in the selected process

### Requirement: Edit history and layout
Studio SHALL undo and redo project edits together while treating diagram placement as temporary view state.

#### Scenario: Project undo
- **WHEN** a single accepted operation changed several files and the user invokes Undo
- **THEN** all affected files and their derived views return to the previous state
- **AND** Redo reapplies the operation

#### Scenario: View-only changes
- **WHEN** the user moves a node, pans, zooms or resets layout
- **THEN** file contents remain unchanged
