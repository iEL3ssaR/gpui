# Instructions for agents

This repository is GPUI plus a small glass addition. GPUI's own rules in the
root `AGENTS.md` apply too, with two exceptions: glass work targets Windows
only until stage 6 is done, and glass changes get no entry in `RELEASE_NOTES.md`.

## Before you start

1. Your first prompt names your role: **architect**, **implementer** or
   **assistant**. If it does not, ask. What each role does is in
   `glass/docs/workflow.md`.
2. Read the task file you were given, and the `README.md` of its stage.
3. Read `glass/docs/architecture.md` for any task that touches rendering, and
   `glass/docs/visual-target.md` for any task about how glass looks.

## Rules

- **Keep the fork small.** Put new code in new files and new crates. In GPUI's
  existing files, add the fewest lines that work. Do not reformat, rename or
  tidy GPUI code: every changed line can conflict when GPUI updates.
- **Stay inside the task.** If something else needs fixing, write it under
  "Result" in the task file. Do not fix it.
- **Check the source, not your memory.** GPUI's API changes often. Look up every
  GPUI type and function in this checkout before you use it.
- **The implementer does not change reference images, tolerances or acceptance
  tests** unless the task says so. If one looks wrong, stop and report it.
- **Never say something works if you did not run it.** Report the command and
  its result.
- **Do not commit, push, merge or open pull requests.** The person does that.
- **`upstream` is read-only.** Never open an issue or pull request there.
- Only one agent changes files at a time.
- Code copied or ported from another project needs its licence notice. Say so
  in "Result".

## Commands

Run these from the repository root, in Developer PowerShell.

| What | Command |
|---|---|
| Example window | `cargo run -p gpui --example hello_world` |
| Windows renderer tests | `cargo nextest run --locked -p gpui_renderer_d3d11` |
| All tests | `cargo nextest run --locked --workspace` |
| Format check | `cargo fmt --all --check` |
| Lints for one crate | `cargo clippy --locked -p CRATE --all-targets -- -D warnings` |

## Where things are

| Path | Contents |
|---|---|
| `crates/gpui/src/scene.rs` | The list of things to draw, and their order |
| `crates/gpui/src/window.rs` | The `paint_*` functions that fill that list |
| `crates/gpui/src/bounds_tree.rs` | Gives each item its place in the drawing order |
| `crates/gpui_renderer_d3d11/src/directx_renderer.rs` | Draws a scene on Windows |
| `crates/gpui_renderer_d3d11/src/shaders.hlsl` | GPUI's Windows shaders |
| `glass/` | Everything that belongs to this fork |
