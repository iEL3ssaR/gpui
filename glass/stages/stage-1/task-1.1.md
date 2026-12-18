# Task 1.1: Windows screenshot renderer

**Plan review needed:** no

## Goal
`gpui_platform::current_headless_renderer()` returns a working Direct3D 11
renderer on Windows, so tests can draw without a window.

## Context
In 0.3.0 that function returns `None` on Windows. GPUI fixed it in commit
`1595841379ee08c06aa439d4351b5d327e0c0c1e` (pull request 282), after the release.
We take that commit instead of writing our own. `git fetch upstream` already
downloaded it.

Applied to 0.3.0, it conflicts in one place:
`crates/gpui_renderer_d3d11/Cargo.toml`.

## Instructions
The person allows the implementer to run these two git commands in this task.

1. Run:
   ```powershell
   git cherry-pick -x 1595841379ee08c06aa439d4351b5d327e0c0c1e
   ```
2. Resolve the conflict. The end of the file must be:
   ```toml
   [target.'cfg(target_os = "windows")'.build-dependencies]
   find-msvc-tools.workspace = true

   [target.'cfg(target_os = "windows")'.dev-dependencies]
   gpui = { workspace = true, features = ["test-support"] }
   image.workspace = true
   ```
   Leave out the `[package.metadata.docs.rs]` part. It belongs to another change.
3. Run `git add crates/gpui_renderer_d3d11/Cargo.toml`, then
   `git -c core.editor=true cherry-pick --continue`.
4. Change nothing else. `Cargo.lock` does not need to change.

## Out of scope
Any later commit to the same files.

## For the person
Use **Rebase and merge** for this one pull request, not squash, so the original
author and the link to the GPUI commit stay. When we move to a newer GPUI that
contains this commit, we drop ours.

## Done when
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11` passes, including the
      tests whose names start with `headless_renderer_`.
- [ ] `cargo run -p gpui --example hello_world` still opens. This commit changes
      how normal windows are drawn too.

---

## Result
Ran `git fetch upstream`, then
`git cherry-pick -x 1595841379ee08c06aa439d4351b5d327e0c0c1e`. Resolved the
only conflict in `crates/gpui_renderer_d3d11/Cargo.toml` as specified, keeping
the Windows dev-dependencies and omitting the docs.rs metadata. Ran
`git add crates/gpui_renderer_d3d11/Cargo.toml` and
`git -c core.editor=true cherry-pick --continue`. Commit `7eb014bc` retains
Lukas Wirth's authorship and the upstream reference. `Cargo.lock` is unchanged.

Windows checks in Developer PowerShell

- `cargo nextest run --locked -p gpui_renderer_d3d11` passed all 7 tests,
  including 4 `headless_renderer_` tests. None skipped.
- `cargo nextest run --locked -p gpui_renderer_d3d11 --features bench-support`
  passed all 8 tests, including the fifth `headless_renderer_` test for
  per-frame GPU statistics. None skipped.
- `git diff HEAD~1 HEAD --check` passed.

Cargo warned about the unused `gpui_platform` workspace dependency and
`workspace.package.publish` field. Left both unchanged.

The person will check `cargo run -p gpui --example hello_world` visually.
No other platforms were tested.

## Review
**GO**

Compared `7eb014bc` with upstream `15958413`:

- `git range-diff 15958413~1..15958413 HEAD~1..HEAD` and a diff of the two
  patches: every added and removed line in all 10 files matches upstream. The
  only differences are hunk offsets, context lines that differ between 0.3.0
  and the upstream parent (the `### Changed` entry for #297 in
  `RELEASE_NOTES.md`), and the conflict in
  `crates/gpui_renderer_d3d11/Cargo.toml`.
- `git diff HEAD 15958413` equals `git diff HEAD~1 15958413~1` over those 10
  files, apart from hunk offsets. All `.rs` files match upstream byte for byte.
- `crates/gpui_renderer_d3d11/Cargo.toml` ends exactly as step 2 asks, with no
  `[package.metadata.docs.rs]`. The committed file uses LF.
- `Cargo.lock` and the root `Cargo.toml` are unchanged.
  `git diff HEAD~1 HEAD --check` is clean. The author (Lukas Wirth) and the
  `(cherry picked from commit ...)` line are kept.

Checks I ran on Windows:

- `cargo nextest run --locked -p gpui_renderer_d3d11`: 7 passed, 0 skipped,
  including the 4 `headless_renderer_` tests.
- `cargo nextest run --locked -p gpui_renderer_d3d11 --features bench-support`:
  8 passed, 0 skipped, including
  `headless_renderer_measures_each_rendered_frame_on_the_gpu`.
- `cargo build --locked -p gpui --example hello_world`, then started
  `hello_world.exe`. It was still running after 8 seconds and wrote nothing to
  stderr. I did not look at the window, so the person still needs to check it.
- Cargo's two manifest warnings (the unused `gpui_platform` workspace
  dependency and `workspace.package.publish`) come from 0.3.0's root
  `Cargo.toml`, which this commit does not touch.

Note for the person (does not block): the commit message lost upstream's
`## Summary`, `## Testing` and `## Self-review` headings. Step 3 of this task
continues the cherry-pick through an editor, and Git then drops lines that
start with `#`. That is a mistake in the task, not the implementer's. The rest
of the message is the same as upstream. To restore the headings before
**Rebase and merge**, run `git commit --amend --cleanup=verbatim` and add them
back. Future cherry-pick tasks should use `--cleanup=verbatim`.
