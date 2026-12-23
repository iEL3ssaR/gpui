# Task 3.2: A correct blur at full size on Windows

**Plan review needed:** yes

## Goal
On Windows, one backdrop with a strength shows a correct Gaussian blur of what
is behind it. It may still be slow for strong blurs.

## Context
Read the stage `README.md` and trap 5 in `glass/docs/architecture.md`.

**Where the blur goes.** `D3D11Renderer::draw_backdrops` in
`crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs` handles one
backdrop at a time: `copy_backdrop` returns a `Captured` (texture view, `origin`,
`size`), and `draw_backdrop` draws it. The blur goes between those two calls.

**What the draw step expects.** `glass_backdrop_fragment` reads whole pixels with
`Load`, from `(0, 0)` up to `copy_size`. So the blur must return a full-size
picture whose valid part starts at `(0, 0)`.

**Textures.** `Scratch` holds the copy. It grows but never shrinks, so it is
often larger than the part that is valid. Everything outside `Captured::size` is
**old pixels** from another pane or frame. It is created without
`D3D11_BIND_RENDER_TARGET`, so it can never be drawn into. Keep it that way.
`Scratch` is dropped on a frame without backdrops, on a resize and with a lost
device. Textures that live inside it are dropped with it, without a new line in
GPUI's files.

**What the blur disturbs.** `pre_draw` binds the render target and the depth
buffer once per frame. The render loop sets a viewport with one fixed depth
before each batch that is not quads (`set_viewport_depth_range`,
`quad_depth(quad_cursor, ...)`). The blur needs another target, no depth buffer
and another viewport. The draw step and every later batch need the old ones
back, **also between two panes of one batch**.

**Shaders and pipelines.**
- `PipelineState` with `create_opaque_blend_state` fits: it draws four corners,
  and `draw_range_with_texture` binds one texture and unbinds it afterwards.
- `global_viewport_size` in the constant buffer is the **window's** size. A blur
  step must not use it: cover the whole viewport from `SV_VertexID`.
- `build.rs` compiles every name in `SHADER_MODULES` as `NAME_vertex` and
  `NAME_fragment`, for shader model 4.1. It picks the file in one `match`, and
  needs a `rerun-if-changed` line for a new file. `ShaderModule` and
  `shader_bytes` in `directx_renderer.rs` list them once more.

## Instructions
1. **Tests first**, in the new `glass/screenshot-tests/src/scenes/blur.rs`. See
   them fail. Use the check and the limits from the stage `README.md`: 0
   outside the glass, 2 levels inside.
   - `blur_paragraph`, 2x, strength 10.25, with glass over part of the text.
   - `blur_rectangles`, 1x, strength 3, with glass over the rounded corners.
   - `blur_at_window_edge`, 1x, strength 6, with glass in a corner of the
     window and contrasting stripes across its edge. The reach goes past the
     window.
   - `blur_strongest`, 1x, strength 40, with strong shapes.
   - `blur_flat`: a flat background, strengths 3 and 20. Exactly the page, 0
     levels.
   - `blur_zero`: strength 0 gives exactly the picture of `paint_backdrop`.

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

3. **Blur in two steps**, in the new `glass_backdrop/blur.rs` and
   `src/glass_blur.hlsl`: sideways into one texture, then up and down into
   another. Read as far as the function from task 3.1 says.
   - Read with `Load`, no sampler: every graphics card then reads the same
     pixels (trap 6). Clamp every read to the valid part, never to the texture.
   - Between the steps, keep more than 8 bits per channel
     (`DXGI_FORMAT_R16G16B16A16_FLOAT`). The final picture has
     `RENDER_TARGET_FORMAT`.
   - Return a `Captured` with the same `origin` and `size`. Do not change
     `copy_backdrop`, `draw_backdrop` or `glass_backdrop.hlsl`.
   - At strength 0, return the copy itself and allocate nothing.

4. **Trap 5.** Unbind a texture as input before drawing into it, and as output
   before reading it. After the last step, restore the render target, the depth
   buffer and the viewport with its depth range. The plan lists, for each step,
   what is bound where.

5. **Prove trap 5 is handled**, in `glass_backdrop/safety.rs`:
   - Give some of the panes in `setup` a strength, next to sharp ones. The
     debug-layer test must stay at 0 messages.
   - Extend `backdrop_shader_inputs` to the blur's textures: after a frame none
     of them is bound as input or as output, and the window's render target and
     depth buffer are bound.
   - Extend `backdrop_texture_lifetime` in `glass_backdrop.rs`: the blur's
     textures are kept between frames, and dropped in every case where the copy
     is.
   - A new test for **translucent** pictures: clear to transparent, paint one
     translucent colour, blur it, and read the target back. It must not change,
     alpha included. The screenshot tests cannot do this, because
     `D3D11HeadlessRenderer` always starts from opaque black.

6. **One saved reference:** `blur_paragraph`, with the limit for blurred
   references. The person looks at it.

7. Name the shader inputs that Rust and HLSL share as in `Instance`, with the
   same compile-time checks on size and offsets.

## Out of scope
Speed: a strong blur at full size is slow, and task 3.5 fixes that. Several
strengths and glass on glass (task 3.3). The example window (task 3.3). Sharing
or keeping blurs (stage 5).

## For the person
Look at the new reference `blur_paragraph.png` before you commit. The text
behind the glass is soft and even, with no lines, blocks or dark rim. The text
beside the glass is as sharp as before.

## Done when
- [ ] The tests in steps 1 and 2 fail before step 3 and pass after, except the
      ones that hold without a blur. "Result" lists both runs.
- [ ] Each of these mistakes makes at least one test fail. "Result" names it.
      Undo each one.
  - the weights are not divided by their sum;
  - the strength is 10% too large;
  - the second step is left out;
  - reads are clamped to the texture and not to the valid part;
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
- [ ] "Result" lists every changed line in GPUI's existing files. Expect a few
      in `build.rs` and in the pipeline and shader lists of
      `directx_renderer.rs`, and none in `render`.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
