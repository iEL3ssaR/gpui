# Task 2.5: Solid rectangles on top, and the proof that nothing changes

**Plan review needed:** yes

## Goal
A solid rectangle painted on top of the glass is no longer in its copy.
Tests prove that a backdrop that draws its copy back unchanged gives a
picture identical to one without it, in every case this stage knows of.

## Context
Read the stage `README.md`, trap 1 in `glass/docs/architecture.md`, and the
"Result" of tasks 2.2 and 2.4.

**How solid rectangles are drawn** (`crates/gpui_renderer_d3d11/`):
- `D3D11Renderer::render` calls `draw_opaque_quads(scene.quads.len())` before
  the first batch. `OpaqueQuadPipeline::draw` draws every quad, last first:
  it sets the batch start to `quad_count - 1`, and `opaque_quad_vertex` in
  `shaders.hlsl` counts down from there. It keeps only solid rectangles
  (`is_opaque_rectangle`) and writes their depth.
- `quad_vertex` skips solid rectangles, so the quad batches never draw
  them. They are drawn **only** in that first pass.
- Every later batch tests depth with `D3D11_COMPARISON_GREATER` at
  `quad_depth(quad_cursor, ...)`, so a solid rectangle that comes later hides
  it.

So a solid rectangle painted on top of the glass is already in the picture
when the glass copies it: **trap 1**. A copy drawn back unchanged hides that,
because the depth test also keeps the glass from drawing over that rectangle.
Only a shifted copy shows it.

**Where to split.** `scene.quads` is sorted by order, and at a shared order
quads are drawn before backdrops. The solid rectangles that belong before a
backdrop are therefore the quads with an order up to the backdrop's.
`partition_point` on `scene.quads` finds them.

**Depth range.** The render loop narrows the viewport's depth range for every
batch that is not quads. The solid rectangle pass needs the full range.

## Instructions
1. **Test first.** `backdrop_under_solid_rectangle`, with an oracle ("How to
   build the oracle" in the stage `README.md`): a solid rectangle painted
   after the glass covers part of it, and a second solid rectangle painted
   before the glass lies under it. Reach 16 px, offset (12, 8) px. See it
   fail: the shifted copy shows a ghost of the rectangle on top.

   The before capture holds the rectangle under the glass and **not** the one
   on top. The page capture holds both. Take the one on top from the page with
   the helper from task 2.4, and place it where that helper's check holds. Its
   ghost must not be hidden: part of the glass 12 px right of it and 8 px
   below it stays uncovered.

2. **Draw solid rectangles in parts.** Before the first batch, draw the solid
   rectangles up to the first backdrops batch. After each backdrops batch,
   draw those up to the next one, or up to the end. A scene without
   backdrops is one part, exactly as today. Give `OpaqueQuadPipeline::draw` a
   range instead of a count. Keep the code that finds the parts in the glass
   module, and the lines added to `directx_renderer.rs` few.

3. **Prove that an unchanged copy changes nothing.** One test per case. Each
   draws the scene with backdrops at offset zero. The oracle is a plain
   capture of the same scene without them, with no pixels moved. It demands
   identical pixels:
   - the paragraph, with glass over the text. Also compare with
     `paragraph.png`;
   - the rectangles, with glass over the rounded corners. Also compare with
     `rectangles.png`;
   - glass partly outside the window;
   - glass in a parent that clips it;
   - text and a solid rectangle painted on the glass;
   - glass inside `Window::paint_layer`;
   - glass in a cached view, on the second frame, after the view was reused
     (trap 3). Assert that the view did not render again.

   Use 1x for some and 2x for others, and say which in "Result".

4. **Trap 3 with a shifted copy.** The cached view from step 3 again, with
   offset (12, 8) px. The second frame must match its oracle, built as in
   step 1: the before capture holds everything painted before the glass,
   inside and outside the cached view, and nothing after it. Task 2.1 proved
   that the backdrop survives a replay. This proves it is still drawn right
   after one.

## Out of scope
Backdrops on backdrops (task 2.6). The wgpu and Metal renderers have a
similar first pass for solid rectangles, but they do not draw backdrops.

## For the person
In the example, with the offset on, the ghost of the label inside the bar is
gone. With the offset off, the glass should be invisible.

## Done when
- [ ] `backdrop_under_solid_rectangle` fails before step 2 and passes after.
      "Result" shows both runs.
- [ ] Every test in step 3 measures 0, 0 and 0 against its oracle. The first
      two also measure 0, 0 and 0 against their saved references on this PC.
- [ ] With the draw shader temporarily adding 1/255 to red, the step 3 tests
      fail. Undo that change.
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, including the existing `headless_renderer_` tests.
- [ ] The screenshot tests pass on GitHub. "Result" gives the WARP numbers.
- [ ] `cargo fmt --all --check`, and clippy for `gpui_renderer_d3d11` and
      `glass-screenshot-tests`.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [ ] "Result" lists every changed line in GPUI's existing files.

---

## Plan

### Reproduce the ghost first

For all nine tests, capture the actual frame first and use
`OracleViews::capture` for each glass-free view in that same window.
Run `backdrop_under_solid_rectangle` at **1x** before changing D3D11.
Use a 192 × 112 window and half-open device-pixel ranges. Paint navy,
a solid teal rectangle at `72..116 × 44..80`, the pane at
`64..160 × 40..96` with reach 16 and offset (12, 8), then a solid red
rectangle at `88..96 × 56..68`. Use opaque fills with square corners
and no borders so both rectangles take the opaque path.

- **Before** captures only navy and teal. **Page** captures navy, teal
  and red. Neither contains glass.
- Clone page. Use `shift_pixels` to fill the pane from immutable before
  at `52..148 × 32..88`. The teal edges must move. Use `restore_item`
  to check the background and restore red from page. The original and
  sampled patches under red are both teal (source `76..84 × 48..60`).
- The entire ghost at `100..108 × 64..76` is exposed inside the pane.
  Expect 96 red pixels there instead of teal before the fix. Inspect
  the images and record the failing measurements. Rerun the same test
  immediately after the renderer change and require 0, 0, 0.

### Split the opaque pass at batch boundaries

Keep the single scene upload. In the D3D11 glass module, find a half-open
range of **all** quad indices from a start index and the next backdrop
index. For the next backdrop's order, use `partition_point` on the sorted
quad suffix with `quad.order <= backdrop.order` and add the start back.
Equal orders belong before the pane because `Quad` sorts before `Backdrop`.
If there is no next backdrop, end at `scene.quads.len()`.

1. Before the loop, start at quad 0 and look up backdrop 0. Keep the
   existing nonempty draw guard and label it with the part's length.
2. In the `Backdrops(range)` arm, finish copying and drawing **every**
   pane in the range before issuing another opaque draw. Start the next
   part at `quad_cursor` and look up `scene.backdrops.get(range.end)`.
   The cursor equals the previous cut because the ordinary quad batches
   have now consumed exactly that prefix. No quad batch can occur between
   panes of one batch. Skip empty parts, including an empty tail.
3. With no backdrops the first lookup gives the whole `0..len` directly.
   There is no partition search, second batch walk, extra viewport call
   or later opaque draw. This gives exactly one original reverse draw
   for nonempty quads and zero draws for an empty list.

Pass the range through `draw_opaque_quads` to `OpaqueQuadPipeline::draw`.
Guard against empty ranges before subtracting, validate the absolute start
and count with `ensure_range`, set the batch start to `end - 1` and draw
`end - start` instances. The existing shader counts down to `start` and
filters solid rectangles. The ordinary quad shader still skips them.

`pre_draw` sets the full 0–1 viewport and clears depth to zero once.
Keep the collapsed viewport through the entire backdrop batch, then
restore 0–1 **before each nonempty subsequent opaque part**. The next
ordinary batch sets its own range as today. Keep one depth buffer, the
frame's `quad_depth_scale(scene.quads.len())` and absolute quad IDs.
Only ordinary quad batches advance `quad_cursor`, including skipped solids.

With strict `GREATER`, only opaque draws write depth. At cursor k the
backdrop tests at `quad_depth(k, scale)`, above earlier solids. The first
following quad can have that same depth because the backdrop wrote none.
Later solids beat earlier ones, and within a part the highest index wins
where solids overlap. A non-quad batch at cursor k still fails against a
solid of index k or greater already drawn in its part, including equality.
No later part can occlude or enter an earlier copy.

### Seven zero-offset comparisons

Use `paint_backdrop` with reach 16. Each row describes the **entire oracle
capture**, made without glass on the same device. The actual frame adds
only the indicated pane. Compare every RGBA pixel without moving any.
Coordinates here are logical pixels.

| Test | Scale | Plain capture | Pane in the actual frame |
|---|---|---|---|
| `paragraph_with_backdrop` | 2x | Existing 560 × 288 cream page and full paragraph | Existing full-window pane after the text. Also check `paragraph.png` |
| `rectangles_with_backdrop` | 1x | Existing 384 × 192 navy page and all three rectangles | Absolute overlay across both rounded rectangles and their corners. Also check `rectangles.png` |
| Partly outside the window | 1x | 96 × 80 gold page with teal vertical and pink horizontal stripes | After the stripes, from (−12, −8) to (72, 56), extending past both window edges |
| Clipped by a parent | 2x | Same striped page and an `overflow_hidden` parent at `24..72 × 16..56` | Child pane spans `8..88 × 8..72`, crossing all four clip edges |
| Text and solid on top | 2x | Navy page, teal rectangle, translucent strip, white IBM Plex Sans label on the strip and a solid red rectangle covering part of the lettering | Between teal and the strip, beneath all three later items. The strip advances the cursor before the text so a collapsed opaque depth would let text through red |
| Inside `Window::paint_layer` | 1x | Navy page and one layer containing a teal fill then a translucent orange mark | Between the fill and mark in that same layer, overlapping both |
| Cached child | 2x | Frame-two navy page, parent stripe, child teal rectangle and red mark as below | Replayed between the child's two rectangles |

### Both cached tests

Reuse the geometry of `backdrop_under_solid_rectangle` in logical pixels
at **2x**, with offset zero or (12, 8) respectively. The parent
paints navy and a full-height stripe at `132..140` before a fixed-size
cached child. The child paints teal, the pane, then red. Open and scale
the window with a placeholder root first, since opening and resizing can
already draw. Install the parent and its one `Entity::cached` child for
frame one. Check one render each. Change only the parent's stripe from
purple to yellow and notify only the parent. Let GPUI's test update draw
frame two. Assert two parent renders and still one child render. Read
that frame via `HeadlessAppContext::capture_screenshot` before replacing
the root for any oracle capture. Avoid an extra `window.draw` or refresh.

For the zero-offset row use the complete uncached page above. For the
**shifted cached test at 2x**, capture **before** with navy, the yellow
parent stripe and the child's teal fill only. **Page** adds red. Both
are uncached and glass-free. Clone page, shift from before alone, then
use `restore_item` as in the first test. In device pixels the pane is
`128..320 × 80..192`, reach 32, offset (24, 16), source
`104..296 × 64..176`, red `176..192 × 112..136` and the exposed ghost
`200..216 × 128..152`. Both the new parent stripe and replayed teal
edges must move inside the pane.

### Files and verification

Estimates under `crates/gpui_renderer_d3d11/src/` cover every existing
GPUI file I expect to touch.

| File | Estimated change |
|---|---|
| `directx_renderer.rs` (only upstream file) | About 15–20 lines added and 11–14 removed around the initial draw, backdrop arm, two range signatures, validation, draw arguments and comments |
| `directx_renderer/glass_backdrop.rs` (fork) | About 25–35 lines for the cut and drawing the next part after a batch |
| `glass_backdrop.hlsl` (fork) | Temporary one-line red-channel change for verification, zero final diff |

Under `glass/screenshot-tests/src/`, factor the exact comparison and
failure images out of `screenshot_with_oracle` in `screenshot.rs` (about
40–60 lines). Keep existing callers' same-name PNG checks. Allow an exact
oracle alone or a subsequent check of a named existing PNG using the
same actual image. Use only the two named references above. Keep the
paragraph check, share the rectangles layout and declare a child module
in `scenes.rs` (about 15–25 lines). Put the new cases and replay setup in
new `scenes/solid_rectangles.rs`. Leave PNGs, limits, pixel helpers,
`shaders.hlsl`, scene ordering, other backends and the example unchanged.

With reference updates off, record the focused failure and pass, then
all nine oracle triples and both local PNG triples. Temporarily add
1/255 to fragment red, run all seven zero-offset tests with
`--no-fail-fast` and confirm each fails its oracle. Restore the shader,
verify its diff is empty and rerun. Run the package and workspace commands
under Done when, including `headless_renderer_`, format and locked
all-target clippy with warnings denied for both crates. Include the
commands, scales and `git diff --unified=0 -- crates` in Result. Report
GitHub WARP measurements separately once the workflow log is available.

## Plan review
**GO**, with the two points under "While building". They are part of the plan
now and need no new one.

I built the plan's renderer change in a temporary copy of the repository,
with the two shifted tests, the zero-offset cached test and the text row.
With the change, these and all existing tests of both crates passed (31 of
31) on this PC, and the debug layer reported 0 messages. I did not build the
other five zero-offset tests and did not run WARP. Nothing in this repository
changed except this section.

### The five questions

**1. Does a solid rectangle in a later part still hide everything with a
lower order that is drawn after it? Yes.** Solid index `s` writes depth
`(s + 1) * scale`. Everything of a lower order is drawn while the cursor is
at most `s`, or is a quad with an index below `s`, so its depth is at most
equal and `GREATER` rejects it. The depth scale and the quad numbers belong
to the whole frame, so this does not depend on the part. Only the opaque
pipeline writes depth, so the glass cannot block a later solid. No quads can
sit between the panes of one batch, because a quad sorts before a backdrop
at a shared order. The cursor is therefore exactly where the last part ended.

**2. Does each part use the full depth range? Yes.** The first part gets it
from `pre_draw`. Later parts need the reset, because the backdrop batch left
the range collapsed. Without the reset, my version of the row "Text and solid
on top" failed with 272 wrong pixels. **No other test noticed**, so that row
is the only guard. See point 2.

**3. Are scenes without backdrops drawn exactly as today? Yes.** The first
lookup finds no backdrop and returns `0..len`. That gives the same batch
start, instance count, label and viewport as now. An empty list still draws
nothing.

**4. Can the rectangle hide its own ghost? No.** The rectangle covers columns
88 to 95 and the ghost columns 100 to 107. The ghost lies inside the pane,
and nothing is painted over it. Before the fix I measured 96 red pixels
there, and exactly 96 changed pixels against the oracle. The cached test at
2x gave 384, also all of the ghost. `restore_item` holds in both: the pixels
under red are teal with and without the shift.

**5. Does every oracle say what its captures contain? Yes, and correctly.**

| Test | Moved pixels come from | Holds the later red? |
|---|---|---|
| `backdrop_under_solid_rectangle` | Navy and teal | No. It is only in the page |
| Cached, shifted | Navy, yellow stripe and teal | No. It is only in the page |
| The seven at offset zero | Nothing is moved | The plain capture holds the whole scene without glass |

The cached setup works as described: one render each on frame one, then two
for the parent and still one for the child. The stripe changes colour, so a
picture kept from frame one would fail too.

### While building

1. **Add a test with two panes.** All nine tests have one pane, so none
   checks that a part *ends* at the next pane. I made the renderer draw all
   remaining solids after the first pane: every screenshot test still passed.
   Task 2.6 would not catch it either, because it asks for no solid
   rectangle painted after a second pane.

   Add one test, `solid_rectangles_stop_at_the_next_backdrop`, to the
   existing `tests` module in `directx_renderer/glass_backdrop.rs`. It is a
   96 × 48 scene, painted in this order. Both panes have reach 8 and
   offset (8, 0).

   | Item | x, y, width, height |
   |---|---|
   | Solid blue background | 0, 0, 96, 48 |
   | Pane 1 | 8, 8, 64, 32 |
   | Solid red | 16, 16, 4, 8 |
   | Pane 2 | 12, 12, 48, 20 |
   | Solid white | 40, 16, 4, 8 |

   At y = 20, expect red at x = 25 (pane 2 shows red, moved once), blue at 33
   (no ghost of red from pane 1), white at 41 and blue at 49 (no ghost of
   white). With the mistake above, 49 is white. This is one part of a pane on
   a pane, but it tests this task's split, so it belongs here and not in 2.6.

2. **Show that both guards work.** After the fix, make each mistake below
   once, run the tests, and undo it. Put the results in "Result".

   | Temporary mistake | Must fail |
   |---|---|
   | Do not reset the depth range before a later part | The row "Text and solid on top" |
   | Let every later part run to the end of the scene | The new two-pane test |

   If the first one passes, the red rectangle does not cover any letters, or
   the strip is not under them. Move them.

## Result

### What changed

D3D11 now draws solid rectangles up to the next backdrops batch. The first
part starts at zero. Each later part starts at the ordinary quad cursor
after every pane in the batch has drawn. The cut includes quads at the
next pane's order. Each nonempty part draws backwards using absolute
indices, the same depth buffer and the frame's depth scale. Later parts
restore the full viewport depth range. Without backdrops the first range
covers all quads, with one draw if nonempty and none otherwise.

Added the two-pane renderer test and the screenshot cases in the plan.
Each cached test observed parent and child render counts of (1, 1) and
then (2, 1). The second frame used the yellow parent stripe. Each shifted
oracle read only the earlier paint, then restored the red mark from the
page after checking the background under it.

### Before and after the split

I wrote `backdrop_under_solid_rectangle` first and ran it before changing
the renderer. I then added the two-pane test and ran it with the original
drawing code. I repeated both commands immediately after the split.

```powershell
cargo nextest run --locked -p glass-screenshot-tests -E "test(backdrop_under_solid_rectangle)" --no-capture
cargo nextest run --locked -p gpui_renderer_d3d11 -E "test(solid_rectangles_stop_at_the_next_backdrop)" --no-capture
```

| Test | Before | After |
|---|---|---|
| `backdrop_under_solid_rectangle` | Failed **201, 96, 96**. The only difference was a second red rectangle at `100..108 × 64..76` where the oracle showed teal | Passed **0, 0, 0** |
| `solid_rectangles_stop_at_the_next_backdrop` | Failed at (33, 20), red instead of blue | Passed. At y = 20, x = 25, 33, 41 and 49 were red, blue, white and blue respectively |

I inspected the actual, oracle and difference images for the first
failure. The second test uses a 96 × 48 offscreen target in device pixels.

### Deliberate failures

I made the following changes one at a time and undid each before the
next run. I checked each restored file with `git hash-object --no-filters`
against its value before the change.

1. Omitted the viewport reset before the later opaque draw and ran
   `cargo nextest run --locked -p glass-screenshot-tests -E "test(backdrop_under_text_and_solid)" --no-capture`.
   It failed **255, 667, 667**. The white lettering showed through the
   red rectangle in the actual image.
2. Used the end of the backdrop list for every later cut. Repeating
   the two-pane command above failed at **(49, 20)**, white instead
   of blue. The other three assertions passed.
3. Added 1/255 to red in `glass_backdrop_fragment` and ran the seven
   zero-offset tests below. **All seven failed their exact oracle**,
   even though no pixel exceeded two levels. I restored the shader.
   `git diff --exit-code -- crates/gpui_renderer_d3d11/src/glass_backdrop.hlsl glass/screenshot-tests/references`
   produced no diff.

```powershell
cargo nextest run --locked -p glass-screenshot-tests -E "test(with_backdrop) | test(unchanged) | test(backdrop_under_text_and_solid) | test(backdrop_partly_outside_window) | test(backdrop_clipped_by_parent)" --no-capture --no-fail-fast
```

### Screenshot measurements on Windows

Triples give maximum RGBA channel difference, changed pixels and pixels
over two levels. The final column shows the deliberate shader failures.
Both shifted cases were excluded from that run.

| Test | Scale | Correct shader vs oracle | Red + 1/255 vs oracle |
|---|---|---|---|
| `backdrop_under_solid_rectangle` | 1x | 0, 0, 0 | — |
| `paragraph_with_backdrop` | 2x | 0, 0, 0 | 1, 645120, 0 |
| `rectangles_with_backdrop` | 1x | 0, 0, 0 | 1, 61608, 0 |
| `backdrop_partly_outside_window` | 1x | 0, 0, 0 | 1, 1952, 0 |
| `backdrop_clipped_by_parent` | 2x | 0, 0, 0 | 1, 4992, 0 |
| `backdrop_under_text_and_solid` | 2x | 0, 0, 0 | 1, 19456, 0 |
| `backdrop_in_layer_unchanged` | 1x | 0, 0, 0 | 1, 5280, 0 |
| `cached_backdrop_unchanged` | 2x | 0, 0, 0 | 1, 19328, 0 |
| `cached_backdrop_shifted` | 2x | 0, 0, 0 | — |

I ran the following command before the deliberate failures and again
after restoring the shader. Both runs passed all nine tests, 15 skipped.
`paragraph_with_backdrop` against `paragraph.png` and
`rectangles_with_backdrop` against `rectangles.png` each measured
**0, 0, 0** on both runs and in the final package run.

```powershell
cargo nextest run --locked -p glass-screenshot-tests -E "test(solid_rectangles::) | test(with_backdrop)" --no-capture --no-fail-fast
```

On the second run I temporarily saved the seven other matching oracle
images to `target/glass-screenshots/task-2.5-references/` for inspection.
I looked at all seven PNGs and removed the temporary export code, verifying
the original file hash. These are local reference images. As planned,
those tests generate their expected pixels on the same device each run.
Reference updates stayed off. No tracked PNG or tolerance changed.

The package run also measured **0, 0, 0** against both oracle and saved
reference for each of `backdrop_shifted`, `backdrop_reach_after`,
`backdrop_reach_before` and `backdrop_in_layer` (all 1x). The remaining
saved-reference comparisons for `backdrop_at_window_edge` (1x),
`paragraph` (2x) and `rectangles` (1x) each measured **0, 0, 0**.

### Final checks

| Command | Output summary |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | **35 passed, 0 skipped**. All four enabled `headless_renderer_` tests passed. D3D11 debug layer active, 0 messages on frames 0 and 1 |
| `cargo fmt --all --check` | Exit 0, no output |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | **827 passed, 3 skipped** across 22 binaries |
| `git diff --check` | Passed |

Cargo warned about the existing unused `workspace.package.publish` field.
Git warned about LF to CRLF conversion in `scenes.rs`. I did not run
GitHub, WARP, other platforms or the interactive example.

### Every change to existing GPUI files

`git diff --numstat -- crates` reported 16 additions and 12 deletions in
the upstream renderer file and 80 additions and 6 deletions in the fork's
glass module, including the two-pane test.

<details>
<summary>Complete output of <code>git diff --unified=0 -- crates</code></summary>

```diff
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer.rs b/crates/gpui_renderer_d3d11/src/directx_renderer.rs
index 146c1371..64e3bea5 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer.rs
@@ -501 +501,2 @@ impl D3D11Renderer {
-        if !scene.quads.is_empty() {
+        let opaque = glass_backdrop::opaque_quad_range(scene, 0, 0);
+        if !opaque.is_empty() {
@@ -505 +506 @@ impl D3D11Renderer {
-                    HSTRING::from(format!("opaque quads ({})", scene.quads.len())),
+                    HSTRING::from(format!("opaque quads ({})", opaque.len())),
@@ -508 +509 @@ impl D3D11Renderer {
-            self.draw_opaque_quads(scene.quads.len())?;
+            self.draw_opaque_quads(opaque)?;
@@ -554 +555,3 @@ impl D3D11Renderer {
-                PrimitiveBatch::Backdrops(range) => self.draw_backdrops(&scene.backdrops[range]),
+                PrimitiveBatch::Backdrops(range) => {
+                    self.draw_backdrops(scene, range, quad_cursor as usize)
+                }
@@ -675 +678 @@ impl D3D11Renderer {
-    fn draw_opaque_quads(&self, quad_count: usize) -> Result<()> {
+    fn draw_opaque_quads(&self, range: Range<usize>) -> Result<()> {
@@ -684 +687 @@ impl D3D11Renderer {
-            quad_count as u32,
+            range,
@@ -1403 +1406 @@ impl<T> PipelineState<T> {
-/// Draws opaque rectangles ahead of everything else, writing depth so that
+/// Draws opaque rectangles up to the next backdrop, writing depth so that
@@ -1430 +1433 @@ impl OpaqueQuadPipeline {
-    /// Draws every quad, last first. The vertex shader drops all but opaque
+    /// Draws the range in reverse. The vertex shader drops all but opaque
@@ -1437 +1440 @@ impl OpaqueQuadPipeline {
-        quad_count: u32,
+        range: Range<usize>,
@@ -1439 +1442 @@ impl OpaqueQuadPipeline {
-        if quad_count == 0 {
+        if range.is_empty() {
@@ -1442 +1445,2 @@ impl OpaqueQuadPipeline {
-        quad_pipeline.ensure_range(0, quad_count)?;
+        let quad_count = range.len() as u32;
+        quad_pipeline.ensure_range(range.start as u32, quad_count)?;
@@ -1445 +1449 @@ impl OpaqueQuadPipeline {
-        update_batch_start(device_context, batch_params_buffer, quad_count - 1)?;
+        update_batch_start(device_context, batch_params_buffer, (range.end - 1) as u32)?;
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
index c209771b..10dbd755 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
@@ -1,0 +2 @@ use std::mem::{offset_of, size_of};
+use std::ops::Range;
@@ -175,0 +177,10 @@ fn rect(bounds: Bounds<ScaledPixels>) -> [f32; 4] {
+/// At equal order quads draw before backdrops. Keep absolute indices so
+/// the depth of each quad stays the same across all parts of the frame.
+pub(super) fn opaque_quad_range(scene: &Scene, start: usize, next_backdrop: usize) -> Range<usize> {
+    let end = match scene.backdrops.get(next_backdrop) {
+        Some(next) => start + scene.quads[start..].partition_point(|quad| quad.order <= next.order),
+        None => scene.quads.len(),
+    };
+    start..end
+}
+
@@ -185,2 +196,8 @@ impl D3D11Renderer {
-    pub(super) fn draw_backdrops(&mut self, backdrops: &[Backdrop]) -> Result<()> {
-        for backdrop in backdrops {
+    pub(super) fn draw_backdrops(
+        &mut self,
+        scene: &Scene,
+        range: Range<usize>,
+        quad_cursor: usize,
+    ) -> Result<()> {
+        let next_backdrop = range.end;
+        for backdrop in &scene.backdrops[range] {
@@ -193,0 +211,8 @@ impl D3D11Renderer {
+        // The ordinary quad batches consumed the previous part. No quads
+        // can fall between panes of this batch, so the cursor is its end.
+        let opaque = opaque_quad_range(scene, quad_cursor, next_backdrop);
+        if !opaque.is_empty() {
+            // Backdrops used a fixed depth. Quads need their individual depths.
+            self.set_viewport_depth_range(0.0, 1.0)?;
+            self.draw_opaque_quads(opaque)?;
+        }
@@ -277,3 +302,2 @@ mod tests {
-    #[test]
-    fn backdrop_texture_lifetime() -> Result<()> {
-        let mut renderer = D3D11Renderer::new_offscreen(
+    fn offscreen_renderer() -> Result<D3D11Renderer> {
+        D3D11Renderer::new_offscreen(
@@ -287 +311,51 @@ mod tests {
-        )?;
+        )
+    }
+
+    #[test]
+    fn solid_rectangles_stop_at_the_next_backdrop() -> Result<()> {
+        let bounds = |x, y, w, h| {
+            Bounds::new(
+                point(ScaledPixels(x), ScaledPixels(y)),
+                size(ScaledPixels(w), ScaledPixels(h)),
+            )
+        };
+        let solid = |bounds, color: gpui::Hsla| Quad {
+            bounds,
+            content_mask: ContentMask { bounds },
+            background: color.into(),
+            ..Default::default()
+        };
+        let pane = |bounds| Backdrop {
+            order: 0,
+            copy: BackdropCopy {
+                bounds,
+                content_mask: ContentMask { bounds },
+                reach: ScaledPixels(8.),
+            },
+            drawing: BackdropDrawing {
+                offset: point(ScaledPixels(8.), ScaledPixels(0.)),
+            },
+        };
+        let mut scene = Scene::default();
+        scene.insert_primitive(solid(bounds(0., 0., 96., 48.), gpui::blue()));
+        scene.insert_primitive(pane(bounds(8., 8., 64., 32.)));
+        scene.insert_primitive(solid(bounds(16., 16., 4., 8.), gpui::red()));
+        scene.insert_primitive(pane(bounds(12., 12., 48., 20.)));
+        scene.insert_primitive(solid(bounds(40., 16., 4., 8.), gpui::white()));
+        scene.finish();
+
+        let mut renderer = offscreen_renderer()?;
+        renderer.try_resize(size(DevicePixels(96), DevicePixels(48)))?;
+        renderer.render(&scene, BLACK)?;
+        let image = renderer.read_render_target()?;
+        // Only the second pane sees red. Neither pane should see white.
+        assert_eq!(image.get_pixel(25, 20).0, [255, 0, 0, 255]);
+        assert_eq!(image.get_pixel(33, 20).0, [0, 0, 255, 255]);
+        assert_eq!(image.get_pixel(41, 20).0, [255, 255, 255, 255]);
+        assert_eq!(image.get_pixel(49, 20).0, [0, 0, 255, 255]);
+        Ok(())
+    }
+
+    #[test]
+    fn backdrop_texture_lifetime() -> Result<()> {
+        let mut renderer = offscreen_renderer()?;
```

</details>

## Review
**GO.** One item under "Done when" is still open: the GitHub run with its
WARP numbers. It can only run after the push. Add the numbers to "Result"
before merging.

I ran everything on this PC. The deliberate mistakes were made in a temporary
copy with the same uncommitted changes, so the files here were never touched.
Their hashes were the same before and after.

### Checks

| Check | Result |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 35 passed. Every oracle and saved reference 0, 0, 0. Debug layer active, 0 messages |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 827 passed, 3 skipped |
| `cargo fmt --all --check` | Passed |
| `cargo clippy --locked -p CRATE --all-targets -- -D warnings`, both crates | Passed |

### Deliberate mistakes

Each time I ran all the screenshot tests, not only the one that should fail.
For the last two I also ran the renderer tests.

| Mistake | What failed |
|---|---|
| Split undone: both renderer files back to the last commit | `backdrop_under_solid_rectangle` (201, 96, 96) and `cached_backdrop_shifted` (201, 384, 384). Nothing else |
| Shader adds 1/255 to red | All seven zero-offset tests, with the same numbers as in "Result". The six shifted tests with an oracle failed too |
| Depth range not reset before a later part | Only `backdrop_under_text_and_solid` (255, 667, 667) |
| Later parts run to the end of the scene | Only `solid_rectangles_stop_at_the_next_backdrop`, white at (49, 20) |

The wrong pixels in the first row are exactly the size of the ghost: 8 × 12
at 1x and 16 × 24 at 2x.

### The other questions

- **Scenes without backdrops are drawn exactly as before.** I checked this in
  the code. The first range is `0..scene.quads.len()`, which gives the same
  buffer check, batch start, instance count and label as the old code. An
  empty list still skips the draw. The only other changed line in the render
  loop is the backdrops arm, which such a scene never reaches. `paragraph`
  and `rectangles` match their saved references with the old and the new
  renderer.
- **"Result" lists every changed line in GPUI's files.** I compared its diff
  with `git diff --unified=0 -- crates`: identical. One existing GPUI file
  changed, 16 lines added and 12 removed. The two changed comments there
  described the old behaviour, so they had to change.
- **Nothing changed that the task did not ask for.** No reference image,
  tolerance, shader or pixel helper changed. The shared helpers in the test
  files (`offscreen_renderer`, `overlay`, `check_oracle`) avoid repeating
  code, and `screenshot_against` was removed because nothing used it any
  more. These are all files of this fork.
- **The oracles hold what the plan says.** Both shifted tests read the moved
  pixels from a capture without the red rectangle. The cached tests capture
  the second frame, with the child rendered once.

### For later, not for this task

`prepare_output` now runs just before the comparison, not at the start of a
test. If a test stops earlier, for example on a wrong render count, the images
of an older failure stay in `target/glass-screenshots`. The test still fails.
Only the leftover images can confuse.
