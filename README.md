<p align="center">
  <img src="public/mark.svg" width="72" height="72" alt="">
</p>

<h1 align="center">BL Studio</h1>

<p align="center">
  <strong>Draw a business process. Edit the rules. Keep it all in <code>.bl</code>.</strong>
</p>

<p align="center">
  <a href="docs/releases.md">Install BL Studio</a> ·
  <a href="examples/processes/order_approval.bl">Read the example</a> ·
  <a href="docs/guide.md">Studio guide</a> ·
  <a href="https://github.com/friendly-business-machines/blkit/tree/experiment-01">Explore BLKit</a>
</p>

[![BL Studio showing the order approval diagram, the selected decision’s properties, and its .bl source](docs/preview.png)](docs/preview.png)

**BL Studio is the desktop and browser companion to [BLKit](https://github.com/friendly-business-machines/blkit/tree/experiment-01).** It gives the people who define a business process a way to see how it works, change a decision, and review exactly what will go into the software.

The diagram, properties panel, and source editor all work on the same `.bl` files. Those are the files you commit to Git and the files BLKit turns into Rust.

## Should a priority order worth 5,000 skip review?

In the [sample order service](examples/), it does. Follow the diagram from **Order received** to **Check order**. Select that decision and you’ll see the rule that sends an order to **Manual review**.

Suppose the policy changes. Every order over 1,000 now needs approval, including priority orders. Edit **Literal expression** in the properties panel and the change appears in [`order_approval.bl`](examples/processes/order_approval.bl).

```diff
-    expression amount > 1000 and not priority;
+    expression amount > 1000;
```

That priority order now takes the **Yes** branch to **Manual review**. The diagram shows where the order goes. The one-line diff shows why.

## Follow an order through the process

Click **Simulate** and try the same order with and without priority. The diagram highlights each step. Click a decision to see its inputs, rule, and output. When the process asks for approval, answer it yourself and follow the result to the end.

[![The simulation pauses for human input on the manual review route](docs/simulation.png)](docs/guide.md#simulate-a-process)

[Simulation](docs/guide.md#simulate-a-process) runs on your device against your current edits. You can replay a supported flow before you save or compile it.

## Start with a blank project or bring your own

**File → New project** gives you a start event, an end event, and a flow between them. Insert a task on the flow, connect another step, or add a decision in Source. BLKit checks your edits as you work.

Already have a project? **File → Open Git folder** edits a local checkout on Linux, Windows or macOS. In the browser, **File → Import project folder** brings your `.bl` files and `blkit.toml` into a new server repository. Use [project search](docs/search.png) to trace a decision across files, then jump straight to the matching line.

Keep the process diagram in one editor group and the source or an agent chat in another. [Split the workspace](docs/guide.md#split-editors) from the View menu or drag a tab to an edge.

## Ask an agent to make the edit

Open **Agent Chats** and start a conversation in its own tab. Try this on the example project.

> Rename `check_order` to `verify_order` and update every reference in the process.

Inspect the proposed edits and BLKit diagnostics before you apply them. The diagram, properties, and source update together. One undo restores every affected file.

[![Reviewing an agent’s proposed rename across the decision, flows, and bindings](docs/review.png)](docs/review.png)

Agents are optional. [Configure a provider](docs/guide.md#agent-chats) to use OpenAI through Codex, Ollama, or LM Studio. Sending a message shares all loaded `.bl` files with the selected provider.

## From a saved change to a Rust crate

| In Studio | What you can do |
| --- | --- |
| [Source Control](docs/source-control.png) | Inspect the diff, stage the files you want, and commit the change to the project’s Git repository. |
| [Jobs](docs/jobs.png) | Run project checks, inspect logs, cancel work, or transpile the saved project and download the generated Rust crate. |
| [BLKit revision picker](docs/guide.md#blkit-compatibility) | Pin a supported revision in `blkit.toml` so the editor and job worker use the same language rules. |

## Try BL Studio

[Install the desktop app](docs/releases.md#desktop), [run the development preview](docs/guide.md#development-preview) to open the order service shown above, or [host Studio for multiple users](docs/guide.md#server-deployment). Hosted users need only a browser. The server stores each account’s projects and runs Git and BLKit.

BL Studio is a **Rust, GPUI, and WebAssembly prototype** built alongside BLKit’s `experiment-01` branch. It currently supports [two pinned snapshots](docs/guide.md#blkit-compatibility). Compile with local Rust on desktop or an isolated build runner on the server.

## Licence

BL Studio is licensed under the [GNU Affero General Public License, version 3](LICENSE) (`AGPL-3.0-only`).
