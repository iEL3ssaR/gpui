# Task 2.6: Glass on glass

**Plan review needed:** yes

## Goal
A backdrop that lies on another backdrop is always drawn after it, in a
batch of its own, and its copy contains the first one. Stacks of any depth
are correct.

## Context
Read the stage `README.md`, decision 7 in `glass/docs/decisions.md`, and the
"Result" of tasks 2.2 to 2.5.

**Why it works by accident today.** `PrimitiveKind::max_shared_kind` returns
the kind itself for backdrops. A backdrop that overlaps only an earlier
backdrop therefore **shares its draw order**, and both land in one
`PrimitiveBatch::Backdrops`. The picture is still right, because
`D3D11Renderer::render` copies and draws the backdrops of a batch one at a
time. Stage 5 wants to copy a whole batch at once, or share one copy between
backdrops (task 5.5). Then the second backdrop would no longer see the
first.

**What must hold** so that later stages can rely on it: two backdrops in one
batch never overlap each other's area read. Then they can be copied in any
order, or together.

## Instructions
1. **Test first**, in `crates/gpui/src/scene/glass_backdrop.rs`, and see it
   fail: a backdrop painted on another one comes in a later batch
   (`["backdrops (1)", "backdrops (1)"]`). Two backdrops whose areas read are
   apart share one batch (`["backdrops (2)"]`).

2. **Never share an order with an overlapping backdrop.** Make
   `max_shared_kind` return, for a backdrop, the kind just below it. Check
   what that changes for the layer paths in `scene.rs` (task 2.4), and say so
   in the plan.

3. **Say it in the code.** Document on `PrimitiveBatch::Backdrops` that the
   backdrops of one batch never overlap each other's area read.

4. **Screenshot tests with an oracle** ("How to build the oracle" in the stage
   `README.md`, step 5 for several panes):
   - `glass_on_glass`: the paragraph, a glass bar with offset (12, 8) px and a
     line of text on it, and a glass bubble on the bar with offset
     (−6, 10) px. Build the oracle in painting order:
     1. The before capture holds only the paragraph. The page capture also
        holds the line of text. Neither holds glass. Nothing is painted after
        the bubble, so starting from the page is safe here.
     2. Start from the page and move the bar's pixels, reading from before.
     3. Take the line of text from the page with the helper from task 2.4.
        Place the text where that helper's check holds, for example on a part
        of the bar that shows no letters of the paragraph with or without the
        shift.
     4. Copy the expected picture as it is now. Move the bubble's pixels,
        reading from that copy. It holds the bar and its text, because both
        are painted before the bubble. Let the bubble show part of the text.
   - `glass_stack`: three backdrops, each partly on the one before, with
     different offsets. Repeat step 4 above for each one, with a new copy
     every time.
   - `glass_on_glass_unchanged`: the same as `glass_on_glass`, at offset zero.
     The oracle is a plain capture of the scene without backdrops, with no
     pixels moved. Identical pixels.

5. **Trap 5 again.** Add a stack of three to the scene of the debug-layer and
   shader-input tests from task 2.3.

## Out of scope
A separate texture for each backdrop, or keeping copies between frames: stage
5 decides how copies are stored. Speed: "two layers must be fast" is
measured in stage 3 (task 3.4).

## For the person
Open the example, turn the offset on, and move the bubble over the bar and
the label. The bubble shows the bar, its label and the page, all shifted. No
ghosts anywhere. This is also the check for the whole of stage 2 (see the
stage `README.md`).

## Done when
- [ ] The test in step 1 fails before step 2 and passes after. "Result" shows
      both runs.
- [ ] `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes. Every oracle measurement is 0, 0 and 0.
- [ ] The debug-layer test ran with the debug layer on this PC.
- [ ] The screenshot tests pass on GitHub. "Result" gives the WARP numbers.
- [ ] `cargo fmt --all --check`, and clippy for `gpui`,
      `gpui_renderer_d3d11` and `glass-screenshot-tests`.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [ ] "Result" lists every changed line in GPUI's existing files.

---

## Plan

### Prove order and batching separately

Start in the tests in `scene/glass_backdrop.rs`. Insert two panes into an
empty `Scene` with nothing between them. Record their numeric orders in
paint order, then use `labels` to finish the scene and check the actual
batches. Use the existing pane at x = 10..50, y = 20..60, reach 4. Move
both bounds and content mask for the second pane, keeping its size and
reach. Run the same cases directly and inside one push/pop layer.

| Second pane's left edge | Intersection | Expected orders | Expected labels |
|---|---|---|---|
| 20 | Visible panes overlap | 1, 2 | `["backdrops (1)", "backdrops (1)"]` |
| 57 | Only the read areas overlap, at column 53 | 1, 2 | `["backdrops (1)", "backdrops (1)"]` |
| 60 | Read areas are apart | 1, 1 | `["backdrops (2)"]` |

Run `cargo nextest run --locked -p gpui -E "test(scene::glass_backdrop)" --no-capture --no-fail-fast`
before editing `scene.rs`, after the sharing change alone and after the
batch change. Report both orders and labels at each step. Expect the
direct overlap to start at 1, 1 and the layered overlap at 1, 2, both in
one batch. Today's D3D11 loop copies and draws each pane in turn, so a
correct screenshot alone cannot detect this failure.

### Two changes in scene.rs

1. In `PrimitiveKind::max_shared_kind` add only `Self::Backdrop => Self::NativeView`
   before the identity fallback. Keep the enum order and all sprite arms.
   In direct insertion, `try_insert_primitive` still passes the clipped,
   reach-expanded read bounds and kind `Backdrop` to `BoundsTree::insert`.
   Only the sharing limit changes. At the highest intersecting order a
   backdrop outranks every other kind, so another pane must advance one
   order if a backdrop is there. If a higher order already intervenes,
   sharing that order still puts the new pane above the earlier one.
   This argument applies to every intersecting pair at any stack depth.
2. In just the `Backdrop` arm of `BatchIterator::next`, make `next_if`
   consume further panes only while their order equals the first pane's
   order (`Some(backdrop.order) == first.0`). The current bound is the
   next **other kind**, so it can merge orders 1 and 2 even after step 1.
   Equal-order panes have the same kind and already precede that bound.
   Keep the existing range cursor and all other arms. Document on
   `PrimitiveBatch::Backdrops` that the panes in one batch have pairwise
   disjoint read areas, including reach.

**Task 2.4 layers need no edits.** `push_layer` sets the initial limit to
`NativeView`. Taking the minimum in `try_insert_primitive` with either
the old `Backdrop` or the new `NativeView` leaves that limit or any lower
limit intact. `insert_layer_part` starts at `NativeView` and takes the
same minimum. `splits_layer` still sets `has_native_view`, so
`insert_layer_around_native_views` inserts each pane as a singleton part
with its read bounds, kind `Backdrop` and limit `NativeView`. Overlapping
parts already get distinct orders. Step 2 keeps those orders in separate
batches. Unsplit layers contain no backdrops. Parent layers still precede
nested layers, and replay uses the same insertion paths.

**Scenes without backdrops.** Every other kind returns exactly its old
limit. With the same paint operations, clipping, layer ranges, splits,
unions and maxima are identical. Direct insertion, whole layers and split
parts thus supply the same sequence of (bounds, kind, sharing limit) to
the unchanged tree. Starting empty, each insertion returns the same
numeric order and leaves the same state for the next one. This also holds
on replay. The changed iterator arm is unreachable in these scenes.

Check this before the first production edit and again after both edits
with a temporary test in the fork's scene module. Repeat task 2.4's
sequence at disjoint A and B. Paint quad, underline, quad at A and a quad
at B, then two A underlines around a nested A quad, then a layer with
quad, native view, quad at A. For direct paint and full `Scene::replay`,
compare primitive identities and numeric orders before sorting and batch
labels after `finish` exactly across runs. Record the values in Result
and remove the temporary test.

### Windows screenshots

Use `screenshot_against_oracle` with no saved reference, as in task 2.5.
Use the same window and device for every capture in a test. At 1x in a
720 × 288 window, use the existing paragraph text and font on cream, with
the 480 px column starting at (40, 24). Paint panes with reach 16. Give
the oracle explicit half-open device-pixel ranges and offsets independent
of the view. Move captured pixels with `shift_pixels` and never redraw
shifted glyphs. Require 0, 0, 0 for each comparison.

**`glass_on_glass`** paints paragraph, bar, contrasting red “Glass bar”
line, then bubble as siblings. Keep the text's own layer outside any
shared outer paint layer. Position the line at (564, 104) in the blank
right margin, with its ink inside 552..680 × 96..144.

1. Capture **before** with only the background and paragraph. Capture
   **page** with those plus the line at its original position. Neither
   capture includes glass. Nothing follows the bubble.
2. Clone page for the destination. Shift the bar at 240..696 × 72..184 by
   (12, 8), reading exclusively from before so the line cannot move with it.
3. Use `restore_item` with before, page, the bar and the line rectangle.
   It checks every underlying pixel against **before**, then restores the
   line from **page**. The paragraph ends left of the line even after shifting.
4. Clone this result, now containing the shifted bar and restored line.
   Shift the bubble at 456..608 × 88..168 by (−6, 10) from that snapshot.
   Its source spans 462..614 × 78..158, crossing shifted paragraph glyphs
   and part of the line. Check that the source includes changed paragraph
   pixels and line ink so a stale copy would be visible.

**`glass_stack`** paints the paragraph followed by three partly overlapping
panes. There is no label, intervening paint or later item. One capture of
the background and paragraph alone serves as both before and page. Start
with that image. Immediately before each pane, clone the current expected
image and read only from that fresh snapshot.

| Pane | Destination | Offset | Snapshot contents |
|---|---|---|---|
| 1 | 64..320 × 48..160 | (12, 8) | Paragraph alone |
| 2 | 152..408 × 80..192 | (−6, 10) | Paragraph with pane 1 applied |
| 3 | 240..496 × 112..224 | (8, −6) | Paragraph with panes 1 then 2 applied |

Check that each later source crosses pixels changed by its predecessor.
All three reads stay inside the image.

**`glass_on_glass_unchanged`** paints the same paragraph, bar, line and
bubble in the same positions with both offsets zero via `paint_backdrop`.
Return one plain capture of the background, paragraph and line without
either pane. No shifts or restores.

### Safety, file budget and checks

In the shared D3D11 `setup`, keep the original two panes, including the
clipped edge copy. Append three 14 × 10 panes at x = 8, 14 and 20, y = 33
on the 64 × 48 target. They overlap one another and reuse the first
allocation with the existing reach and offset. Keep both frames, all six
shader-stage checks and the debug queue checks intact. The renderer
already uses the batch end to find the next opaque quad range. Consecutive
pane batches with no intervening quads leave that range empty.

| File | Estimated change |
|---|---|
| `crates/gpui/src/scene.rs` (only upstream file) | Add one match arm and 1–2 doc lines, replace one iterator predicate |
| `crates/gpui/src/scene/glass_backdrop.rs` (fork) | Add about 45–60 test lines, plus about 50 temporary lines removed after comparison |
| `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs` (fork) | Replace one array line with about 8 lines in the shared fixture |
| `glass/screenshot-tests/src/scenes.rs` | Add one module declaration |
| `glass/screenshot-tests/src/scenes/glass_stack.rs` (new) | About 150–190 lines for the views and three tests |

Run the three-package and workspace commands under “Done when”, the
format check, and `cargo clippy --locked -p CRATE --all-targets -- -D warnings`
for each named crate. Verify the local debug layer reports active and
record both frames. Run `git diff --check` and include the complete
`git diff --unified=0 -- crates` in Result. Record GitHub WARP measurements
from the actual workflow log when available. Leave the interactive example
check to the person. Leave references, tolerances, shaders and production
renderer code unchanged.

## Plan review
**GO**, with the two points under "While building". They are part of the plan
now and need no new one.

I built the plan in a temporary copy of the repository: both edits in
`scene.rs`, the three screenshot tests and the three extra panes in `setup`.
All tests of the three crates passed there on this PC (553 + 11 + 27), every
oracle measured 0, 0 and 0, and the debug layer was active with 0 messages in
both frames. I did not run WARP, clippy, the format check or the workspace
tests. Nothing in this repository changed except this section.

### The four questions

**1. Can two backdrops in one batch overlap each other's area read? No, also
inside layers.** `BoundsTree::insert` finds the highest key (order, then kind)
that the new area touches. `Backdrop` is the highest kind. If the highest
order touched holds a backdrop, the limit `NativeView` forces a new order. If
it does not, that order is already above every backdrop touched. So
overlapping backdrops never have equal orders, and the second edit puts only
equal orders in one batch. A layer with a backdrop is always split, and each
backdrop enters the tree alone with its area read.

The plan is right that the task's step 2 is not enough. I ran 20,000 random
scenes with clips, nested layers and native views, each also through
`Scene::replay`, and counted overlapping pairs inside one batch:

| Code | Overlapping pairs in one batch |
|---|---|
| Today | 129,416 |
| Only the sharing limit | 74,572 |
| Both edits | 0, while 111,082 batches still held several backdrops |

The orders and labels in the plan's table are also right at all three steps,
directly and inside a layer.

**2. Do scenes without backdrops keep exactly their orders? Yes.** Every other
kind keeps its limit, layers already started at `NativeView`, and the changed
iterator arm is never reached. In 20,000 random scenes of quads, underlines,
native views and nested layers, painted and replayed, a hash over all orders
and batch labels was the same before and after both edits.

**3. Does each oracle move pixels in painting order from a fresh copy? Yes.**
- `glass_on_glass`: the bar reads from before, which has no line in it. The
  line returns after the bar and before the bubble. The bubble reads from a
  copy made after that. Nothing is painted after the bubble, so starting from
  the page is safe.
- `glass_stack`: each pane reads from a new copy made just before it. Nothing
  else is painted, so one capture can be both before and page.
- `glass_on_glass_unchanged`: a plain capture, nothing moved.

All offsets are smaller than the reach of 16, and every source lies inside the
image.

**4. Does the bubble show part of the bar's text? Yes.** The line's ink is at
565..=647 × 111..=125, inside the rectangle that is restored. The bubble shows
299 of its 453 ink pixels, at 559..=606 × 121..=135: the word "Glass", with
"s bar" left outside. The shifted paragraph ends at column 524, well before
the line at 552. The bubble's source has 925 pixels that the bar changed, so
a bubble that read the page without the bar would fail the test. In
`glass_stack`, panes 2 and 3 read 3,588 and 4,211 pixels changed by the pane
before.

### While building

1. **Make the checks on the sources permanent assertions.** The plan says
   "check that the source includes changed paragraph pixels and line ink", and
   the same for each later pane of the stack. Assert this in the tests, before
   each shift. Otherwise a later change to the text or font could move the
   letters away, and the tests would pass without proving anything.
2. **Keep the scene tests for orders and labels in the repository**, for all
   three rows, directly and inside a layer. Only the comparison of scenes
   without backdrops is temporary. As the plan says, the screenshots already
   pass today, so these scene tests are the only guard for this task.

### For stage 5

Backdrops that are apart but have different orders no longer share a batch,
even with nothing between them. That is correct and simple, but a batch is now
the smallest group that can share a copy, not the largest. Task 5.5 may want
to join batches itself. No change needed here.

## Result

### What changed

Overlapping read areas now force separate backdrop orders and batches.
Only backdrops use the new sharing limit and batch boundary. Task 2.4
already gave each pane in a split layer the same limit. The six regression
tests keep both numeric order and batch assertions. I added three panes to
the shared D3D11 safety fixture and three screenshot tests with permanent
checks on what the shifted panes read. Production renderer code, shaders,
saved references and tolerances are unchanged.

### Test first

I wrote the pair tests before editing `scene.rs`. I ran the same command
on Windows at each of the three steps below.

```powershell
cargo nextest run --locked -p gpui -E "test(scene::glass_backdrop)" --no-capture --no-fail-fast
```

| Step | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Original scene code | 12 | 4 | 546 |
| Only `max_shared_kind` changed | 12 | 4 | 546 |
| Also stop the backdrop batch at a change of order | 16 | 0 | 546 |

Each cell gives the two numeric orders followed by the batch labels.
**One** means `["backdrops (2)"]`. **Two** means
`["backdrops (1)", "backdrops (1)"]`.

| Second x | Path | Original | Sharing limit only | Both changes |
|---|---|---|---|---|
| 20, visible overlap | Direct | 1, 1 · One | 1, 2 · One | 1, 2 · Two |
| 20, visible overlap | Layer | 1, 2 · One | 1, 2 · One | 1, 2 · Two |
| 57, reach overlap | Direct | 1, 1 · One | 1, 2 · One | 1, 2 · Two |
| 57, reach overlap | Layer | 1, 2 · One | 1, 2 · One | 1, 2 · Two |
| 60, apart | Direct | 1, 1 · One | 1, 1 · One | 1, 1 · One |
| 60, apart | Layer | 1, 1 · One | 1, 1 · One | 1, 1 · One |

All four overlap tests failed in each of the first two runs. Even when
orders differed, the iterator combined both panes until another kind
intervened. The disjoint controls passed throughout.

**Without backdrops**, the temporary comparison from the plan passed
for direct paint and full replay in all three runs. With A at x = 0 and
B at x = 20, the unsorted quad orders were A1, A2, B1, A3, A3, A4,
the underlines A1, A2, A2 and the native view A3. Each finished scene
gave `quads (2)`, `underlines (1)`, `quads (1)`, `underlines (2)`,
`quads (2)`, `native views (1)`, `quads (1)`. I removed the temporary
comparison before the package and workspace runs.

### Screenshot measurements

`cargo nextest run --locked -p glass-screenshot-tests -E "test(glass_stack::)" --no-capture --no-fail-fast`
passed 3 tests, 24 skipped. Each new oracle measured **0, 0, 0**.
The bubble source included **925** shifted paragraph pixels and **299 of
453** label pixels. The second pane in the stack read **4,211** pixels
changed by the first, and the third read **3,588** changed by the second.
The plan review lists those two counts in reverse order. I independently
confirmed the counts with PowerShell and `System.Drawing.Bitmap` by
comparing the source pixels in the unchanged capture with their shifted
counterparts, applying the first pane when computing the second.

I exported and inspected all three 720 × 288 oracle PNGs under
`target/glass-screenshots/task-2.6-references/` in that run, then removed
the temporary export and count logging. The tests generate the expected
images on the same device each run. They assert that the sources contain
the required changes and part of the label without fixing counts to this
device. `git diff --exit-code -- glass/screenshot-tests/references` was clean.

The local three-package run and the GitHub WARP run below gave identical
results for all 16 oracles. Each row applies to both runs.

| Test | Max RGBA channel difference | Changed pixels | Pixels over 2 |
|---|---:|---:|---:|
| `backdrop_in_layer` | 0 | 0 | 0 |
| `backdrop_reach_after` | 0 | 0 | 0 |
| `backdrop_reach_before` | 0 | 0 | 0 |
| `backdrop_shifted` | 0 | 0 | 0 |
| `glass_on_glass` | 0 | 0 | 0 |
| `glass_on_glass_unchanged` | 0 | 0 | 0 |
| `glass_stack` | 0 | 0 | 0 |
| `paragraph_with_backdrop` | 0 | 0 | 0 |
| `rectangles_with_backdrop` | 0 | 0 | 0 |
| `backdrop_clipped_by_parent` | 0 | 0 | 0 |
| `backdrop_in_layer_unchanged` | 0 | 0 | 0 |
| `backdrop_partly_outside_window` | 0 | 0 | 0 |
| `backdrop_under_solid_rectangle` | 0 | 0 | 0 |
| `backdrop_under_text_and_solid` | 0 | 0 | 0 |
| `cached_backdrop_shifted` | 0 | 0 | 0 |
| `cached_backdrop_unchanged` | 0 | 0 | 0 |

Locally, all nine saved-image comparisons also gave **0, 0, 0** each.

### Final local Windows checks

| Command | Output summary |
|---|---|
| `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 597 passed, 2 skipped across 5 binaries. Both safety tests passed. D3D11 debug layer active on this PC, 0 messages on frame 0 and 0 on frame 1. |
| `cargo fmt --all --check` | Exit 0, no output |
| `cargo clippy --locked -p gpui --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 836 passed, 3 skipped across 22 binaries |
| `git diff --check` | Passed |

Cargo warned about the existing unused `workspace.package.publish` field.
Git warned about LF to CRLF conversion in `scene/glass_backdrop.rs`.
I did not run WARP locally, test other platforms or open the interactive
example.

### GitHub WARP results

On 2026-12-23, GitHub ran
`cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast`
on Microsoft Basic Render Driver (WARP, Direct3D feature level 11.1).
The supplied log for nextest run `e9a25548-5108-4bf6-95cc-e1eba91af148`
reported **27 passed, 0 skipped**. Both expected-panic tests passed.
All 16 oracles matched exactly, including `glass_on_glass`,
`glass_on_glass_unchanged` and `glass_stack`.

All nine saved-image comparisons passed. No channel differed by more
than one level.

| Test against saved reference | Max RGBA channel difference | Changed pixels | Pixels over 2 |
|---|---:|---:|---:|
| `backdrop_at_window_edge` | 0 | 0 | 0 |
| `backdrop_in_layer` | 0 | 0 | 0 |
| `backdrop_reach_after` | 0 | 0 | 0 |
| `backdrop_reach_before` | 0 | 0 | 0 |
| `backdrop_shifted` | 1 | 306 | 0 |
| `paragraph` | 1 | 6,318 | 0 |
| `paragraph_with_backdrop` | 1 | 6,318 | 0 |
| `rectangles` | 1 | 100 | 0 |
| `rectangles_with_backdrop` | 1 | 100 | 0 |

### Every changed line in existing GPUI files

`git diff --numstat -- crates` reported +3/−1 in upstream `scene.rs`,
+54 in the fork's scene tests and +8/−1 in the fork's D3D11 fixture.

<details>
<summary>Complete output of <code>git diff --unified=0 -- crates</code></summary>

```diff
diff --git a/crates/gpui/src/scene.rs b/crates/gpui/src/scene.rs
index be79c0a1..39710e14 100644
--- a/crates/gpui/src/scene.rs
+++ b/crates/gpui/src/scene.rs
@@ -490,0 +491 @@ impl PrimitiveKind {
+            Self::Backdrop => Self::NativeView,
@@ -820 +821 @@ impl<'a> Iterator for BatchIterator<'a> {
-                    .next_if(|backdrop| (backdrop.order, batch_kind) < max_order_and_kind)
+                    .next_if(|backdrop| Some(backdrop.order) == first.0)
@@ -859,0 +861 @@ pub enum PrimitiveBatch {
+    /// The read areas of backdrops in this batch are pairwise disjoint, including reach.
diff --git a/crates/gpui/src/scene/glass_backdrop.rs b/crates/gpui/src/scene/glass_backdrop.rs
index 12151865..54cc4a7b 100644
--- a/crates/gpui/src/scene/glass_backdrop.rs
+++ b/crates/gpui/src/scene/glass_backdrop.rs
@@ -160,0 +161,54 @@ mod tests {
+    fn check_pair(left: f32, in_layer: bool, orders: [DrawOrder; 2], batches: &[&str]) {
+        let mut scene = Scene::default();
+        if in_layer {
+            scene.push_layer();
+        }
+        scene.insert_primitive(backdrop());
+        let mut second = backdrop();
+        second.copy.bounds = rect(left, 20., left + 40., 60.);
+        second.copy.content_mask.bounds = second.copy.bounds;
+        scene.insert_primitive(second);
+        if in_layer {
+            scene.pop_layer();
+        }
+
+        let actual = scene
+            .backdrops
+            .iter()
+            .map(|pane| pane.order)
+            .collect::<Vec<_>>();
+        assert_eq!(labels(scene), batches, "paint orders: {actual:?}");
+        assert_eq!(actual, orders);
+    }
+
+    #[test]
+    fn overlapping_backdrops_draw_in_separate_batches() {
+        check_pair(20., false, [1, 2], &["backdrops (1)", "backdrops (1)"]);
+    }
+
+    #[test]
+    fn overlapping_backdrops_draw_in_separate_batches_in_layer() {
+        check_pair(20., true, [1, 2], &["backdrops (1)", "backdrops (1)"]);
+    }
+
+    #[test]
+    fn overlapping_reaches_draw_in_separate_batches() {
+        // Only column 53 belongs to both read areas.
+        check_pair(57., false, [1, 2], &["backdrops (1)", "backdrops (1)"]);
+    }
+
+    #[test]
+    fn overlapping_reaches_draw_in_separate_batches_in_layer() {
+        check_pair(57., true, [1, 2], &["backdrops (1)", "backdrops (1)"]);
+    }
+
+    #[test]
+    fn disjoint_read_areas_share_a_batch() {
+        check_pair(60., false, [1, 1], &["backdrops (2)"]);
+    }
+
+    #[test]
+    fn disjoint_read_areas_share_a_batch_in_layer() {
+        check_pair(60., true, [1, 1], &["backdrops (2)"]);
+    }
+
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
index 9b1ddd18..e93b6dfa 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
@@ -47 +47,8 @@ fn setup() -> Result<(DirectXDevices, D3D11Renderer, Scene)> {
-    for bounds in [rect(8., 8., 24., 16.), rect(48., 36., 16., 12.)] {
+    for bounds in [
+        rect(8., 8., 24., 16.),
+        rect(48., 36., 16., 12.),
+        // Three overlapping panes reuse that allocation across batches.
+        rect(8., 33., 14., 10.),
+        rect(14., 33., 14., 10.),
+        rect(20., 33., 14., 10.),
+    ] {
```

</details>

## Review
**GO.** I found nothing to fix. One item under "Done when" is still open: the
run on GitHub with the WARP numbers. Add them to "Result" once the branch is
pushed, before merging.

### What I ran on this PC

| Check | Result |
|---|---|
| The three packages with `--no-capture` | 597 passed, 2 skipped |
| Oracles and saved references in that run | 16 and 9 comparisons, all 0, 0 and 0 |
| Debug layer | Active, 0 messages in both frames |
| Workspace without `test_keyboard_mapper` | 836 passed, 3 skipped |
| `cargo fmt --all --check` and `git diff --check` | Clean |
| Clippy for the three crates | Clean |

The person checked the example window. I did not run WARP or other platforms.

### Do the tests fail without the change? Yes

I undid the changes in a temporary copy, not here. "Overlapping pairs" comes
from my own random test of 20,000 scenes with clips, nested layers and native
views, each also replayed. It is not part of this change.

| Code | Scene tests that fail | Overlapping pairs in one batch |
|---|---|---:|
| Only `max_shared_kind` undone | The 2 direct overlap tests, orders 1, 1 | 82,478 |
| Only the batch change undone | All 4 overlap tests | 74,572 |
| Both undone | All 4 overlap tests | 129,416 |
| As submitted | None | 0 |

Without the change to `max_shared_kind`, the two overlap tests inside a layer
still pass. That is expected: a split layer already used the limit
`NativeView` (task 2.4). Both changes are needed, and each has a test that
fails without it.

### The other questions

- **Scenes without backdrops keep exactly their orders.** A hash over all
  orders and batch labels of 20,000 random scenes of quads, underlines, native
  views and nested layers, painted and replayed, is the same in all four rows
  above. In the code, every other kind keeps its limit, and the changed
  iterator arm only runs for backdrops.
- **"Result" lists every changed line.** Its diff is identical to
  `git diff --unified=0 -- crates`. `scene.rs`, the only file from GPUI itself,
  has 3 lines added and 1 removed.
- **Nothing changed that the task did not ask for.** The batch change goes
  beyond step 2 of the task, but the goal needs it and the plan review
  approved it. References, tolerances, shaders and the renderer are unchanged.
- **The oracles follow the plan.** Each pane reads from a copy made just
  before it, the label returns between the bar and the bubble, and nothing is
  painted after the last pane. Both points from the plan review are done: the
  sources are checked by permanent assertions, and all six scene tests stay.

"Result" is right about the stack: pane 2 reads 4,211 changed pixels and pane
3 reads 3,588. I had swapped them in the plan review.
