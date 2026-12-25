# editor-workbench Specification

## Purpose
Let users navigate files, process diagrams and conversations in one browser workbench with independent editor groups.

## Requirements

### Requirement: Workbench navigation
The GPUI workbench SHALL expose File, Edit, View, Diagram, Agent, Jobs and Help menus and a dedicated sidebar for each activity.

#### Scenario: Activity selection
- **WHEN** a user selects Explorer, Source Control, Jobs, Search or Agent Chats
- **THEN** that activity occupies the sidebar while the current editor stays open
- **AND** Explorer shows the project tree without an Outline panel or a separate Processes activity

#### Scenario: Activity names
- **WHEN** a user hovers over an activity icon
- **THEN** a tooltip identifies the activity

#### Scenario: Menu navigation
- **WHEN** a menu is open and the user presses arrow keys
- **THEN** left and right switch menus and up and down select enabled entries
- **AND** Enter invokes the selection and Escape dismisses the menu

### Requirement: Project search
Studio SHALL search the in-memory project in the sidebar and keep the file and symbol picker separate.

#### Scenario: Find in files
- **WHEN** the user opens Ctrl+Shift+F and enters a query
- **THEN** the sidebar groups matching paths and source lines by file, including unsaved text and ignoring ASCII case

#### Scenario: Follow a match
- **WHEN** the user selects a matching line
- **THEN** the editor reveals and highlights its first matching occurrence
- **AND** the sidebar retains the query

#### Scenario: Quick navigation
- **WHEN** the user opens Ctrl+P
- **THEN** a separate picker offers files and declarations

### Requirement: Editor groups
Studio SHALL allow nested horizontal and vertical splits with independent active tabs, diagram controls and source views over shared file contents.

#### Scenario: Split a document
- **WHEN** the user chooses Split right or Split down on a file
- **THEN** both groups display the file and focus moves to the new group
- **AND** edits appear in both groups without a save

#### Scenario: Open in the focused group
- **WHEN** a user focuses a group and opens a file from Explorer
- **THEN** the file is activated in that group without replacing the neighbour's selection

#### Scenario: Drag a tab
- **WHEN** a user drops a tab on a group edge
- **THEN** a group opens there with that tab
- **AND** dropping a tab in another group's centre instead moves it into that group

#### Scenario: Resize groups
- **WHEN** the user drags a divider
- **THEN** the adjacent regions resize
- **AND** double-clicking the divider restores equal sizes

#### Scenario: Last remaining tab
- **WHEN** only one tab remains in the only editor group
- **THEN** the workbench disables Close tab and keeps the document open

#### Scenario: Collapse a group
- **WHEN** a user closes the only tab in one of several groups
- **THEN** the neighbouring group expands and the underlying document or conversation remains available

#### Scenario: Join groups
- **WHEN** the user invokes Join all groups
- **THEN** one group retains the focused tab and combines open tabs without duplicates
