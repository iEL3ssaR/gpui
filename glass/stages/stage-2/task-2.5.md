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
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
