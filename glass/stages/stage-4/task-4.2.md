# Task 4.2: Draw glass with that shader

**Plan review needed:** yes

## Goal
An element can draw a backdrop with its own shader. The shader reads the sharp
copy. A shader that returns the copy unchanged gives exactly the page.

## Context
Read the stage `README.md`, traps 3, 4 and 5 in `glass/docs/architecture.md`, and
task 4.1.

- `Backdrop` in `crates/gpui/src/scene/glass_backdrop.rs` holds the copy, the blur
  and the drawing. The shader belongs to the drawing.
- `Scene` clones every primitive into `paint_operations`. A large item would make
  every page slower, also pages without glass.
- `draw_backdrops` in `directx_renderer/glass_backdrop.rs` copies, blurs and draws.
  Its pipeline replaces the pixels below (`create_opaque_blend_state`).
- GPUI's `create_blend_state` expects colours that are not premultiplied. Ours are.
- `PipelineState::new` takes a shader that was compiled at build time.

## Instructions
1. **A shader handle in `gpui`:** a name and a source, cheap to clone, and equal to
   itself. `gpui` does not check or compile it. An app makes it once and keeps it.

2. **A new function on `Window`**, next to `paint_blurred_backdrop`. Let it take a
   struct with defaults, because tasks 4.3, 4.6 and 4.10 add fields. For example
   `paint_backdrop_effect(bounds, BackdropEffect { shader, reach, blur, .. })`. The
   existing functions keep working and do not change.

3. **The scene item stays small.** Put the shader behind a pointer. `Backdrop` can
   then no longer be `Copy`, so some tests need a `.clone()`. Add a test that
   `Primitive` is not larger than before.

4. **Draw it.**
   - Ask `glass-wgsl` for the shader with `prepare`, never with `compile`. Keep the Direct3D
     shader per device.
   - Blend premultiplied colours: source `ONE`, destination `INV_SRC_ALPHA`, for
     colour and alpha. Define that state in our own file.
   - Fill the constants for each backdrop: bounds, copy, scale and opacity.
   - Clip as the existing backdrop does.
   - Afterwards, unbind every slot you used (trap 5). `draw_range_with_texture`
     clears only slot 0.

5. **Opacity.** Multiply the shader's result by the element's opacity. Backdrops
   without a shader keep ignoring it.

6. **Until the shader is ready**, this glass draws nothing and copies nothing. The page and
   the label on top are there, and nothing waits.
   - Do not show a plain blur meanwhile. The fork knows only the drawn bounds, so that would
     be a hard rectangle as large as the glass with its shadow.
   - The glass must appear by itself, also when nothing else moves. Let the shader handle hold
     a state that the renderer sets: busy, ready or failed. While it is busy, look at it from
     `Window::on_next_frame`. That runs without drawing the window. Notify the view only
     when the state changes. **Do not use `request_animation_frame`:** it draws every frame.
   - A renderer that never sets the state, as on other platforms, must not keep this going.
   - An app can ask the handle if it is ready, for example to choose the colour of a label.

7. **When the shader does not work**, or the graphics card is below feature level
   11_0: draw nothing for this backdrop, make no copy, and log one error per shader.
   The page below and the label on top stay visible.

8. **A lost device** (trap 4): the Direct3D shader is made again from the kept bytes,
   without compiling again. A compile that is busy at that moment just goes on.
   Creating the Direct3D shader does happen on the UI thread. Measure it once, on both
   graphics cards, and report it if it takes more than 1 ms.

9. **Do not reorder drawing.** Backdrops with and without a shader can lie in one
   batch. Draw them in their own order.

## Out of scope
Values, and the blurred copy in the shader (task 4.3). Any look. Other renderers:
they still draw nothing for a backdrop, and must still compile.

## Done when
- [ ] Exact properties, 0 levels, at 1x, 1.5x and 2x:
  - a shader that returns `sharp(position)` equals `paint_backdrop`, also at the
    edges of the window, clipped, and inside `Window::paint_layer`;
  - one that returns `vec4(0)` equals the page without glass;
  - painting something after the glass changes nothing outside that thing.
- [ ] A shader that draws a half-transparent premultiplied colour matches a CPU
      calculation within 1 level. So does opacity 0.5.
- [ ] An opacity that changes on a cached view shows on the screen (trap 3 and the
      root `AGENTS.md`).
- [ ] A broken shader draws nothing, logs once in 3 frames, and leaves the rest of
      the page exactly as it was.
- [ ] Two different shaders and a plain backdrop in one batch each look the same as
      they do alone.
- [ ] While the compiler is held back, the page is exactly the page without glass, and the counts
      show no copy. Once it is ready, the glass appears without any other change, and after
      that no more frames are asked for. Nothing is drawn while it is busy. Use no clock time.
- [ ] The other screenshot tests compile their shader first, so that no result depends on the
      speed of the PC.
- [ ] A test loses the device and draws the same picture again. It counts no new
      compile.
- [ ] `backdrop_debug_layer` and `backdrop_shader_inputs` in `safety.rs` include a
      backdrop with a shader. The debug layer gives 0 messages on this PC.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - the renderer uses `compile`;
  - blending with GPUI's own blend state;
  - the position is off by half a pixel;
  - a slot stays bound.
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, on this PC and on WARP. The older tests give the same numbers as
      before.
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
