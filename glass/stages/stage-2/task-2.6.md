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
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
