# Task 2.2: Copy and draw back on Windows

**Plan review needed:** yes

## Goal
On Windows, each backdrop copies the part of the window behind it and draws
that copy back, moved by its offset.

## Context
Read the stage `README.md`, `glass/docs/architecture.md`, and task 2.1's
"Result".

**Where a frame is drawn** (`crates/gpui_renderer_d3d11/src/directx_renderer.rs`):
- `D3D11Renderer::render` calls `pre_draw` (clears and binds the render
  target and depth buffer), draws all solid rectangles with
  `draw_opaque_quads`, then walks `scene.batches()`. For every batch that is
  not quads it fixes the depth to `quad_depth(quad_cursor, ...)` with
  `set_viewport_depth_range`. Task 2.1 added a `PrimitiveBatch::Backdrops`
  arm that does nothing.
- The render target is `DirectXResources::render_target`: buffer 0 of the
  swap chain in a window, a plain texture when headless
  (`create_render_target_and_its_view`). Format `RENDER_TARGET_FORMAT`
  (`B8G8R8A8_UNORM`), one sample. It has no shader-resource binding.
- `ID3D11DeviceContext::CopySubresourceRegion` copies part of one texture into
  another without binding either one to the pipeline.
- `PipelineState::draw_range_with_texture` binds a texture as shader input,
  draws, and unbinds it again.
- `create_depth_stencil_state(device, D3D11_DEPTH_WRITE_MASK_ZERO)` is the
  depth state of every batch except the solid rectangles.
- `handle_device_lost_impl` rebuilds `DirectXRenderPipelines` and drops
  `DirectXResources` (trap 4). `try_resize` recreates the render target.

**Shaders** (`crates/gpui_renderer_d3d11/build.rs`): every name in
`SHADER_MODULES` is compiled from `src/shaders.hlsl` with `fxc.exe`. The same
list is used by `copy_precompiled_shaders` (`GPUI_SHADERS_DIR`) and
`write_placeholder_shaders` (non-Windows hosts). `shader_resources::shader_bytes`
loads the result. `GlobalParams` in `shaders.hlsl` must match the Rust struct
of the same name. `clip_to_mask` and `to_device_position_impl` show how a
rectangle is clipped to its content mask.

**Trap 5.** Direct3D 11 never binds one texture as input and output at the
same time. It silently replaces the input with nothing, and a shader that
reads nothing gets zeros. In this task that means: never read the render
target in a shader, and unbind the copy after drawing it. Stage 3 draws
into the copies to blur them. Task 2.3 tests this.

**Tests.** `glass/screenshot-tests/src/screenshot.rs` has `capture` and
`screenshot`.

## Instructions
1. **The copy step.** Put it in a new child module,
   `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs`. For one
   backdrop: take the area it reads (task 2.1), clip it to the render target,
   and round it outward to whole pixels. If nothing is left, skip the
   backdrop. Copy that area with `CopySubresourceRegion` into a texture of the
   render target's format that can be read by shaders. Keep these textures
   between frames and grow them when too small: no texture per frame, and
   none at all in a frame without backdrops. The step returns one value: the
   copy's shader view, and the position and size in the window that it holds.
   Nothing else leaves the copy step.

2. **The draw step.** Takes that value and the backdrop. It draws the
   backdrop's bounds, clipped to its content mask. Each pixel reads the copy
   with `Texture2D.Load` at its own position minus the offset, minus the
   copy's position, clamped to the copy. No sampler. **No blending**: the
   pixel is replaced, alpha included, so a read that returns zeros shows up
   in every test. Use the same depth state as the other batches that are not
   quads. Unbind the copy when done.

3. **The shader** goes in a new file,
   `crates/gpui_renderer_d3d11/src/glass_backdrop.hlsl`. Change `build.rs` as
   little as possible, but cover all three paths (`fxc`,
   `GPUI_SHADERS_DIR`, placeholders). Copy the few helpers you need rather
   than including `shaders.hlsl`. The instance struct must match its HLSL
   twin byte for byte, with no implicit padding (root `AGENTS.md`).

4. **Hook it up.** The `Backdrops` arm in `render` copies and then draws each
   backdrop, in order. Keep the lines added to `directx_renderer.rs` few. Put
   the new GPU objects where `handle_device_lost_impl` and `try_resize`
   already rebuild or release things, and say in the plan which and why.

5. **Oracle comparison.** Add a helper to `glass/screenshot-tests` that draws
   a view and an oracle view at the same size and scale in one run, and
   prints the three numbers as `screenshot` does. It demands **identical**
   pixels, not the shared limits: the same device draws both in the same
   run. If a scene cannot reach zero, stop and report why. Do not loosen it.
   On failure it saves the actual, the oracle and a difference image in
   `target/glass-screenshots/`. Then it compares the view with its saved
   reference as before, with the shared limits. See "How the tests prove
   things" in the stage `README.md`.

6. **Screenshot test.**
   - `backdrop_shifted`: coloured rectangles and a line of text, and a
     backdrop over part of both with reach 16 px and offset (12, 8) px,
     painted last. The oracle paints the same content, then, in an element at
     the glass's bounds that clips its children, the same content moved by
     the offset. Place everything on whole pixels. Until task 2.4 a backdrop
     is ordered only by what it overlaps, so let the glass cover part of the
     text and not only the rectangles. Otherwise text in its reach can be
     drawn after the copy, and the test hits trap 2.

## Out of scope
Fixing traps 1 and 2 (tasks 2.4 and 2.5). The window's edge test, the trap 5
tests and the example window (task 2.3). Blur, shapes, opacity, rounded
corners. Counting copies (stage 5). Other renderers.

## For the person
Look at the new reference before you commit.

## Done when
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, and the oracle measurements for `backdrop_shifted` are 0, 0
      and 0.
- [ ] With the offset ignored in the shader, `backdrop_shifted` fails. Undo
      that change.
- [ ] The screenshot tests pass on GitHub. "Result" gives the WARP numbers for
      the new scene.
- [ ] `cargo run -p gpui --example hello_world` still opens.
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
