# BL Studio guide

[Back to BL Studio](../README.md) · [Run locally](#development-preview) · [Deploy](#server-deployment) · [Edit a project](#editing) · [Agent setup](#agent-chats) · [Jobs](#jobs)

BL Studio is a desktop and WebAssembly editor written in Rust for [BLKit experiment-01](https://github.com/friendly-business-machines/blkit/tree/experiment-01). The GPUI frontend uses GPUI Kit’s code editor and input controls, a custom BL syntax highlighter and a GPUI drawing surface for the process diagram.

## Hosted web app

Users need a browser with WebGPU or WebGL2. The deployment runs a Rust server, Git and optionally Codex. The browser runs the Rust/GPUI editor through WebAssembly. No desktop helper, Git installation or filesystem access is required on a browser user's machine.

A new account starts with a private order approval project. **File → New project** creates a separate repository. **File → Import project folder** uploads the selected folder’s `.bl` files and root `blkit.toml` into a new repository with an initial commit. It excludes hidden directories, `target` and prior Git history. **File → Open project** switches projects. The last opened project is remembered on the server.

**Save** writes the current file to the server. Edits, including applied agent changes, stay in memory until saved. A dot on the file tab marks unsaved changes. If someone saved a different version from another tab, Save refuses to overwrite it. Export a ZIP before reopening the project to reconcile changes. ZIP includes all editor files, including unsaved edits, and omits Git metadata.

### Source Control

Choose **View → Source Control** or the branch icon on the left. Save each unsaved file using its disk icon, click a changed path to review its diff, then use **+** to stage or **−** to unstage. Enter a message and confirm **Commit staged**. The server checks the index against the version last shown. Refresh updates Git status. Reopen the project to reload source from the server.

![Source Control with a staged agent change](source-control.png)

The prototype supports multiple independent accounts. Each has private repositories, an active project, a separate agent profile and its own Git and chat request locks. There is no project sharing, simultaneous co-editing, remote clone, pull or push. Diff previews show up to 1,000 lines. JSON requests use Axum’s default body limit.

### BLKit compatibility

The web editor, native Rust library and job server bundle two pinned [experiment-01](https://github.com/friendly-business-machines/blkit/tree/experiment-01) snapshots. BLKit has no official release in this window. Both commits declare the same package version, `0.1.0`. The namespace version in a `.bl` file has a separate meaning.

| Snapshot | Role |
| --- | --- |
| [aa41751](https://github.com/friendly-business-machines/blkit/commit/aa41751e20765f73f93cc3e2492ba4b858e8f871) | Default for unpinned projects |
| [6964798](https://github.com/friendly-business-machines/blkit/commit/6964798187067b4eeceb3389edfd6e7171d6c079) | Previous snapshot |

Click the revision in the status bar or choose **Jobs → Choose BLKit revision**. Save the resulting `blkit.toml` and commit it to keep the same revision across checkouts. Studio records the full commit in a comment that BLKit accepts.

```toml
# bl-studio-revision: 6964798187067b4eeceb3389edfd6e7171d6c079
[project]
name = "order-service"
blkit = "0.1.0"
build_target = "crate"
```

Both the editor and server use [the same resolver](../src/revision.rs). An unsupported pin or package version produces a diagnostic. Without a manifest the editor uses the current snapshot for source checks. Jobs need a manifest, which the revision picker can create. To roll the window forward, update both Cargo manifests and lockfiles, the shared resolver, and the compatibility tests. No project can request a runtime compiler download. Cargo fetches the pinned crates when building Studio. The [native desktop apps](releases.md#desktop) includes the same revision window.

### Jobs

Open the clock icon or **View → Jobs**. Save outstanding edits before starting a job. Studio blocks submission while a file is dirty. A job runs against a snapshot of saved files. The queue runs one job per account at a time across projects. The sidebar lists jobs for the current project. Expand a row for logs, cancel active work, rerun with the latest saved sources or clear finished rows. Jobs continue when the page closes. The server keeps up to eight active jobs and the last 30 entries per account in memory. History, queued work and generated downloads expire on server restart. Each running job has a five-minute limit.

- **Project tests** runs a fixed smoke suite covering manifest loading, BLKit validation, transpilation and Rust syntax checks. It does not execute project-authored code or custom test suites.
- **Transpile to Rust** also produces a downloadable source ZIP with a manifest pinned to the corresponding BLKit Git revision. It excludes cached dependencies. Building that ZIP elsewhere requires Cargo and access to its dependencies.
- **Compile library** on desktop uses local Cargo after confirmation. The generated library uses the pinned Git revision. [Install optional tools](releases.md#optional-tools) and only compile trusted projects. On a server the job runs the configured build runner against the generated crate. The button is disabled until the operator sets `BL_STUDIO_BUILD_RUNNER` to an absolute executable path. The server invokes the runner with no arguments in the generated crate directory. Success means a zero exit status. The worker retains the build log and deletes the scratch directory.

![Jobs and a completed transpilation](jobs.png)

For trusted development only, set `BL_STUDIO_BUILD_RUNNER="$PWD/scripts/compile-example.sh"` before starting the server. This example uses `cargo build --offline --lib`, the local BLKit source checkout and cached dependencies. For hosted compilation provide an isolated runner with a preloaded Rust toolchain, both BLKit snapshots, cached dependencies, and resource limits. The operator must arrange subprocess cleanup on cancellation. Keep native compilation disabled without this isolation. Projects with external extension dependencies are unsupported by this worker.

### Server deployment

For a [release installation](releases.md#server), use the embedded executable or container. For a development checkout, build the app as described below. Run one backend process on a Linux server with Git installed and a persistent, private, case-sensitive data directory outside the static site. The development build locates `dist/` relative to its build-time manifest directory.

```sh
export BL_STUDIO_ORIGIN=https://studio.example.org
export BL_STUDIO_WORKSPACES=/var/lib/bl-studio
cargo run --locked --manifest-path server/Cargo.toml
```

The backend listens on loopback on the server. Put an authenticating HTTPS reverse proxy on that host. The proxy must authenticate every request, preserve the public Host, strip client-supplied identity and set `X-BL-User` to a stable account ID. Restrict direct backend access to the trusted proxy. The Rust server trusts this header in hosted mode and checks the public Host and Origin on API calls. IDs are 1–100 ASCII letters, digits, dots, underscores, hyphens or @, with no initial dot. Avoid reassigning IDs.

[Example Caddy configuration](../deploy/Caddyfile.example) uses [Caddy basic authentication](https://caddyserver.com/docs/caddyfile/directives/basic_auth) and [reverse proxy header replacement](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy). Replace the example domain and accounts. Generate one password hash per account with `caddy hash-password` and supply the hashes to Caddy through the named environment variables. The example leaves TLS and sign-in to Caddy. An existing identity-aware proxy can provide the same interface.

```text
$BL_STUDIO_WORKSPACES/users/<account>/
    current
    projects/<project>/.git/
    projects/<project>/processes/…
    codex/
```

Protect and back up this directory. The Codex profile can contain credentials. This is a single-server prototype with application-level user separation. It has no self-service account provisioning, quota management, or distributed locking. Run it under a dedicated service account. Do not expose development mode as a shared service.

## Development preview

Use Git, a recent Rust toolchain, the wasm32 target, a native C toolchain and wasm-bindgen CLI 0.2.131. The first build downloads dependencies including BLKit from GitHub. Use a browser with WebGPU or WebGL2.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
./build.sh
cargo run --locked --manifest-path server/Cargo.toml
```

With `BL_STUDIO_ORIGIN` unset, the preview uses one `developer` account under `server/data/development/` by default. Open [127.0.0.1:8080](http://127.0.0.1:8080) using the exact address printed by the server. Set `BL_STUDIO_PORT` to change the port. Run `./build.sh --gpui-only` to rebuild just the main UI and refresh the browser.

With mise, the project configuration supplies Rust and Zig for the build and Node and OpenSpec for specification work. Skip the Cargo install step if the matching wasm-bindgen CLI is available.

```sh
mise trust
mise install
mise exec -- cargo install wasm-bindgen-cli --version 0.2.131 --locked --root target/tools
mise run dev
```

## Agent chats

Click **Agent Chats** on the activity bar to open the full conversation list. Use **Agent → New chat** or **+** beside **Agent Chats**. Each conversation opens in an editor tab. The sidebar lists conversations and shows drafts, pending requests and proposals. Close a chat tab and reopen it from the list to resume it. Changing projects or reloading the page clears chats and unsent drafts.

![Agent conversation in its own tab](chat.png)

Desktop users can [set up Codex and sign in](releases.md#optional-tools) under **Help → Desktop tools**. The desktop app or Rust server launches [Codex CLI](https://developers.openai.com/codex/cli/) when a message is sent. Development used version 0.180.0. Editing, Git and export work without Codex.

### OpenAI with ChatGPT

In the development preview, run `codex login status` in the server environment. If necessary, run `codex login` and choose **Sign in with ChatGPT**. Eligible plans have usage limits and API billing is separate. See [OpenAI authentication](https://developers.openai.com/codex/auth/).

In hosted mode the server uses a separate file-backed `CODEX_HOME` under each account’s `codex/` directory. An administrator must arrange sign-in for each account there before OpenAI chat is available. The app has no hosted browser sign-in flow for Codex. The CLI does not use the development account’s login in hosted mode.

1. In the chat tab, select **OpenAI**. The CLI supplies the model default. Set `BL_STUDIO_OPENAI_MODEL` before starting the server to override it.
2. Try “Rename check_order to verify_order in order_approval.bl and update all references.”
3. Open **Review edits** to inspect the source changes and BLKit validation results. Apply or discard the whole proposal. The diagram, source and properties refresh together. The toolbar’s Undo restores all affected files.
4. Save affected files in Source Control before staging changes.

![Reviewing a proposed rename before applying it](review.png)

### Local providers

Run Ollama or LM Studio on the server with a Codex-compatible model that supports structured output. Set `BL_STUDIO_LOCAL_MODEL` to the installed model ID before launching the server. Choose the corresponding provider below the chat input. Switching providers starts a fresh conversation once a thread has messages. The bridge uses the CLI’s local provider defaults and ignores the user configuration file for each request.

### What is sent and changed

Sending a message shares the last 12 messages in the selected thread, active path, BLKit diagnostics and **all loaded .bl files** with the selected provider. The manifest contents are excluded. Credentials stay with the CLI. The server accepts one chat request per account at a time and times out after 150 seconds.

The server requests [structured output](https://developers.openai.com/codex/noninteractive/) from an ephemeral, read-only Codex invocation in a temporary directory. The response contains a message and ordered text replacements. The editor stages them against a snapshot, requires unique matches in existing BL files, and checks for intervening edits before applying. Any mismatch rejects the entire proposal. Review diagnostics before accepting changes. You can explicitly accept a draft that still has validation errors.

## Editing

Explorer, Source Control, Jobs, Search and Agent Chats each use the full sidebar. Hover over an activity bar icon to see its name. Switching sections leaves the active editor tab open. **Ctrl+Shift+F** opens project search in the sidebar. Search examines filenames and source lines, including unsaved changes. Click a result to reveal its first match. The query stays in the sidebar as you navigate. **Ctrl+P** opens the separate file and symbol picker.

![Project search results in the sidebar](search.png)

- Click a node to inspect its properties. Press Enter or leave a field to apply an ID or expression change. Click a flow to edit its condition. Use **+** to insert a step on a flow. Use the link tool to connect nodes. Edit bindings and advanced declarations in Source.
- Drag nodes or the background, zoom with the wheel and reset positions with the layout button. Layout changes are temporary.
- The File menu manages projects. The Explorer adds individual files. Ctrl+P finds files and declarations. Click the process name in the breadcrumb or use **Diagram → Go to process** to switch processes.
- To migrate an earlier browser workspace, open the original development preview’s `/classic/` page on the same browser origin, export the ZIP, extract it and import the folder. The hosted app never automatically uploads old browser storage.

### Split editors

Use **View → Split right** (<kbd>Ctrl</kbd> + <kbd>\</kbd>) or **View → Split down** (<kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>\</kbd>), or use the two split buttons on the tab bar. Each group has its own tabs and view controls. To see the diagram and source side by side, split right, then choose **View → Source only** on the right and **View → Diagram only** on the left. Edits update both views immediately.

- Click inside a group before opening a file from Explorer. The purple line marks the active tab in the focused group.
- Drag a tab to the edge of a group to split it, or to the middle of another group to move it there. A chat moves with its draft.
- Drag a divider to resize the groups. Double-click it for equal sizes.
- Close the last tab in a group to collapse it, or use **View → Join all groups** to bring all tabs together. Opening a project or reloading the page resets the layout.

![Diagram and source in separate editor groups](split.png)

## Simulate a process

Choose a process in the breadcrumb and click **Simulate**, or use **Diagram → Simulate process**. The right panel shows the fields declared by the start event. Studio suggests example values that you can replace. It uses the current project in memory, including unsaved edits.

1. Open `processes/order_approval.bl` in the example project. Enter `5000` for **amount**, select **true** for **priority**, and click **Run simulation**. The process takes the automatic route. The result is `approved = true`.
2. Select **Check order** on the canvas or in the trace to inspect the inputs, rule and output. Follow the numbered steps with the arrows. Use **Replay from start** on the final step to watch the route unfold. Pause or select another step at any time.
3. Choose **Edit inputs** and set **priority** to **false**. Run it again. At **Manual review**, choose an answer and click **Continue run**. The result reflects the answer you supplied.
4. Select **Exit simulation** to return to editing. Changing project content clears existing traces.

![Order approval waiting for a manual response](simulation.png)

This is a local preview of supported BLKit flows. Studio parses and validates with the project's pinned compiler and evaluates the following constructs in Rust in the browser. It does not compile a service, call external systems, save answers or enqueue a server job.

- Single-start sequential flows, port bindings, XOR conditions and fallback routes, human input requests, end and terminal events. A `pause_for` records the duration and skips the wait.
- Number, Bool, String, enum and record inputs. Decisions support basic arithmetic, comparisons, Boolean logic, record fields, contexts and single-output FIRST and UNIQUE tables.
- The preview stops on unsupported constructs, including parallel branches, joins, subprocesses, external tasks, repetitions and multi-instance nodes. Each run is limited to 256 steps. For full runtime behaviour, test the compiled BLKit project.

## Implementation and scope

- [GPUI](https://github.com/zed-industries/gpui) 0.3.0 through [GPUI Kit](https://github.com/longbridge/gpui-kit) 1.1.0 runs single-threaded in the browser. JavaScript is limited to wasm-bindgen bindings and module initialization. The development build includes a standalone legacy SVG editor under `/classic/`. It uses browser storage and has no server project, Git or agent integration.
- The editor groups declarations by namespace and version. It reports semantic errors against the first file in a group. Jobs provide the full BLKit manifest check and project transpilation.
- The visual editor targets peer declarations and `process` blocks with `flow` statements. Inserting a task or gateway may require completing bindings or routes in Source.
- The example decision and approval files are adapted from [BLKit examples](https://github.com/friendly-business-machines/blkit/tree/6964798187067b4eeceb3389edfd6e7171d6c079/examples). Font subsets come from the GPUI Kit web gallery. Font and Lucide licenses are in `src/studio/fonts/OFL.txt`, `src/studio/LICENSE-LUCIDE` and `public/fonts`.

## Checks

Run `mise run check` to validate the [OpenSpec requirements](../openspec/specs) and run the Rust checks below. Use `mise run spec-check` for strict validation of specifications and change records alone.

```sh
cargo test --locked
cargo test --manifest-path server/Cargo.toml --locked
cargo fmt --check
cargo fmt --manifest-path server/Cargo.toml --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --release --target wasm32-unknown-unknown --features gpui -- -D warnings
cargo clippy --locked --release --target wasm32-unknown-unknown --no-default-features -- -D warnings
cargo clippy --manifest-path server/Cargo.toml --locked --all-targets -- -D warnings
```
