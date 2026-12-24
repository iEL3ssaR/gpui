# Task 3.1: The strength in the scene, and the tools to check a blur

**Plan review needed:** yes

## Goal
An element can paint a backdrop with a blur strength. The scene keeps it, and
the backdrop reads far enough around itself. The tests have an exact Gaussian to
compare with. No renderer blurs yet, so every picture stays the same.

## Context
Read the stage `README.md` first.

- **The scene item:** `Backdrop` in `crates/gpui/src/scene/glass_backdrop.rs`
  has `order`, `copy` (`BackdropCopy`: bounds, content mask, reach) and
  `drawing` (`BackdropDrawing`: the test offset). `read_bounds()` is the
  visible part, grown by `copy.reach`. Both the drawing order (`order_bounds`)
  and `DirectXResources::copy_backdrop` use it.
- **Painting:** `paint_backdrop`, `paint_backdrop_with_offset` and
  `insert_backdrop` in `crates/gpui/src/window/glass_backdrop.rs`. The last one
  scales, rounds and clamps.
- **`Backdrop` is written out field by field** in the tests of both files above,
  and in the tests of
  `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs` and
  `glass_backdrop/safety.rs`.
- **Checking pictures:** `glass/screenshot-tests/src/oracle.rs` works on images
  only and runs on every system. `compare.rs` holds the limits, and
  `check_oracle` in `screenshot.rs` demands an exact match.
- **Old failure images.** `prepare_output` deletes the images of a test's last
  failure. `check_oracle` calls it, just before comparing. If a test stops
  earlier, the old images stay in `target/glass-screenshots` and look like the
  result of this run (review of task 2.5). `screenshot` already calls it first.

## Instructions
1. **Old failure images.** Test first: put a file with the name of a made-up
   scene in the output folder, run `screenshot_against_oracle` with a
   `build_expected` that returns an error, and see that the file is still
   there. Then call `prepare_output` at the start of `screenshot_against_oracle`
   and of `screenshot_after_update`. Cover both functions. Delete only the files
   of that one scene: nextest runs other tests at the same time.

2. **The strength in the scene item.** Add `blur: ScaledPixels` to `Backdrop`,
   between `copy` and `drawing`: the standard deviation in device pixels, not
   rounded. Zero means sharp.

3. **The reach of a blur.** Add one function next to `Backdrop` that gives how
   far a blur reads: `ceil(3 * blur)`. The renderer will use the same function.
   A backdrop's `copy.reach` is the caller's reach, scaled and rounded up as
   now, **plus** this. The caller's reach keeps its meaning: how far the shader
   may look. Do not change `read_bounds()`, `order_bounds` or the copy step.

4. **Painting.** Add `Window::paint_blurred_backdrop(bounds, reach, blur)`, with
   `blur` in logical pixels. Negative and NaN count as zero. More than 64 device
   pixels counts as 64: name that limit in one place. Leave
   `paint_backdrop` and `paint_backdrop_with_offset` as they are, so the tests
   of stage 2 do not change.

5. **The exact Gaussian**, in `oracle.rs`. It takes a picture, a rectangle in
   device pixels and a strength in device pixels. It returns the blurred
   rectangle.
   - Work in `f64`, go out to 5 deviations, divide by the sum of the weights,
     and round only at the very end.
   - All four channels, as stored.
   - Outside the picture, repeat its edge pixels. That is what the copy does at
     the edge of the window.
   - It must share no code or constants with the renderer. Say in its doc
     comment what the picture may hold, as `shift_pixels` does.

6. **Compare a blur.** Add a check next to `check_oracle`: outside the glass
   rectangle every pixel must be equal, inside no channel may differ by more
   than a given number of levels. No pixels are excused. Print the largest
   difference inside and outside, also when it passes. On failure, save the same
   three images as now. `check_oracle` itself keeps demanding exact equality.

7. **Test the tools without a renderer**, so also on other systems:
   - A flat colour with alpha below 255 stays exactly the same.
   - One white pixel on black, at a strength of about 2, gives values that you
     worked out from the formula and wrote in the test. Not values printed by
     the function.
   - An edge between black and white is symmetrical around the edge.
   - A bright column at the picture's edge spreads as if it went on outside.
   - The comparison fails for one pixel that is 1 level off outside the glass,
     and for one that is 1 level over the limit inside. It passes exactly at the
     limit.

8. **Test the scene** in `scene/glass_backdrop.rs` and
   `window/glass_backdrop.rs`:
   - The numbers at 2x, with a fractional strength such as 3.1 px. Also a
     negative one, NaN and one above the limit.
   - A strength of zero gives the same `Backdrop` as `paint_backdrop`.
   - An item painted after the glass that lies only in the reach **of the blur**
     is drawn after it (trap 2). Without step 3 this test fails.
   - A cached view keeps the strength when it is replayed (trap 3).

9. Update `glass/screenshot-tests/README.md`: what the new check compares, and
   when to use it instead of an exact oracle.

## Out of scope
Any change to a renderer, except `blur` in the tests that write out a
`Backdrop`. The example window (task 3.4). Pictures of names that no longer
exist in `target/glass-screenshots`.

## Done when
- [x] The tests in steps 1 and 8 fail before their change and pass after.
      "Result" shows both.
- [x] The Gaussian with a strength that is 10% too large fails its tests. Undo
      that change.
- [x] `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes. Every existing oracle and reference still measures 0, 0 and 0 on
      this PC.
- [ ] The screenshot tests pass on GitHub. "Result" gives the WARP numbers.
- [x] `cargo fmt --all --check`, and clippy for `gpui`, `gpui_renderer_d3d11`
      and `glass-screenshot-tests`.
- [x] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [x] "Result" lists every changed line in GPUI's existing files. I expect none.

---

## Plan

### Clear one scene before it can fail

First write two Windows regression tests with distinct made-up scene names.
Seed `target/glass-screenshots` with each scene's three old PNGs and a
similarly named neighbour's file. Run `screenshot_against_oracle` with an
empty view and a deliberate `build_expected` error. For
`screenshot_after_update`, fail in `update` itself. Verify the intended error
was reached, the three old files are gone and the neighbour is untouched.
Record both failures with the old files still present. Clean up the fixtures
by their exact names.

Move `prepare_output(name)` from `check_oracle` to the first line of both
entry points, before opening the window. Pass the resulting path through to
the check. The existing loop removes only `{name}-actual.png`,
`{name}-oracle.png` and `{name}-diff.png`, tolerating missing files. Use the
scene name even when it shares a reference with another test. No directory
scan or prefix match. Rerun both tests.

### Strength, reach and scene tests

In `scene/glass_backdrop.rs` put `blur: ScaledPixels` between `copy` and
`drawing` on `Backdrop`. It holds the unrounded device-pixel standard
deviation. Add one public `blur_reach` function beside it returning
`ceil(3 × blur)` in device pixels. The existing scene re-exports make it
available to the Windows renderer in 3.2.

In `window/glass_backdrop.rs` add `Window::paint_blurred_backdrop(bounds,
reach, blur)` with logical pixels and zero offset. Pass blur through the
private `insert_backdrop`. Both existing methods pass zero and keep their
signatures and offset behaviour. Scale blur once, explicitly map NaN and
negative values to zero, then cap it at a single named limit of 64 device
pixels. Set `copy.reach` to `ceil(max(reach, 0) × scale) + blur_reach(blur)`.
Round the two distances separately. The caller still specifies the shader's
reach. Leave clipping, `read_bounds()`, `order_bounds`, replay and the copy
step alone. All existing literals for sharp panes get zero blur.

Write the scene and window tests first. Record the missing API, then run
with a minimal sharp implementation so the nonzero cases fail at assertions.
Run again with strength stored but before adding its reach to isolate trap 2.

- Check the reach helper at zero, fractional and whole radii in the scene
  tests. Paint through a real canvas at 2x. With reach 1.1 and blur 3.1,
  expect blur 6.2 and total reach `3 + 19 = 22`. Negative and NaN blur leave
  only 3. Blur 40 becomes 64 with total reach `3 + 192 = 195`. Compare every
  field of zero blur and `paint_backdrop` at the same place in separate frames.
- With the same fractional values and a pane starting at device x = 40,
  paint a quad afterwards at x = 20..22 within the pane's vertical span.
  The read area starts at 18, or 37 without blur. Require the backdrop batch
  before the quad. At equal order GPUI would draw the quad first.
- Follow the cached-child test. Notify only the parent, check it renders
  again while the child renders once, and verify blur 6.2 and reach 22 on
  both frames. Rerun all cases after the reach change.

### Independent Gaussian and hand calculation

In `oracle.rs` take an RGBA image, half-open column and row ranges and a
device-pixel standard deviation σ. Return just that rectangle, cropped
unchanged at zero. Document that the input contains only paint before this
pane. Later marks in the input could hide a drawing-order bug. Keep the
complete page without this pane for the expected pixels outside the glass.

For integer offsets through ±`ceil(5σ)`, compute `exp(-i²/(2σ²))` in `f64`
and divide by the sum over that span. Filter the requested columns across
all source rows needed by the vertical pass, then filter vertically. Clamp
reads to the full picture edges, including repeated samples beyond them.
Keep all four stored channels in `f64` between passes and round once to bytes
at the end. Use only image data and the formula. Sharing the renderer's
three-deviation reach, constants, weights or sampling code could make the
same mistake appear on both sides of the comparison.

For one centred opaque white pixel on opaque black at σ = 2, the radius is
10. By hand, `S = 1 + 2 × Σ(i=1..10) exp(-i²/8) ≈ 5.013256`. Only the white
pixel contributes to RGB, so each channel is
`round(255 × exp(-(x²+y²)/8) / S²)`. The centre is about 10.146 before
rounding. Write these literal expectations into the test.

| Offset from white | (0,0) | (1,0) | (2,0) | (3,0) | (4,0) | (5,0) | (1,1) | (2,2) |
|---|---|---|---|---|---|---|---|---|
| Each RGB channel | 10 | 9 | 6 | 3 | 1 | 0 | 8 | 4 |

Alpha stays 255. Also test a constant translucent colour, complementary
samples across a black/white step and a white first column on black. At
σ = 2 the first column gets the centre and one entire side of the kernel,
`round(255 × (S+1)/(2S)) = 153`. Temporarily increase σ by 10%, confirm
the impulse test fails (centre 8), undo the change and rerun.

### Comparison and verification

Keep the image arithmetic and tests in portable `compare.rs`. Check dimensions
and scan every pixel with `pixel_difference`, tracking separate maxima inside
and outside the rectangle. Require inside ≤ the supplied limit and outside
zero. Test a pass at the limit and separate single-pixel failures at limit + 1
inside and 1 outside, including alpha. In Windows `screenshot.rs` add a check
beside `check_oracle` that checks capture sizes, prints both maxima even on
success and saves actual, oracle and diff on failure. Mark violations using
the limit for each region. Exercise it with synthetic images. Document when
to use it for blur in the screenshot README. Keep exact checks for sharp
panes and exact properties. Leave saved references and their limits alone.

Run the focused nextest command under “Done when” and verify every existing
local comparison reports 0, 0, 0. Run the screenshot suite on local WARP
in a temporary copy as in 2.2, format check, clippy with warnings denied for
all three crates and the listed workspace run. Record failures, reruns and
measurements in Result, with GitHub WARP figures once available after the
person pushes. Check the final diff against this estimate.

### Existing files and approximate lines touched

Upstream GPUI files **0 lines**. The four existing files under `crates/`
below belong to the fork. The two renderer files change only in tests.

| File | Lines |
|---|---:|
| `crates/gpui/src/scene/glass_backdrop.rs` | 20–30 |
| `crates/gpui/src/window/glass_backdrop.rs` | 110–150 |
| `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs` | 2 |
| `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs` | 1 |
| `glass/screenshot-tests/src/oracle.rs` | 100–140 |
| `glass/screenshot-tests/src/compare.rs` | 60–85 |
| `glass/screenshot-tests/src/screenshot.rs` | 90–125 |
| `glass/screenshot-tests/README.md` | 10–15 |

## Plan review
**GO**, with the three points under "While building". They are part of the plan
now and need no new one.

I built the scene, painting and clean-up parts in a temporary copy of the
repository, and the Gaussian as a separate small program. All tests of the
three crates passed there on this PC (597 existing and 5 of mine), every
oracle and reference measured 0, 0 and 0, and the debug layer gave 0 messages.
I did not build the new comparison, and did not run WARP, clippy, the format
check or the workspace tests. Nothing in this repository changed except this
section.

### The five questions

**1. Is the Gaussian independent and exact? Yes.** It uses only the image, σ
and the formula. `oracle.rs` cannot even see GPUI on other systems, where the
crate does not depend on it. `f64`, 5 deviations, division by the sum, all four
channels as stored, repeated edge pixels and one rounding at the end are all as
the task asks. Two passes without rounding in between give the same result as
one pass in two directions. But the planned tests miss some mistakes in it: see
points 1 and 2.

**2. Do the hand-worked values come from the formula? Yes.** I calculated them
again separately: S = 5.013256.

| Offset | (0,0) | (1,0) | (2,0) | (3,0) | (4,0) | (5,0) | (1,1) | (2,2) |
|---|---|---|---|---|---|---|---|---|
| Before rounding | 10.146 | 8.954 | 6.154 | 3.294 | 1.373 | 0.446 | 7.902 | 3.733 |

The first column is 152.93, so 153. With σ 10% larger the centre is 8, and the
test fails as it should.

**3. Is the reach of the blur added, so that trap 2 is covered? Yes.** The
numbers in the plan are right: 22, 3, 3 and 195. The test fails for the right
reason when only the reach is missing:

| | Read area starts at | Batches |
|---|---|---|
| Strength stored, reach not added | 37 | `quads (1)`, `backdrops (1)` |
| Reach added | 18 | `backdrops (1)`, `quads (1)` |

`read_bounds()`, `order_bounds` and `copy_backdrop` need no change. The cached
view kept 6.2 and 22 after a replay.

**4. Do the stage 2 tests stay unchanged? Yes.** Four places write out a
`Backdrop` in tests: one in the scene, two in the renderer and one in
`safety.rs`. Each gets one line, `blur` zero. No assertion, reference or limit
changes. Add the new cached-view test beside the old one. Do not extend the old
one.

**5. Can the clean-up touch another test's files? No.** `prepare_output`
removes three exact file names. The 19 scene names in use are all different and
have no hyphen, so no two scenes can share a file. In my copy the files
`NAME_next-actual.png` and `NAME-actual-actual.png` stayed, and the scene's own
three were gone, for both functions. Before the change all five stayed.

### While building

1. **Blur a rectangle away from the white pixel.** With rectangles that cover
   the whole image, all planned tests still pass when the function ignores
   where the rectangle starts, swaps columns and rows, or repeats the edge of
   the *rectangle* instead of the picture. In task 3.2 each of these would look
   like a fault in the renderer. Use the white pixel at (12, 12) on 25 × 25,
   σ = 2, columns 13..16 and rows 14..16. By the same formula:

   | | x = 13 | x = 14 | x = 15 |
   |---|---|---|---|
   | y = 14 | 5 (5.431) | 4 (3.733) | 2 (1.998) |
   | y = 15 | 3 (2.907) | 2 (1.998) | 1 (1.069) |

   This test failed for all three mistakes.
2. **Test the white first column at σ = 3 too.** The planned tests also pass
   when the Gaussian stops at 3 or 2.5 deviations, as at σ = 2 every tested
   value rounds the same. The renderer stops at 3, so that is the mistake to
   notice. At σ = 3, S = 7.519885. The value at column x is
   255 × (the sum of exp(-i²/18) for i from x to 15) / S:

   | Column | Right | Stops at 3 deviations |
   |---|---|---|
   | 8 | 2 (1.532) | 1 (1.347) |
   | 9 | 1 (0.564) | 0 (0.377) |

3. **Leave no made-up images behind.** The clean-up tests and the synthetic
   failures of the new check write into `target/glass-screenshots`, which
   GitHub uploads when a screenshot test fails. Give every such file a made-up
   name, the neighbour's too, never one of a real scene. Remove the files
   before the assertions, so that a failing test leaves none either.

### For task 3.2

The Gaussian is slow in a debug build. For 1120 × 576 pixels my simple version
took 7 s at σ = 20.5 and 13 s at σ = 40. Blur only the glass rectangle in the
tests, not the whole page.

## Result
### What changed

`Window::paint_blurred_backdrop` stores the unrounded standard deviation in
device pixels. The copy gets the caller's rounded-up reach plus
`blur_reach(blur)`. At 2x, reach 1.1 and strength 3.1 give 3 + 19 = 22.
Negative and NaN strengths give 3, and strength 40 caps at 64 and gives 195.
The existing ordering, replay and copy paths use this without changes.
Rendering stays sharp in this task.

The screenshot tools now clear a scene's three exact output paths before
opening the window. The independent CPU Gaussian uses five deviations and
keeps all four channels in `f64` until the last rounding. The blur check
reports both maxima, allows no outliers and marks only violations in the diff.
The exact oracle, saved images and reference limits are unchanged.

### Tests first

I ran these from the root on Windows. The first cleanup run stopped on the
first failure. I added `--no-fail-fast` to see both.

```powershell
cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast cleanup_before
cargo nextest run --locked -p gpui --no-fail-fast --no-capture glass_backdrop
cargo nextest run --locked -p glass-screenshot-tests --no-fail-fast --no-capture -E "test(gaussian) | test(blur_)"
```

| Run | Observed result |
|---|---|
| Cleanup before the fix | Both failed. The deliberate errors in `build_expected` and `update` left all three files present in each case. |
| Cleanup after the fix | 2 passed. Each scene lost only its own files. Both similarly named neighbours kept their contents. |
| Scene tests before the API | Compilation failed with eight errors for missing `blur`, `blur_reach` and `paint_blurred_backdrop`. |
| Sharp implementation with a zero reach helper | 18 passed, 4 failed. The helper, scaling, cached replay and quad ordering failed. Zero already matched sharp. |
| Strength stored, blur reach omitted | 19 passed, 3 failed. Scaling and replay got 3 instead of 22. The later quad batched before the backdrop. |
| Reach included | 22 passed. The backdrop batched first, and both frames kept 6.2 and 22 with one child render. |
| Image tests before the tools | Missing functions prevented compilation. With an unfiltered crop, zero maxima and the exact check, 3 passed and 7 failed. |
| Image tests with the tools | 10 passed. The synthetic check accepted maxima 2 inside and 0 outside. At 3 and 1 it failed and saved the expected actual, oracle and diff images. |

The Gaussian tests include the six values `5, 4, 2 / 3, 2, 1` for the
off-centre crop and values 2 and 1 at columns 8 and 9 for σ = 3. The cleanup
and synthetic failure tests remove their fixtures before assertions.
I checked `target/glass-screenshots` after the runs. It contained only the
two pre-existing reference directories.

### Deliberate mistakes

- `cargo nextest run --locked -p glass-screenshot-tests --no-fail-fast --no-capture gaussian`
  with σ multiplied by 1.1 gave 4 passes and 2 failures. The white pixel's
  centre was 8 instead of 10, and the edge was 151 instead of 153. I restored
  σ, then shortened the radius to three deviations. The edge test alone
  failed at σ = 3, column 8, with 1 instead of 2. I restored five deviations.
  All six Gaussian tests passed in the full runs.
- As a separate check of the zero case, I temporarily forced a minimum
  strength of 0.5 logical pixels in the new method.
  `cargo nextest run --locked -p gpui --no-capture zero_blur_matches_sharp_backdrop`
  failed with reach 6 instead of 3. I removed the minimum and reran the
  `glass_backdrop` command above. All 22 passed again.

### Local checks

| Command | Result |
|---|---|
| `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 614 passed, 2 skipped. The D3D11 debug layer was active with 0 messages in each of two frames. |
| `cargo fmt --all --check` | Passed, including a final check after restoring the zero case. |
| `cargo clippy --locked -p gpui --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 853 passed, 3 skipped across 22 binaries. |
| `git diff --check` | Passed |

Cargo still warns about the unused `workspace.package.publish` manifest field.
PowerShell blocked the Visual Studio startup script, so I loaded the
Visual Studio DevShell module directly. I tested on Windows only.
The GitHub run is pending as requested.

### Screenshots on this PC

For local WARP I used the path override from task 2.2 with a fresh renderer
copy in `target/glass-warp-31`. The only difference was one line selecting
Microsoft Basic Render Driver. The log confirmed that driver and D3D 11.1.
All 39 screenshot crate tests passed.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo test --locked --offline --config target/glass-warp-31/warp.toml -p glass-screenshot-tests -- --nocapture --test-threads=1
```

Triples give the maximum channel difference, changed pixels and pixels over
2 levels, per comparison. All 25 existing comparisons were exact on the
default device.

| Comparison | Default device | Local WARP |
|---|---|---|
| All 16 exact oracles | 0, 0, 0 | 0, 0, 0 |
| References for `backdrop_at_window_edge`, `backdrop_in_layer`, `backdrop_reach_before`, `backdrop_reach_after` | 0, 0, 0 | 0, 0, 0 |
| Reference for `backdrop_shifted` | 0, 0, 0 | 1, 306, 0 |
| Reference for `paragraph` and `paragraph_with_backdrop` | 0, 0, 0 | 1, 6318, 0 |
| Reference for `rectangles` and `rectangles_with_backdrop` | 0, 0, 0 | 1, 100, 0 |

### Every changed line under `crates/`

No upstream GPUI file changed. The four existing fork files have 191
additions and 6 deletions in total. The only renderer edits are the three
zero-strength test fields.

<details>
<summary>Complete output of <code>git diff --unified=0 -- crates</code></summary>

```diff
diff --git a/crates/gpui/src/scene/glass_backdrop.rs b/crates/gpui/src/scene/glass_backdrop.rs
index 54cc4a7b..35b79d3c 100644
--- a/crates/gpui/src/scene/glass_backdrop.rs
+++ b/crates/gpui/src/scene/glass_backdrop.rs
@@ -10,0 +11,2 @@ pub struct Backdrop {
+    /// Gaussian standard deviation in device pixels. Zero leaves the copy sharp.
+    pub blur: ScaledPixels,
@@ -14,0 +17,5 @@ pub struct Backdrop {
+/// How far the Gaussian reads on either side of a pixel.
+pub fn blur_reach(blur: ScaledPixels) -> ScaledPixels {
+    (blur * 3.).ceil()
+}
+
@@ -22 +29 @@ pub struct BackdropCopy {
-    /// How far to read beyond each edge of the visible backdrop.
+    /// Total reach beyond each visible edge, including the shader and blur.
@@ -71,0 +79,7 @@ mod tests {
+    #[test]
+    fn blur_reach_rounds_up_after_multiplication() {
+        assert_eq!(blur_reach(ScaledPixels(0.)), ScaledPixels(0.));
+        assert_eq!(blur_reach(ScaledPixels(6.2)), ScaledPixels(19.));
+        assert_eq!(blur_reach(ScaledPixels(64.)), ScaledPixels(192.));
+    }
+
@@ -87,0 +102 @@ mod tests {
+            blur: ScaledPixels(0.),
diff --git a/crates/gpui/src/window/glass_backdrop.rs b/crates/gpui/src/window/glass_backdrop.rs
index 545cf81a..e7627358 100644
--- a/crates/gpui/src/window/glass_backdrop.rs
+++ b/crates/gpui/src/window/glass_backdrop.rs
@@ -2 +2,5 @@ use super::Window;
-use crate::{Backdrop, BackdropCopy, BackdropDrawing, Bounds, Pixels, Point};
+use crate::{
+    Backdrop, BackdropCopy, BackdropDrawing, Bounds, Pixels, Point, ScaledPixels, blur_reach,
+};
+
+const MAX_BLUR: ScaledPixels = ScaledPixels(64.);
@@ -4,0 +9,7 @@ impl Window {
+    /// Requests a Gaussian blur with standard deviation `blur` in logical pixels.
+    /// Negative and NaN strengths count as zero. The strength is capped at
+    /// 64 device pixels. The shader's `reach` is additional to the blur.
+    pub fn paint_blurred_backdrop(&mut self, bounds: Bounds<Pixels>, reach: Pixels, blur: Pixels) {
+        self.insert_backdrop(bounds, reach, blur, Point::default());
+    }
+
@@ -9 +20 @@ impl Window {
-        self.insert_backdrop(bounds, reach, Point::default());
+        self.insert_backdrop(bounds, reach, Pixels::default(), Point::default());
@@ -20 +31 @@ impl Window {
-        self.insert_backdrop(bounds, reach, offset);
+        self.insert_backdrop(bounds, reach, Pixels::default(), offset);
@@ -23 +34,7 @@ impl Window {
-    fn insert_backdrop(&mut self, bounds: Bounds<Pixels>, reach: Pixels, offset: Point<Pixels>) {
+    fn insert_backdrop(
+        &mut self,
+        bounds: Bounds<Pixels>,
+        reach: Pixels,
+        blur: Pixels,
+        offset: Point<Pixels>,
+    ) {
@@ -25,0 +43,5 @@ impl Window {
+        let blur = if blur.0 > 0. {
+            blur.scale(scale).min(MAX_BLUR)
+        } else {
+            ScaledPixels::default()
+        };
@@ -31 +53 @@ impl Window {
-                reach: reach.max(Pixels::default()).scale(scale).ceil(),
+                reach: reach.max(Pixels::default()).scale(scale).ceil() + blur_reach(blur),
@@ -32,0 +55 @@ impl Window {
+            blur,
@@ -46,0 +70,144 @@ mod tests {
+    struct Pane {
+        blur: Option<f32>,
+        later_quad: bool,
+        renders: usize,
+    }
+
+    impl Pane {
+        fn new(blur: f32) -> Self {
+            Self {
+                blur: Some(blur),
+                later_quad: false,
+                renders: 0,
+            }
+        }
+    }
+
+    impl Render for Pane {
+        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
+            self.renders += 1;
+            let blur = self.blur;
+            let later_quad = self.later_quad;
+            canvas(
+                |_, _, _| (),
+                move |_, (), window, _| {
+                    let bounds = Bounds::new(point(px(20.), px(8.)), size(px(12.), px(16.)));
+                    if let Some(blur) = blur {
+                        window.paint_blurred_backdrop(bounds, px(1.1), px(blur));
+                    } else {
+                        window.paint_backdrop(bounds, px(1.1));
+                    }
+                    if later_quad {
+                        // At 2x, x = 20..22 lies inside the blur (starts at 18)
+                        // but outside the caller's reach (starts at 37).
+                        let mark = Bounds::new(point(px(10.), px(12.)), size(px(1.), px(2.)));
+                        window.paint_quad(crate::fill(mark, crate::red()));
+                    }
+                },
+            )
+            .size_full()
+        }
+    }
+
+    #[gpui::test]
+    fn blur_scales_and_clamps_before_adding_reach(cx: &mut TestAppContext) {
+        for (logical, device, reach) in [
+            (3.1, 6.2, 22.),
+            (-2., 0., 3.),
+            (f32::NAN, 0., 3.),
+            (40., 64., 195.),
+        ] {
+            let window = cx.add_window(|_, _| Pane::new(logical));
+            cx.run_until_parked();
+            window
+                .update(cx, |_, window, _| {
+                    let pane = &window.rendered_frame.scene.backdrops[0];
+                    assert_eq!(pane.blur, ScaledPixels(device));
+                    assert_eq!(pane.copy.reach, ScaledPixels(reach));
+                })
+                .unwrap();
+        }
+    }
+
+    #[gpui::test]
+    fn zero_blur_matches_sharp_backdrop(cx: &mut TestAppContext) {
+        let window = cx.add_window(|_, _| Pane::new(0.));
+        cx.run_until_parked();
+        let read = |_: &mut Pane, window: &mut Window, _: &mut Context<Pane>| {
+            window.rendered_frame.scene.backdrops[0]
+        };
+        let zero = window.update(cx, read).unwrap();
+        window
+            .update(cx, |pane, _, cx| {
+                pane.blur = None;
+                cx.notify();
+            })
+            .unwrap();
+        cx.run_until_parked();
+        let sharp = window.update(cx, read).unwrap();
+        assert_eq!(zero.order, sharp.order);
+        assert_eq!(zero.copy.bounds, sharp.copy.bounds);
+        assert_eq!(
+            zero.copy.content_mask.bounds,
+            sharp.copy.content_mask.bounds
+        );
+        assert_eq!(zero.copy.reach, sharp.copy.reach);
+        assert_eq!(zero.blur, sharp.blur);
+        assert_eq!(zero.drawing.offset, sharp.drawing.offset);
+    }
+
+    #[gpui::test]
+    fn quad_only_in_blur_reach_draws_after_backdrop(cx: &mut TestAppContext) {
+        let window = cx.add_window(|_, _| Pane {
+            later_quad: true,
+            ..Pane::new(3.1)
+        });
+        cx.run_until_parked();
+        window
+            .update(cx, |_, window, _| {
+                let batches = window
+                    .rendered_frame
+                    .scene
+                    .batches()
+                    .map(|batch| batch.label())
+                    .collect::<Vec<_>>();
+                assert_eq!(batches, ["backdrops (1)", "quads (1)"]);
+            })
+            .unwrap();
+    }
+
+    #[gpui::test]
+    fn cached_child_replays_blur_and_reach(cx: &mut TestAppContext) {
+        struct Parent {
+            child: Entity<Pane>,
+            renders: usize,
+        }
+
+        impl Render for Parent {
+            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
+                self.renders += 1;
+                self.child
+                    .clone()
+                    .cached(StyleRefinement::default().size(px(32.)))
+            }
+        }
+
+        let window = cx.add_window(|_, cx| Parent {
+            child: cx.new(|_| Pane::new(3.1)),
+            renders: 0,
+        });
+        cx.run_until_parked();
+        let check = |parent: &mut Parent, window: &mut Window, cx: &mut Context<Parent>| {
+            assert_eq!(parent.child.read(cx).renders, 1);
+            let backdrops = &window.rendered_frame.scene.backdrops;
+            assert_eq!(backdrops.len(), 1);
+            assert_eq!(backdrops[0].blur, ScaledPixels(6.2));
+            assert_eq!(backdrops[0].copy.reach, ScaledPixels(22.));
+            parent.renders
+        };
+        let renders = window.update(cx, check).unwrap();
+        window.update(cx, |_, _, cx| cx.notify()).unwrap();
+        cx.run_until_parked();
+        assert!(window.update(cx, check).unwrap() > renders);
+    }
+
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
index 10dbd755..5bfac7e6 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
@@ -283,0 +284 @@ mod tests {
+                blur: ScaledPixels(0.),
@@ -334,0 +336 @@ mod tests {
+            blur: ScaledPixels(0.),
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
index e93b6dfa..e54afd6a 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
@@ -61,0 +62 @@ fn setup() -> Result<(DirectXDevices, D3D11Renderer, Scene)> {
+            blur: ScaledPixels(0.),
```

</details>

## Review
**GO.** One box stays open: the GitHub run, with its WARP numbers in "Result".

I read the whole diff and ran every check myself on this PC. I made the
deliberate mistakes in a temporary copy of the repository, now deleted. I
changed nothing but this section.

### The four questions

**1. Does the trap 2 test really fail without the blur's reach? Yes.** With the
strength still stored but its reach left out, three tests failed and the other
19 `glass_backdrop` tests in `gpui` passed. The trap 2 test failed on the order
itself: `quads (1)`, `backdrops (1)`, so the later rectangle was drawn first.
The scaling and cached-view tests failed too.

**2. Do the Gaussian tests use values worked out by hand? Yes.** The tests hold
written numbers with their formula beside them. They are the values I
calculated separately in the plan review: eight for the white pixel, six for
the rectangle beside it, 153 at σ = 2, and 2 and 1 at σ = 3.

**3. Does "Result" list every changed line in GPUI's existing files? Yes.** The
diff in "Result" is identical to `git diff --unified=0 -- crates`: 191 lines
added, 6 removed. All four files belong to this fork. No upstream file changed.

**4. Did anything change that the task did not ask for? No.** References,
limits, `Cargo.lock`, the example and the assertions of stage 2 are as they
were. The renderer changed only in its tests, by three lines `blur` zero. Two
small edits follow from the task: the doc comment of `BackdropCopy::reach`,
whose meaning changed, and `diff_image_with_limit`, which now takes a limit per
pixel. The task and the plan were not edited, apart from ticked boxes.

### Checks

| Check | Result |
|---|---|
| The three crates, `--no-capture` | 614 passed, 2 skipped. All 25 existing comparisons 0, 0, 0. Debug layer active, 0 messages |
| Workspace, without `test_keyboard_mapper` | 853 passed, 3 skipped |
| `cargo fmt --all --check` | Passed |
| Clippy for the three crates | Passed |
| Screenshot crate on WARP on this PC | 39 passed. The same numbers as in "Result" |
| `target/glass-screenshots` afterwards | No made-up images left |

### Deliberate mistakes

Each one makes at least one test fail:

| Mistake | Failing tests |
|---|---|
| Blur's reach left out | Trap 2, scaling, cached view |
| No limit of 64 | Scaling |
| Old images not deleted first | Both clean-up tests |
| σ 10% too large | White pixel, picture edge |
| Gaussian stops at 3 deviations | Picture edge |
| Weights not divided by their sum | Five of the six Gaussian tests |
| Start of the rectangle ignored | Rectangle beside the pixel, zero |
| Columns and rows swapped | Five of the six Gaussian tests |
| Edge of the rectangle repeated instead of the picture's | Rectangle beside the pixel |
| One level too many allowed inside | Inside limit, saved images |
| Exactly the limit refused | Inside limit, saved images |
| Change outside the glass ignored | Outside limit |

### Not checked

GitHub, and systems other than Windows.

### For task 3.2

`check_blur` is private and only its own test calls it. Task 3.2 needs an entry
point for scenes that clears the old images first, as
`screenshot_against_oracle` does.
