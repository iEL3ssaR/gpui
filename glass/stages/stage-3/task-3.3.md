# Task 3.3: Nothing later shows up, and trap 5

**Plan review needed:** yes

## Goal
Tests prove that nothing painted after the glass shows up in its blur, and that
the blur leaves Direct3D as it found it. Translucent pictures blur correctly too.

## Context
Read the stage `README.md`, trap 5 in `glass/docs/architecture.md`, and task 3.2:
"What the blur disturbs" and its "Result".

Task 3.2 built the blur, with the unbinding and restoring it needs. This task
proves that part. I expect no change to the renderer. If a test finds a fault
there, fix it and say so in "Result".

## Instructions
1. **List what is bound where**, in the plan. For each step of the blur, from the
   copy to the draw step and the batch after it: which textures are bound as
   input and as output, and which render target, depth buffer and viewport with
   its depth range. Take it from the code of task 3.2.

2. **Nothing painted later shows up.** For each case, capture the glass with and
   without the later item. Inside the glass, outside the item, the two must be
   equal: 0 levels. Also show that the test can fail (stage `README.md`, "The
   test must be able to fail").
   Where an opaque rectangle lies on the glass, the picture must be exactly the
   page without glass: that proves that the depth buffer is back.
   - a solid rectangle on the glass (trap 1);
   - text on the glass;
   - a rectangle next to the glass, only in the reach of the blur (trap 2);
   - glass and a later rectangle inside one `Window::paint_layer` (trap 8).

   And the other way round: a rectangle painted **before** the glass that lies
   only in the reach of the blur must be in it. The Gaussian check covers that.

3. **Prove trap 5 is handled**, in `glass_backdrop/safety.rs`:
   - Give some of the panes in `setup` a strength, next to sharp ones. The
     debug-layer test must stay at 0 messages.
   - Extend `backdrop_shader_inputs` to the blur's textures: after a frame none
     of them is bound as input or as output, and the window's render target and
     depth buffer are bound.
   - Extend `backdrop_texture_lifetime` in `glass_backdrop.rs`: the blur's
     textures are kept between frames, and dropped in every case where the copy
     is.
   - A new test for **translucent** pictures: clear to transparent, paint, blur,
     and read the target back. The screenshot tests cannot do this, because
     `D3D11HeadlessRenderer` always starts from opaque black. Two cases:
     - One flat translucent colour. It must not change, alpha included.
     - **A translucent edge next to transparency**, under the glass. Alpha falls
       evenly to 0, and the colour does not turn darker along the way. Use a
       colour with one full channel, such as red: if the target is premultiplied
       (task 3.2), red equals alpha in every pixel. Assert that some pixels lie
       between the two sides, so that the test proves there was a blur.

## Out of scope
Speed (task 3.6). Several strengths and glass on glass (task 3.4). The example
window (task 3.4). Sharing or keeping blurs (stage 5).

## Done when
- [ ] Every new test shows that it can fail, as the stage `README.md` asks.
- [ ] Each of these mistakes makes at least one test fail. "Result" names it.
      Undo each one.
  - the target, the depth buffer or the depth range is not restored;
  - a texture stays bound as input while it is drawn into.
- [ ] The debug-layer test ran with the debug layer on this PC, with 0 messages.
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes. The tests of stage 2 still measure 0, 0 and 0.
- [ ] The largest difference in each blur test is in "Result", for this PC, for
      WARP on this PC and for GitHub.
- [ ] `cargo fmt --all --check`, and clippy for `gpui_renderer_d3d11` and
      `glass-screenshot-tests`.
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
