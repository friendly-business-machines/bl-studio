# project-jobs Specification

## Purpose
Run checks and generate Rust from a stable saved project while users continue editing in their browsers.

## Requirements

### Requirement: Account queue
The server SHALL queue jobs using the saved project snapshot at submission and process queued work in order, one job at a time per account.

#### Scenario: Unsaved changes
- **WHEN** the user tries to start a job with unsaved changes
- **THEN** the workbench asks the user to save first and does not submit the job

#### Scenario: Snapshot boundary
- **WHEN** the user saves more changes after submission
- **THEN** the running job still uses the saved files captured on submission
- **AND** rerunning creates a fresh snapshot

#### Scenario: Queue full
- **WHEN** the account has eight queued or running jobs across projects
- **THEN** the server refuses another submission

#### Scenario: Background execution
- **WHEN** a user leaves the page while work is queued
- **THEN** the server continues processing that work
- **AND** a job exceeding five minutes of execution fails with a timeout

### Requirement: Job lifecycle
The Jobs sidebar SHALL show the current project's jobs, state and logs and support cancellation, reruns and clearing completed entries.

#### Scenario: Cancel work
- **WHEN** a user cancels queued or running work
- **THEN** the entry is marked cancelled and cannot subsequently publish a successful result

#### Scenario: Clear history
- **WHEN** a user clears finished jobs
- **THEN** active work and entries in other projects remain

#### Scenario: Retention
- **WHEN** a new submission would exceed thirty retained account entries
- **THEN** the oldest inactive entry is evicted
- **AND** restarting the server clears the in-memory queue, history and downloads

### Requirement: Build outputs
Studio SHALL distinguish the fixed project smoke suite, source transpilation and optional native compilation.

#### Scenario: Project tests
- **WHEN** the user runs project tests
- **THEN** the worker checks manifest loading, program validation, transpilation and generated Rust syntax
- **AND** it does not execute user-authored test scripts

#### Scenario: Failed checks
- **WHEN** the worker receives a missing manifest or a BLKit validation error
- **THEN** the job fails and the log reports the problem without publishing an artifact

#### Scenario: Transpile
- **WHEN** a transpilation finishes successfully
- **THEN** the user can download generated Rust sources and a Cargo manifest pinned to the selected BLKit commit

#### Scenario: Compiler unavailable
- **WHEN** the server has no configured build runner
- **THEN** native compilation is unavailable while project tests and transpilation remain available

#### Scenario: Configured runner
- **WHEN** a compile job passes the fixed checks
- **THEN** the runner executes in the generated crate directory and a nonzero exit fails the job

#### Scenario: External extensions
- **WHEN** a project declares external extension dependencies
- **THEN** the worker fails with an unsupported-dependencies message
