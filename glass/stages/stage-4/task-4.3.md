# Task 4.3: Values per element, both copies, and the reach

**Plan review needed:** yes

## Goal
Every element passes its own list of numbers to its shader. The shader can read the
sharp and the blurred copy together. Tests prove that a shader may shift pixels from
outside the glass, and that a changed value costs no extra copy or blur.

## Context
Read the stage `README.md`, "The reach", and in `glass/docs/architecture.md` the
section "Values per element" and traps 2 and 5.

- `blur_backdrop` takes the sharp `Captured` and returns a blurred one with the same
  origin and size. The sharp texture keeps its content, but its view is dropped.
- `reach` already sets the drawing order through `read_bounds()`. A caller's reach
  plus `blur_reach` is in `BackdropCopy::reach`.
- `D3D11HeadlessRenderer::backdrop_counts()` counts copies, copied pixels, steps,
  blurred pixels and reads.

## Instructions
1. **Values:** up to 64 `f32` in the struct of task 4.2.
   - Keep them behind a pointer, together with the shader or next to it. The test on
     the size of `Primitive` must still pass.
   - `value(i)` of a number that was not passed is 0.
   - More than 64 is a mistake of the programmer: panic in debug builds. In release
     builds, log once and use the first 64.

2. **Keep the values apart from the copy and the blur** in the scene item. Stage 5
   decides from the copy and the blur alone whether it can reuse a picture. Say in
   the documentation of the fields that a value must never end up in them.

3. **Both copies.** `sharp` and `blurred` can be used in one shader. With strength 0
   `blurred` reads the sharp copy, and nothing is blurred.

4. **Prove the reach (trap 2)** with a small test shader that shifts what it reads by
   an amount in its values, in any direction. Test it with the sharp and with the
   blurred copy:
   - something painted **before** the glass that lies only in the reach shows up in
     the shifted picture, in the right place;
   - something painted **after** the glass that lies only in the reach does not;
   - with a shift exactly as large as the reach, the picture matches the CPU for
     every pixel. For a whole number of device pixels the sharp copy must match
     exactly (`shift_pixels` in `oracle.rs`);
   - with a reach that is **too small**, the edge of the copy is repeated and nothing
     else appears. Fill the scratch texture with a strong colour in an earlier,
     larger pane, so that old pixels would show.

5. **Prove that values are free.** Draw two frames that differ only in values. The
   copies, copied pixels, blur steps, reads and the drawing order are the same, and
   the pictures differ.

## Out of scope
Reusing a copy between frames (stage 5). The card. Working out the reach for an app:
the caller gives it.

## Done when
- [ ] A shader that returns `blurred(position)` equals `paint_blurred_backdrop`
      exactly, at strengths 0, 3, 10 and 20 and at 1x, 1.5x and 2x.
- [ ] A shader that shows `sharp` on its left half and `blurred` on its right half
      equals the two existing functions, exactly.
- [ ] Two panes in one batch with one shader and different values each look the same
      as they do alone. The same holds for glass on glass.
- [ ] All tests of points 4 and 5 pass.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - the reach is left out of `read_bounds()`;
  - the clamp to the copy is left out;
  - `sharp` reads the blurred copy;
  - the second pane gets the values of the first;
  - one of the two copies stays bound after drawing.
- [ ] The debug layer gives 0 messages on this PC, with both copies bound.
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [ ] `cargo fmt --all --check`, and Clippy for every changed crate, pass.
- [ ] "Result" lists every line changed in GPUI's existing files.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
