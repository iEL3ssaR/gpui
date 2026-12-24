# Task 3.4: Several strengths, glass on glass, and the example window

**Plan review needed:** yes

## Goal
Backdrops with different strengths can share a screen and lie on each other. The
person can switch the blur on and off, change its strength, and judge it while
things move.

## Context
Read the stage `README.md`, and the "Result" of tasks 3.2 and 3.3 and of
[task 2.6](../stage-2/task-2.6.md).

- **One set of textures serves every pane.** `draw_backdrops` copies, blurs and
  draws one pane before it starts on the next. A small pane after a large one
  finds the large one's pixels in the rest of the texture. That is the main risk
  here.
- **Order.** Panes in one `PrimitiveBatch::Backdrops` never overlap each other's
  area read (task 2.6). A stronger blur reads further, so panes that shared a
  batch before may now be in separate ones. Both must work.
- **Test scenes:** `glass/screenshot-tests/src/scenes/glass_stack.rs` has the
  paragraph with a bar, a label and a bubble. `solid_rectangles.rs` has the
  cached view (`screenshot_after_update`).
- **The example:** `glass/screenshot-tests/examples/backdrop.rs`. A click
  switches the offset, and the bubble follows the mouse.

I expect this task to need no change to the renderer. If a test finds a fault
there, fix it and say so in "Result".

## Instructions
1. **Different strengths on one screen**, at 1x and at 2x:
   - Panes with strengths 0, 3, 3.5, 10, 11.8 and 20 px, of different sizes.
     Paint a large strong one before a small weak one. Check each pane with the
     Gaussian: 2 levels inside, 0 outside all panes.
   - Place them once so that all share a batch, and once so close that they do
     not. Prove which case it is with a test in `scene/glass_backdrop.rs` that
     uses the same rectangles: the screenshot tests cannot see the batches.
   - **Alone or together:** for each pane, capture the page with only that pane.
     Inside it, the picture must equal the one with all panes: 0 levels.
     In this test no pane may lie in another's area read.

2. **The place of the glass does not matter.** Capture the same page with two
   panes, one at a time, with the same strength. They overlap, and differ in
   size and by an odd number of pixels in position. Where both cover the window,
   the pictures must be equal: 0 levels. Task 3.6 can break this easily.

3. **The page moves.** Move solid shapes behind a still pane by 1 device pixel.
   The blur must move with them by exactly 1 pixel, away from the pane's border.
   Use solid shapes, not text: WARP can draw moved letters a little differently
   (task 2.2). Write the limit as a named constant, 0 for now. Task 3.6 may set
   it to 3.

4. **Glass on glass**, `blur_on_blur`, with the bar, its label and the bubble,
   each pane with its own strength:
   1. Capture the page with the bar and the label, but **without** the bubble.
      Check the bar against the Gaussian of the paragraph alone.
   2. The bubble must be the Gaussian of the capture from step 1. It holds only
      what is painted before the bubble. Outside the bubble the final picture
      must equal that capture: 0 levels.
   3. Assert that the bubble differs clearly from the Gaussian of the page
      **without** the bar's blur. Otherwise the test does not prove that it saw
      the bar.
      Put strong shapes under the bar if the text gives too little contrast.

   Also a stack of three. Save one reference, of `blur_on_blur`.

5. **A cached view** (trap 3): glass with a strength inside a cached view, on
   the second frame, after the view was reused. Assert that it did not render
   again. Check it with the Gaussian.

6. **The example window.** Keep the click for the offset, and the bubble that
   follows the mouse. Add:

   | Input | Does |
   |---|---|
   | Space | Blur on or off |
   | Mouse wheel, and the up and down keys | Strength from 0 to 20 px, in steps of 0.5 |
   | M | The page behind the glass slides slowly, 1 device pixel per frame, and stops again |

   - The bar uses the strength that was set, the bubble half of it. So there
     are always two strengths, and glass on glass.
   - The title shows whether the blur is on, both strengths and the offset.
   - With the blur off, the window works exactly as it does now. With it on, the
     offset does nothing.
   - Start with the blur on, at 10 px.
   - The moving page matters: smaller copies (task 3.6) can flicker when the
     page moves, not when the glass moves.

7. Update `glass/screenshot-tests/README.md` with the new keys.

## Out of scope
Speed. Sharing one copy or one blur between panes (task 5.5). A strength that
differs inside one pane, such as a stronger rim (stage 4).

## For the person
Run `cargo run -p glass-screenshot-tests --example backdrop`.

1. Switch the blur on and off, and go from 0 to 20 px. It must grow evenly,
   without a jump.
2. Move the bubble over the text, the bar's edge and the label. No ghosts, no
   flicker, no dark or bright rim.
3. Press M. The colours behind the glass must glide, not tremble.
4. Compare strengths 3 and 10 with the demo's cards at the same scale.

Write down what you see. Task 3.6 has to look the same.

## Done when
- [ ] All tests of steps 1 to 5 pass on this PC, on WARP on this PC and on
      GitHub. "Result" gives the largest difference of each.
- [ ] Each of these mistakes makes a test fail. "Result" names it. Undo each.
  - every pane uses the strength of the first one;
  - a pane's reads may go past its own part of the texture;
  - the bubble is copied before the bar is drawn.
- [ ] Every new test shows that it can fail, as the stage `README.md` asks.
- [ ] The person has done the four steps above.
- [ ] `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes.
- [ ] `cargo fmt --all --check`, and clippy for the crates that changed.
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
