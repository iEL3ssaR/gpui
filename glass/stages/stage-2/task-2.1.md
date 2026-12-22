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
- [x] `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests`
      passes, including every new test.
- [x] With `Scene::replay` temporarily skipping backdrops, the cached-view test
      fails. Undo that change.
- [x] The paragraph scene with a backdrop measures 0, 0 and 0 against
      `paragraph.png`.
- [x] `cargo check --locked -p gpui_renderer_wgpu --all-targets` passes.
- [x] The macOS job passes on the pull request.
- [x] `cargo fmt --all --check`, and
      `cargo clippy --locked -p CRATE --all-targets -- -D warnings` for
      `gpui`, `gpui_renderer_d3d11`, `gpui_renderer_wgpu` and
      `glass-screenshot-tests`.
- [x] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes (AZERTY, task 0.1).
- [x] "Result" lists every changed line in GPUI's existing files.

---

## Plan

### Existing GPUI files

Estimates count lines added or edited, including comments.

| File | Lines | Change |
|---|---:|---|
| `crates/gpui/src/scene.rs` | 35–45 | Declare and re-export the module's types, add the kind, primitive, accessors, storage, clear, push, sort, layer initializers, batch iterator, range and label. |
| `crates/gpui/src/window.rs` | 1 | Declare the child module. |
| `crates/gpui_renderer_d3d11/src/directx_renderer.rs` | 2 | Comment and a `Backdrops` arm returning `Ok(())`. |
| `crates/gpui_renderer_wgpu/src/wgpu_renderer.rs` | 2 | Comment and an empty `Backdrops` arm in the draw loop. |
| `crates/gpui_platform_apple/src/metal_renderer.rs` | 2 | Comment and an empty `Backdrops` arm in the draw loop. |

**Change both `push_layer` and `insert_layer_part`** to initialize
`max_shared_kind` to `PrimitiveKind::Backdrop`. Both paths take the minimum
of the members' sharing limits. The starting value must be the largest kind.
Starting at `NativeView` would force a backdrop-only layer or part above an
overlapping backdrop even though `max_shared_kind()` currently allows them
to share an order. Any existing kind brings the minimum back down, so layers
without backdrops keep their orders. Leave native-view splitting alone until
task 2.4 and the backdrop sharing rule until 2.6.

### Scene and painting

- In new `crates/gpui/src/scene/glass_backdrop.rs`, define and document
  `Backdrop` with its draw order, a copy struct (scaled bounds, mask and
  reach) and a drawing struct (scaled offset in every build). Add the
  conversion to `Primitive` and a public `read_bounds()` that intersects
  bounds with the mask before dilating by reach.
- Use the existing clipped bounds for visibility and ordering. Put
  `Backdrop` last so it can share the first quad's order and the next
  overlapping quad gets a higher one. Sort backdrops stably by order and
  batch consecutive entries up to the next competing `(order, kind)`.
  `Scene::replay` already clones and reinserts ordinary primitives.
- In new `crates/gpui/src/window/glass_backdrop.rs`, share one paint path
  between `Window::paint_backdrop` (zero offset) and
  `paint_backdrop_with_offset` gated by `#[cfg(any(test, feature = "test-support"))]`.
  Assert the paint phase, use `snap_bounds` and `snapped_content_mask`, scale
  before rounding reach up and each offset component to the nearest pixel,
  then insert into the next frame's scene. Document why a copy ignores
  element opacity.

### Tests and CI

Write each test first and confirm failure where applicable.

1. In the new scene module, check the exact labels
   `["quads (1)", "backdrops (1)", "quads (1)"]`, rejection under a disjoint
   mask even with reach, and read bounds with and without partial clipping.
2. In the new window module, use `#[gpui::test]` and a fixed-size cached
   child that paints through `canvas`. Draw, notify only the parent, then
   draw again. Count renders to prove the parent redrew and the child was
   reused. Check one backdrop with the expected bounds, reach and nonzero
   offset in both rendered frames. Temporarily skip backdrops in
   `Scene::replay`, confirm the second frame fails, undo and rerun.
3. In `glass/screenshot-tests/src/scenes.rs` (about 20 lines), reuse the
   560 × 288 paragraph at 2× and overlay a canvas after the text without
   affecting layout. Use reach 16 px and offset (8, 0) px. In
   `glass/screenshot-tests/src/screenshot.rs` (about 10 lines), separate
   the test's output name from the reference name so failure files stay
   distinct and the new test can only read `paragraph.png`. Keep tolerances
   unchanged and verify all three reported differences are zero with
   `--no-capture`.
4. In `.github/workflows/glass.yml` (about 8 lines), add a `macos-latest`
   job using the Windows job's exact checkout and Rust cache pins. Run
   `cargo check --locked -p gpui_platform_apple --all-targets --features runtime_shaders`.
   This checks the Metal batch match on macOS while the Apple build script
   embeds shader source without invoking the offline Metal tools.
5. Run all local checks under **Done when** and record commands, results
   and each existing GPUI line changed under **Result**. The macOS result
   comes from the pull request.

## Plan review
**GO**

I checked the plan against the source by reading it. I did not build or run
anything.

- **Copy and drawing apart:** yes. `order`, a copy struct (bounds, content
  mask, reach) and a drawing struct (offset, present in every build) are what
  the task asks for. `read_bounds()` uses only the copy struct.
- **Renderers:** each has exactly one exhaustive `match` on `PrimitiveBatch`:
  `D3D11Renderer::render`, `wgpu_renderer.rs:1493` and
  `metal_renderer.rs:772`. `prepare_texture_bind_groups` in wgpu already ends
  in `_ => continue`. Two lines each is right.
- **`scene.rs`:** 35 to 45 lines is about what the new kind needs: two `mod`
  lines, variants in `PrimitiveKind`, `Primitive` and `PrimitiveBatch`, arms
  in `kind`, `bounds`, `content_mask` and `label`, and the field in `clear`,
  `push_primitive`, `finish` and `BatchIterator`. `transformation` and
  `clipped_bounds` need nothing. `window.rs` gains one line next to
  `mod native_view;`.
- **The cached-view test really reuses the child.** `Window::mark_view_dirty`
  marks the notified view and its **ancestors** only, so notifying the parent
  leaves the child out of `dirty_views`. `notify` does not set `refreshing`.
  `view.rs:544-551` also compares the bounds, content mask, text style and
  opacity, and a fixed-size child keeps them equal. On reuse,
  `view.rs:639` calls `Window::reuse_paint`, which calls `Scene::replay`.
  Counting renders shows which view rendered, and skipping backdrops in
  `Scene::replay` shows that the second frame's backdrop came from the
  replay. Together that proves trap 3.
- **Screenshot:** separating the output name from the reference name is the
  smallest way to compare against `paragraph.png` without overwriting the
  `paragraph` test's failure images.
- **macOS job:** with `runtime_shaders`, `gpui_platform_apple/build.rs` skips
  the offline Metal compile, and `metal_renderer.rs` compiles the same batch
  loop either way. That is fine for a compile check. Explain the feature in a
  comment in `glass.yml`.

While building (no new plan needed):

1. **Leave `push_layer` and `insert_layer_part` unchanged.** Your reasoning is
   right, but the two lines are not needed. Starting at `NativeView` only
   matters for a layer or part that holds nothing but backdrops. There it
   stops a backdrop from sharing an order with an overlapping backdrop, which
   is exactly the rule task 2.6 introduces. After task 2.6 both starting
   values give the same result, so changing them now adds two lines to a GPUI
   file for a difference that lasts four tasks. Say in "Result" that you left
   them, and why.
2. **A backdrop with nothing visible reads nothing.** `Bounds::intersect`
   returns a zero-size bounds for a disjoint mask, and `Bounds::dilate` then
   grows it into a square of twice the reach. Make `read_bounds()` return an
   empty bounds when the clipped bounds are empty. Add that case to the
   read-bounds test. Tasks 2.2 and 2.4 rely on this method.
3. **A negative reach counts as zero.** `paint_backdrop` takes `Pixels`, which
   can be negative, and a negative reach would shrink the area read below
   the area drawn. Clamp it before rounding up, and test it.
4. Derive `Clone`, `Copy` and `Debug` on `Backdrop` and its two parts, as the
   other primitives do. `Primitive` is `Clone`, and `Scene::replay` clones.
5. The scene tests can live in the new scene module, as planned. If one needs
   `batch_labels`, write a local helper. Do not make the one in `scene.rs`'s
   test module visible.

## Result

Added `Backdrop`, `BackdropCopy`, `BackdropDrawing` and scene tests in
`crates/gpui/src/scene/glass_backdrop.rs`. All three types derive `Clone`,
`Copy` and `Debug`. Only the clipped visible bounds affect ordering.
`read_bounds()` clips before growing by reach and leaves empty bounds empty.
The new window module `crates/gpui/src/window/glass_backdrop.rs` contains
both paint methods and the window tests. Painting clamps negative reach to
zero before rounding up, rounds the scaled offset and ignores opacity.
D3D11, wgpu and Metal accept the batch and draw nothing.

I left `push_layer` and `insert_layer_part` unchanged as requested in review.
Starting at `NativeView` only affects a layer or part containing exclusively
backdrops. It already prevents sharing an order with an overlapping backdrop
there, which is the rule planned for task 2.6. The existing clone and
reinsertion path in `Scene::replay` handles backdrops.

The screenshot uses a full-size absolute canvas painted after the paragraph
with reach 16 px and offset (8, 0) px. It has separate failure filenames and
cannot update `paragraph.png`. No references or tolerances changed.

### Test-first runs on Windows

- `cargo nextest run --locked -p gpui -E "test(glass_backdrop)"` failed to
  compile before the types, scene field and paint methods existed.
  `cargo nextest run --locked -p glass-screenshot-tests -E "test(paragraph_with_backdrop)" --no-capture`
  likewise failed on the missing comparison helper and offset method.
- `cargo nextest run --locked -p gpui -E "test(glass_backdrop)" --no-fail-fast`
  first reported an incomplete `PrimitiveKind` match. Once it compiled,
  2 passed and 3 failed. Before adding backdrops to batch selection, the
  overlapping quads produced only `quads (2)`. Growing an empty intersection
  made it nonempty, and the negative reach was −4 device pixels instead of 0.
- After fixing those three cases I temporarily bypassed empty-clip rejection
  for backdrops and skipped backdrops in replay. The same run gave 3 passes
  and 2 expected failures. The clipped scene kept one operation, and the
  cached child lost its backdrop.
- I restored clipping and ran
  `cargo nextest run --locked -p gpui -E "test(cached_child_replays_its_backdrop)"`
  with only the replay skip in place. It failed on **parent render 2** with
  0 backdrops where 1 was expected. The child render count was still 1.
  I removed the skip and verified both temporary edits are absent from the diff.
  Rerunning the five focused tests with `--no-fail-fast` gave 5 passed,
  544 skipped.

### Local checks after restoring replay

| Command | Output summary |
|---|---|
| `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests` | 561 passed including all six new tests, 2 skipped. |
| `cargo nextest run --locked -p glass-screenshot-tests -E "test(paragraph_with_backdrop)" --no-capture` | 1 passed, 6 skipped. Against `paragraph.png`, max channel difference 0, changed pixels 0, pixels over 2 levels 0. |
| `cargo check --locked -p gpui_renderer_wgpu --all-targets` | Finished successfully. |
| `cargo fmt --all --check` | Exit 0, no output. |
| `cargo clippy --locked -p gpui --all-targets -- -D warnings` | Passed. |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed. |
| `cargo clippy --locked -p gpui_renderer_wgpu --all-targets -- -D warnings` | Passed. |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed. |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 800 passed, 3 skipped. |

Cargo reported two existing manifest warnings for the unused
`gpui_platform` workspace dependency and `workspace.package.publish` field.
I tested on Windows. The new `macos-latest` job in `.github/workflows/glass.yml`
uses the Windows job's checkout and cache pins and explains `runtime_shaders`.
Its compile check is pending GitHub. I did not run other platforms.

### Every change to existing GPUI files

`git diff --unified=0 -- crates` shows 42 additions and no deletions in the
five existing files. Numbers refer to the resulting files. Line 6 in
`scene.rs` is blank.

`crates/gpui/src/scene.rs`

```text
   4  mod glass_backdrop;
   5  pub use glass_backdrop::*;
   6
  70      pub backdrops: Vec<Backdrop>,
  90          self.backdrops.clear();
 288              Primitive::Backdrop(backdrop) => self.backdrops.push(Backdrop { order, ..backdrop }),
 332          self.backdrops.sort_by_key(|backdrop| backdrop.order);
 399              backdrops_start: 0,
 400              backdrops_iter: self.backdrops.iter().peekable(),
 475      Backdrop,
 513      Backdrop(Backdrop),
 529              Primitive::Backdrop(_) => PrimitiveKind::Backdrop,
 544              Primitive::Backdrop(backdrop) => &backdrop.copy.bounds,
 573              Primitive::Backdrop(backdrop) => &backdrop.copy.content_mask,
 604      backdrops_start: usize,
 605      backdrops_iter: Peekable<slice::Iter<'a, Backdrop>>,
 648              (
 649                  self.backdrops_iter.peek().map(|backdrop| backdrop.order),
 650                  PrimitiveKind::Backdrop,
 651              ),
 813              PrimitiveKind::Backdrop => {
 814                  let start = self.backdrops_start;
 815                  self.backdrops_iter.next();
 816                  self.backdrops_start += 1;
 817                  while self
 818                      .backdrops_iter
 819                      .next_if(|backdrop| (backdrop.order, batch_kind) < max_order_and_kind)
 820                      .is_some()
 821                  {
 822                      self.backdrops_start += 1;
 823                  }
 824                  Some(PrimitiveBatch::Backdrops(start..self.backdrops_start))
 825              }
 859      Backdrops(Range<usize>),
 893              Self::Backdrops(range) => format!("backdrops ({})", range.len()),
```

`crates/gpui/src/window.rs`

```text
  74  mod glass_backdrop;
```

`crates/gpui_platform_apple/src/metal_renderer.rs`

```text
 825                  // This renderer does not draw backdrops yet.
 826                  PrimitiveBatch::Backdrops(_) => {}
```

`crates/gpui_renderer_d3d11/src/directx_renderer.rs`

```text
 549                  // Backdrops are recorded in the scene but do not draw yet.
 550                  PrimitiveBatch::Backdrops(_) => Ok(()),
```

`crates/gpui_renderer_wgpu/src/wgpu_renderer.rs`

```text
1565                      // This renderer does not draw backdrops yet.
1566                      PrimitiveBatch::Backdrops(_) => {}
```

## Review
**GO**

The changes follow the approved plan and all five notes in the plan review.

**What changed.** `git status` lists only the files the task names:
`.github/workflows/glass.yml`, the five existing GPUI files, the two new
`glass_backdrop.rs` files, `glass/screenshot-tests/src/scenes.rs` and
`screenshot.rs`, and this file. No reference image, tolerance, `Cargo.toml`
or `Cargo.lock` changed.

**Every line in GPUI's existing files is listed.** `git diff -U0 -- crates`
has 21 hunks with 42 added lines and none removed. Every hunk's position and
size matches "Result", including the blank line 6 in `scene.rs`. The layer
starting values in `push_layer` and `insert_layer_part` are unchanged, as the
plan review asked.

**The code.**
- `Backdrop` holds `order`, `BackdropCopy` (bounds, content mask, reach) and
  `BackdropDrawing` (offset). `read_bounds()` reads only the copy part, keeps
  an empty clip empty, and does not grow by a reach of zero or less.
- `insert_backdrop` clamps the reach to zero before scaling and rounding up,
  and rounds the scaled offset. Only `paint_backdrop_with_offset` is behind
  `cfg(any(test, feature = "test-support"))`. The fields exist in every
  build.
- The batch arm in `BatchIterator` follows the other kinds. The three
  renderer arms do nothing.
- `screenshot_against` cannot write `paragraph.png` from the new test:
  updates only happen when the output and reference names are equal.

Checks I ran on this PC (RTX 5090, Windows 11):

- `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests`:
  561 passed, 2 skipped.
- **Replay skipping backdrops.** I backed up `scene.rs` and added
  `if matches!(primitive, Primitive::Backdrop(_)) { continue; }` at the top
  of the `PaintOperation::Primitive` arm in `Scene::replay`. Then
  `cargo nextest run --locked -p gpui -E "test(glass_backdrop)" --no-fail-fast`
  gave 4 passed and 1 failed: `cached_child_replays_its_backdrop` panicked
  with `parent render 2`, left 0, right 1. The child render count assertion
  before it held, so the parent rendered again and the child was reused. I
  restored the backup. `sha256sum -c` confirmed that `scene.rs` is
  byte-for-byte the implementer's version, and the same command then gave
  5 passed.
- `cargo nextest run --locked -p glass-screenshot-tests --no-capture`:
  7 passed. `paragraph`, `paragraph_with_backdrop` and `rectangles` each
  measured 0, 0 and 0.
- `cargo check --locked -p gpui_renderer_wgpu --all-targets`: passed.
- `cargo fmt --all --check`: exit 0.
- `cargo clippy --locked -p CRATE --all-targets -- -D warnings` for `gpui`,
  `gpui_renderer_d3d11`, `gpui_renderer_wgpu` and `glass-screenshot-tests`:
  all passed. Only Cargo's two manifest warnings from task 1.1 remain.
- `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`:
  800 passed, 3 skipped.

Not checked here: the macOS job runs on the pull request. The task cannot be
called done until it passes.

**Files that turn red in the IDE.** I found no compile error, warning or
Clippy finding in `gpui`, with or without its tests. The two files Git does
not track yet are `crates/gpui/src/scene/glass_backdrop.rs` and
`crates/gpui/src/window/glass_backdrop.rs`. JetBrains IDEs show untracked
files in red, so this is most likely it. They turn normal once you
`git add` them, and they must be added for the commit anyway. If the red is
an error marker instead, please paste it. I cannot see your IDE.

Not blocking: the new files are saved with LF and the existing ones with
CRLF. That is how `core.autocrlf=true` works here, and Git stores all of
them as LF.

Before you commit: tick the boxes under "Done when" once the macOS job has
passed, and add both new files.
