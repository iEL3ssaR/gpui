# Task 2.1: A backdrop in the scene

**Plan review needed:** yes

## Goal
An element can paint a backdrop. The scene keeps it, gives it a place in the
drawing order and a batch of its own, and keeps it when a cached view is
replayed. Every renderer draws nothing for it yet.

## Context
Read the stage `README.md` first, then the traps in
`glass/docs/architecture.md`.

**The scene** (`crates/gpui/src/scene.rs`):
- `Primitive` and `PrimitiveKind` list every kind of item. `PrimitiveKind` is
  also the drawing order of kinds that share a draw order: `BatchIterator`
  sorts by `(order, kind)`.
- `Scene::push_primitive` sorts items into one `Vec` per kind, `Scene::clear`
  empties them, `Scene::finish` sorts them by order, and `BatchIterator` cuts
  them into `PrimitiveBatch`es.
- `PrimitiveKind::max_shared_kind` decides when a new item may share the draw
  order of what it overlaps.
- `Scene::replay` copies a cached view's items from the previous frame by
  inserting each `PaintOperation::Primitive` again. That is **trap 3**.
- `PaintNativeView` is the closest thing to a backdrop: a kind that must sit
  exactly between what was painted before and after it. Follow its pattern.

**Painting** (`crates/gpui/src/window/native_view.rs`, `NativeViewElement::paint`):
a child module of `window` can use `Window::snap_bounds`,
`Window::snapped_content_mask` and `window.next_frame.scene.insert_primitive`,
although they are private. `window.rs` declares it with one `mod` line.

**Renderers** that match every `PrimitiveBatch`:
- `D3D11Renderer::render` in `crates/gpui_renderer_d3d11/src/directx_renderer.rs`
- the batch loop in `crates/gpui_renderer_wgpu/src/wgpu_renderer.rs` (used on
  Linux and the web)
- the batch loop in `crates/gpui_platform_apple/src/metal_renderer.rs`

`gpui_renderer_wgpu` compiles on Windows, so `cargo check` covers it here. The
Metal renderer compiles only on macOS, and `.github/workflows/glass.yml` only
runs on Windows.

**Testing a cached view:** `view.rs` reuses a cached view when it is not in
`window.dirty_views` and the window is not refreshing. Notifying only the
parent view redraws the window but reuses the child.
`native_view.rs` has tests that read `window.rendered_frame.scene.batches()`.

## Instructions
1. **The item.** In a new file `crates/gpui/src/scene/glass_backdrop.rs`,
   define a public `Backdrop` with:
   - `order: DrawOrder`;
   - for the **copy**: `bounds` and `content_mask` in `ScaledPixels`, and
     `reach: ScaledPixels`, the distance the backdrop reads past its visible
     bounds on every side;
   - for the **drawing**: `offset: Point<ScaledPixels>`, how far the copy is
     moved when drawn. Zero in normal use. Only tests set it (step 3).

   Keep the copy fields apart from the drawing fields, for example as two
   small structs, so stages 3 and 4 can add to the drawing without touching
   the copy. Document every field. Add a method that returns the area the
   backdrop reads: its bounds clipped to its content mask, then grown by the
   reach. Tasks 2.2 and 2.4 both use it.

2. **The scene.** In `scene.rs`, add only what the new kind needs:
   `Primitive::Backdrop`, `PrimitiveKind::Backdrop`, a public
   `backdrops: Vec<Backdrop>`, and `PrimitiveBatch::Backdrops(Range<usize>)`
   with the label `backdrops (N)`. Put the new kind **last** in
   `PrimitiveKind`, so that at a shared draw order it is drawn after every
   other kind. Add it to `clear`, `push_primitive`, `finish`, `BatchIterator`
   and the `match`es in `Primitive`.
   - Order a backdrop by its own clipped bounds for now. The reach comes in
     task 2.4, and the rule for backdrops on backdrops in task 2.6.
   - `push_layer` and `insert_layer_part` start from
     `PrimitiveKind::NativeView` as "the largest kind". Say in the plan
     whether they change, and why.

3. **Painting.** In a new file `crates/gpui/src/window/glass_backdrop.rs`, add
   `Window::paint_backdrop(bounds: Bounds<Pixels>, reach: Pixels)`. Snap the
   bounds and content mask the way `paint_quad` does, and round the reach up
   to whole device pixels. Add `paint_backdrop_with_offset(bounds, reach,
   offset: Point<Pixels>)` behind `#[cfg(any(test, feature = "test-support"))]`
   (see the root `AGENTS.md`). Round the offset to whole device pixels. The
   field exists in every build, so the type is the same with and without
   `test-support`. Ignore element opacity: a copy drawn back has no colour of
   its own. Say so in the doc comment. Stage 4 decides what opacity means for
   glass.

4. **Renderers.** Add a `PrimitiveBatch::Backdrops` arm that does nothing to
   the D3D11, wgpu and Metal renderers, with a short comment. Nothing else
   changes in those files.

5. **macOS check on GitHub.** Add a job on `macos-latest` to
   `.github/workflows/glass.yml` that compiles `gpui_platform_apple`, with the
   same pinned actions as the Windows job. Name the exact command in the plan.

6. **Tests**, each written first and seen failing where that makes sense:
   - In the new scene file: a backdrop between two overlapping quads gives
     `["quads (1)", "backdrops (1)", "quads (1)"]`; a backdrop clipped away by
     its content mask is dropped; the area it reads is right, including when
     the content mask clips it.
   - **Trap 3, at the window level** (in the new window file, with
     `#[gpui::test]`): a cached child view paints a backdrop with an offset
     through `canvas`. Draw, notify only the parent, and draw again. Assert
     that the child did not render the second time, and that the rendered
     scene still holds one backdrop with the same bounds, reach and offset.
   - **Screenshot**: the paragraph scene with a backdrop on top of the text
     (reach 16 px, offset 8 px) must match the existing `paragraph.png`. Do
     not add a reference image. Change the helpers in
     `glass/screenshot-tests/src/` as little as needed to compare a new test
     with an existing reference.

## Out of scope
Copying or drawing anything. Using the reach for the drawing order. A glass
element or any styling API: Meniscus builds those on `paint_backdrop`
(decision 8). Release notes (`glass/AGENTS.md`).

## For the person
A `macos-latest` job is free for public repositories. For a private one,
GitHub counts macOS minutes ten times. Check which yours is before the PR.

## Done when
- [ ] `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests`
      passes, including every new test.
- [ ] With `Scene::replay` temporarily skipping backdrops, the cached-view test
      fails. Undo that change.
- [ ] The paragraph scene with a backdrop measures 0, 0 and 0 against
      `paragraph.png`.
- [ ] `cargo check --locked -p gpui_renderer_wgpu --all-targets` passes.
- [ ] The macOS job passes on the pull request.
- [ ] `cargo fmt --all --check`, and
      `cargo clippy --locked -p CRATE --all-targets -- -D warnings` for
      `gpui`, `gpui_renderer_d3d11`, `gpui_renderer_wgpu` and
      `glass-screenshot-tests`.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes (AZERTY, task 0.1).
- [ ] "Result" lists every changed line in GPUI's existing files.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
