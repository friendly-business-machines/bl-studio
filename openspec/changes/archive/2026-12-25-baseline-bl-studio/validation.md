# Baseline validation

Checked on 25 December 2026 against the local BL Studio prototype on the prototype branch, including its uncommitted application files. The baseline covers eight capabilities, 23 requirements and 88 scenarios. The count describes specification coverage. It does not count individual automated tests.

## Results

- OpenSpec 1.13.2 accepted the change in strict mode. The apply checklist records the completed validation work.
- `mise run check` passed 23 library tests, two workbench integration tests and five server tests. Formatting and Clippy passed for the editor, both WebAssembly configurations and the server.
- A Chromium run used WebGL2 with software rendering, a temporary development workspace and the bundled order-service example. The browser reported no page errors. The chat route returned a recorded structured proposal. No live provider was contacted.
- The review corrected the initial description of job submission. The workbench blocks dirty projects. After submission, later saves cannot alter the queued snapshot. The application required no behaviour changes.

## Evidence by capability

Paths are relative to the repository root. Rust tests cover the named cases. Browser observations and inspection fill in different parts of each capability.

| Capability | Automated evidence | Browser observation or code review |
| --- | --- | --- |
| Hosted workspaces | `server/src/main.rs` tests identity and origin handling. `server/src/git.rs` exercises separate accounts, persistence, import and save conflicts. `tests/workbench.rs` reads unsaved edits back from a ZIP. | The first browser open loaded the example. Reviewed selection filters in `src/browser.rs`, confirmation in `src/studio/control.rs`, and local migration in `src/web/events.rs`. |
| Editor workbench | `src/tabs.rs` tests deduplication, close semantics, nested splits, resize, removal and drop zones. | Opened the diagram and source side by side, closed a group, searched for check_order, split a draft chat and dragged it back. Reviewed keyboard and activity handling in `src/studio/menu.rs` and `view.rs`. |
| Process editing | `src/model.rs` and `src/graph.rs` test multi-file references, rename collisions, literal preservation, incomplete input and conditional insertion. | Applying a recorded rename updated the adjacent diagram. Undo restored the original label. Inspected property commits, connection and flow deletion in `src/studio/mod.rs` and `actions.rs`. |
| BLKit compatibility | `tests/workbench.rs` checks absent, switched, invalid and duplicate pins. `src/model.rs` verifies distinct validators. `server/src/jobs.rs` generates packages for both pins. | Inspected `src/revision.rs` and the revision picker for the distinction between an in-memory selection and the saved manifest. |
| Source control | The temporary repository tests in `server/src/git.rs` exercise save, diff, stage, unstage, stale index rejection, commit and independent history. | Inspected sidebar sections, status refresh and commit confirmation in `src/studio/control.rs` and `actions.rs`. |
| Agent chats | `src/agent.rs` tests request scope, atomic multi-file edits and rejection of ambiguous and stale proposals. `tests/workbench.rs` exercises an accepted policy change before saving. | Reviewed the recorded proposal in a split tab and applied and undid it. Inspected the provider choices, profile, concurrency and timeout paths in `src/studio/chat.rs` and `server/src/main.rs`. |
| Project jobs | `server/src/jobs.rs` tests queue capacity, project scoping, cancellation, clearing and the two pinned worker outputs. | Reviewed the dirty-file guard in `src/studio/jobs.rs` and the snapshot, scheduling, retention, timeout, artifact and build runner paths in `server/src/jobs.rs`. |
| Process simulation | `src/simulation/tests.rs` covers both routes, bindings, records, enums, tables, timers, multiple processes, bad numbers and unsaved changes. | Entered 5000 with priority enabled, replayed and paused the automatic route, then disabled priority and answered the review prompt. The replay finished on the same screen. Inspected unsupported cases and bounds in `src/simulation/engine.rs`. |

## Reproduce the browser checks

1. Start the [development preview](../../../../docs/guide.md#development-preview) with a fresh temporary workspace. Use the example project without saving changes.
2. Open **View → Split right**. Show the diagram on the left and the source on the right. Close the second group. Search for `check_order` in the sidebar.
3. Open Agent Chats and start a draft. Split it to the right. With a configured provider or a recorded reply, review the rename from `check_order` to `verify_order`. Apply it and undo it. Check the diagram after both actions.
4. Follow the [simulation walkthrough](../../../../docs/guide.md#simulate-a-process). Confirm invalid numbers can be corrected and replay reaches the original result.

## Limits

The checks did not deploy an authenticating proxy, sign into live providers, run a native compilation service or wait for real timeout expiry. The legacy migration path was reviewed in code. The browser checks are representative journeys, separate from the committed Rust tests.
