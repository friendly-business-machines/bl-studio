# Proposal

## Why

BL Studio already has working user journeys across a browser editor and a multi-user server. A baseline gives future changes a place to describe exactly which behaviours they preserve or replace.

## What Changes

- Capture the current GPUI prototype as the first OpenSpec specifications.
- Apply this change by checking each capability against the implementation, tests and representative browser journeys. Record the evidence and any gaps.
- Pin the development CLI and expose repeatable checks through mise.

## Capabilities

### New Capabilities

- `hosted-workspaces` covers identity, project lifecycle, import, save conflicts and export.
- `editor-workbench` covers menus, sidebar search, tabs and split groups.
- `process-editing` covers source, diagrams, properties, diagnostics and undo.
- `blkit-compatibility` covers revision selection and the supported snapshots.
- `source-control` covers server Git status, diff, staging and commits.
- `agent-chats` covers conversations, provider context and reviewed edits.
- `project-jobs` covers saved snapshots, queues, cancellation and generated artifacts.
- `process-simulation` covers typed example data, local evaluation, human responses and replay.

### Modified Capabilities

None. The initial inventory was empty.

## Impact

The change adds specifications, validation records and developer tooling. Application code, file formats, server APIs and deployed data stay unchanged. The optional legacy editor is covered at the migration boundary. A packaged desktop app and future BLKit releases are outside this baseline.
