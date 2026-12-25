# Working on BL Studio

Use `origin` for `friendly-business-machines/bl-studio`. The integration branch is
`main`.

## Commit messages

Every commit message MUST follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/).
This applies to all branches and all changes, including documentation, tooling,
OpenSpec artifacts, implementation checkpoints and squash commits.

Use `<type>: <description>` or `<type>(<scope>): <description>`. Mark breaking
changes with `!` before the colon or a `BREAKING CHANGE:` footer.

- `feat(editor): add split views`
- `fix(simulation): preserve inputs during replay`
- `docs: clarify the OpenSpec workflow`

## When to use OpenSpec

Use OpenSpec only for changes to the application codebase, including features,
bug fixes and refactors in the editor, simulator, server or shared Rust code.
Include related tests and documentation in the same change.

Skip OpenSpec for work limited to documentation, agent instructions, developer
tooling, CI, formatting or repository maintenance. For those tasks, make the
requested edits and run the relevant checks. The feature workflow below applies
only to application changes.

## 1. Create a worktree before proposing the change

Start in the primary checkout on `main`. Inspect `git status` and
`git worktree list`. Preserve unrelated work. Resume an existing change in its
own worktree. For a new change, choose a unique kebab-case name and substitute
it for `add-example-feature`. Stop on any failed command. If local `main` has
unpublished commits or has diverged, reconcile it without discarding work.

```sh
root=$(git rev-parse --show-toplevel)
change=add-example-feature
branch="feature/$change"
tree="$root/.worktree/$change"
git fetch origin
git merge --ff-only origin/main
test "$(git rev-parse main)" = "$(git rev-parse origin/main)"
git worktree add --no-track -b "$branch" "$tree" origin/main
cd "$tree"
git push -u origin "$branch"
```

Keep the primary checkout on `main` for integration. Run all feature commands,
including OpenSpec commands, **inside the linked worktree** until the merge.

## 2. Propose, apply and commit regularly

- Read the relevant current specs under `openspec/specs/`. Use `openspec-propose`
  to create `openspec/changes/<change>/` in the feature worktree. Keep the
  proposal, design, spec deltas and tasks there. Commit and push the proposal
  before implementation.
- Use `openspec-apply-change` for that change. Keep `tasks.md` current and add
  regression tests for the behaviour being changed. Commit and push after
  each coherent work increment, including tests and fixes. Do not leave all
  work for a single commit at the end.
- Run `mise run check` for strict OpenSpec validation, Rust formatting, tests
  and Clippy. For UI changes, build and exercise the affected browser journeys
  using the [development guide](docs/guide.md#development-preview).

## 3. Verify, rebase and resolve integration issues

1. Run **`openspec-verify-change`** against the applied change. Fix every
   **CRITICAL** issue and **WARNING**, then repeat verification until both
   counts are zero. Review suggestions and report anything deferred.
   `openspec validate` checks structure and cannot replace this review.
2. Commit and push the fixes. Fetch `origin`, record the remote feature tip
   with `tip=$(git rev-parse "origin/$branch")` and confirm it matches local HEAD.
   Run `git rebase origin/main` on the feature branch. Resolve conflicts and
   integration failures in the worktree. Rerun the checks and verification
   against the rebased result and fix any new findings.
3. Push rebased history using `git push --force-with-lease="refs/heads/$branch:$tip" origin "$branch"`,
   using the tip recorded **before** rebasing. If the lease
   fails, inspect and integrate the remote changes before retrying. Never
   force-push `main`.

## 4. Sync and archive in the feature worktree

Run `openspec-sync-specs` to merge the approved deltas into `openspec/specs/`.
Review the resulting specs, then use `openspec-archive-change` for the same
change without applying the deltas twice. For a code-only change with no
deltas, confirm that there is nothing to sync. Run `mise run check` again.
Commit and push the synced specs and archive. Confirm the worktree is clean.

## 5. Squash merge, push and confirm

Return to the primary checkout with `cd "$root"`. Check that it is clean and
on `main`. Fetch `origin` and fast-forward to `origin/main`. Ensure the feature
contains the current `main` and matches its remote branch. If `main` advanced,
rebase in the feature worktree and recheck the integrated code and archived
specs before merging.

Record `merged_tip=$(git rev-parse "$branch")`. Run
`git merge --squash "$merged_tip"`, review the staged diff and run
`mise run check`. Commit the result with one descriptive Conventional Commit
and run `git push origin main`. If the push fails, preserve the worktree and
branches, reconcile the changes and retry without overwriting remote work.

## 6. Clean up only after the push is confirmed

Compare `git ls-remote origin refs/heads/main` with the local squash commit.
Proceed only when the remote contains that commit. Confirm the worktree is
clean and both feature refs still point to the exact tip that was merged.

- Remove the linked worktree with `git worktree remove "$tree"`.
- Delete the remote feature branch with a lease on the merged feature tip
  using `git push --force-with-lease="refs/heads/$branch:$merged_tip" origin --delete "$branch"`.
- Delete the local feature branch with `git branch -D "$branch"` after the
  checks above. A squash merge does not retain the feature commits as ancestors.
- Verify the worktree and both feature refs are gone. Report the pushed
  `main` commit, verification results and any outstanding cleanup.

## OpenSpec workflow availability

Use the OpenSpec version pinned in `mise.toml`. If the agent lacks a workflow
such as `openspec-verify-change`, generate the standard skill instructions in a
temporary directory without changing the user's global profile.

```sh
tmp=$(mktemp -d)
mkdir -p "$tmp/config/openspec" "$tmp/project"
printf '%s\n' '{"profile":"custom","delivery":"skills","workflows":["propose","apply","verify","sync","archive"]}' > "$tmp/config/openspec/config.json"
mise exec -- env XDG_CONFIG_HOME="$tmp/config" openspec init "$tmp/project" --tools codex --no-animation
```

Read the corresponding `$tmp/project/.agents/skills/<workflow>/SKILL.md` and
follow it from the feature worktree. The temporary project supplies instructions
only. Keep all actual change files in the feature worktree.
