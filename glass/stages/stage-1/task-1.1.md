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
_Implementer_

## Review
_Architect: GO or CHANGES_
