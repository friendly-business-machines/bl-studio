# process-simulation Specification

## Purpose
Explore how example data drives a selected process and inspect a replayable execution trace without starting a service.

## Requirements

### Requirement: Local simulation setup
Studio SHALL use the selected process and current in-memory sources with the project's pinned BLKit parser and validator to prepare a browser-local simulation.

#### Scenario: Start data
- **WHEN** the user chooses Simulate on a process with a single start event
- **THEN** the panel offers fields based on its declared outputs, including Number, Bool, String, enums and nested record fields
- **AND** a start with no ports can run without values

#### Scenario: Input error
- **WHEN** the user enters an invalid Number
- **THEN** the form identifies the invalid field and permits correction

#### Scenario: Unsaved source
- **WHEN** a user simulates after editing a decision without saving
- **THEN** the new rule determines the preview without saving files or creating a server job

### Requirement: Step evaluation
The simulator SHALL follow sequential flows, carry data through bindings and evaluate literal decisions, contexts, single-output FIRST and UNIQUE tables, and XOR routes with fallback.

#### Scenario: Automatic approval
- **WHEN** order_approval receives amount 5000 and priority true using the bundled example
- **THEN** check_order produces needs_review false and the fallback leads to auto_approve
- **AND** completed receives approved true

#### Scenario: Human review
- **WHEN** the same order has priority false
- **THEN** the run pauses at manual_review and displays its prompt
- **AND** supplying approved false and continuing yields approved false at completed

#### Scenario: Table and context
- **WHEN** the bundled quote process receives amount 100.0001
- **THEN** the FIRST table matches its rule and the context returns 5
- **AND** amount 100 instead returns the default 2

#### Scenario: Timed wait
- **WHEN** execution reaches a pause_for step
- **THEN** the trace records the duration and execution proceeds without waiting for real time

#### Scenario: Unsupported execution
- **WHEN** the simulator encounters an unsupported task, join, parallel split, repetition, multi-instance node or unsupported expression
- **THEN** the preview reports a limitation instead of inventing a result

#### Scenario: Execution limit
- **WHEN** a run would need a 257th step
- **THEN** the simulator stops and reports the step limit

### Requirement: Trace inspection
Studio SHALL show execution order, the selected step and the traversed route on the diagram together with the corresponding trace details.

#### Scenario: Inspect a decision
- **WHEN** the user selects an executed decision on the diagram or in the trace
- **THEN** the panel shows its inputs, outputs and evaluation details
- **AND** unused nodes are dimmed and the current step is distinguished from prior steps

#### Scenario: Replay
- **WHEN** the user starts replay at the end of a completed run
- **THEN** the view returns to the first step and advances automatically through the recorded steps
- **AND** the user can pause, step in either direction or resume from the selection

#### Scenario: Try another case
- **WHEN** the user chooses Edit inputs
- **THEN** the previous start values are available for revision and another run

#### Scenario: Invalidate a trace
- **WHEN** the project contents change
- **THEN** Studio clears the previous simulation trace
