# Design

## Context

BL Studio is a Rust GPUI workbench running in WebAssembly with an Axum backend. This baseline describes the working tree on 25 December 2026. The initial Git commit alone does not contain the prototype. The sample order service is the shared example for interactive checks.

## Goals / Non-Goals

Capture stable user journeys, data ownership and failure behaviour. Make future changes reviewable against a small set of capability documents. Keep runtime behaviour and project data unchanged. The classic development build has a migration path but is outside the GPUI feature set. No released desktop target, remote Git operations, shared project editing or production deployment is assumed.

## Decisions

### Separate the states that can diverge

The browser's project is the source for diagrams, tabs, search, proposal review, ZIP export and simulation. Save compares the editor's original contents with the server file. Git then distinguishes the working tree from the staged tree. Jobs snapshot saved files when submitted. Tests must distinguish these states to detect a stale write, accidental save or job using the wrong inputs.

### Use behavioural boundaries

The workbench controls navigation. Process editing owns changes to source. Simulation reads source and produces a disposable trace. Chat proposes changes against a snapshot. Keeping these contracts separate lets a change to a keyboard shortcut leave the simulation engine specification untouched.

### Preserve the compatibility window

Two Git snapshots declare the same BLKit package version. The shared manifest resolver selects one of the bundled compilers. Record explicit pins and representative examples, so the next change to that window has an observable acceptance test.

### Validate in place

Use the spec-driven schema with ADDED requirements because the inventory was empty. During apply, inspect each capability against the code and run the suites and selected UI journeys. Record the evidence in validation.md and mark tasks complete only after review. Archive the change to publish the eight capabilities as the starting point for later deltas.

## Risks / Trade-offs

- Specifications derived from existing code can entrench incidental behaviour. Keep specific limits where users can observe them and avoid renderer coordinates or private function signatures in requirements.
- OpenSpec validation checks artifact structure. Rust tests and browser observations supply behavioural evidence. Record checks that rely on inspection separately.
- A local browser and fixture replies cannot establish provider availability, reverse proxy deployment or native runner isolation. Those remain environment-dependent.
