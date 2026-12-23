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
`Backdrop`. The example window (task 3.3). Pictures of names that no longer
exist in `target/glass-screenshots`.

## Done when
- [ ] The tests in steps 1 and 8 fail before their change and pass after.
      "Result" shows both.
- [ ] The Gaussian with a strength that is 10% too large fails its tests. Undo
      that change.
- [ ] `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes. Every existing oracle and reference still measures 0, 0 and 0 on
      this PC.
- [ ] The screenshot tests pass on GitHub. "Result" gives the WARP numbers.
- [ ] `cargo fmt --all --check`, and clippy for `gpui`, `gpui_renderer_d3d11`
      and `glass-screenshot-tests`.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [ ] "Result" lists every changed line in GPUI's existing files. I expect none.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
