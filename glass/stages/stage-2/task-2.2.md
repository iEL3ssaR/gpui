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
- [x] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes, and the oracle measurements for `backdrop_shifted` are 0, 0
      and 0.
- [x] With the offset ignored in the shader, `backdrop_shifted` fails. Undo
      that change.
- [x] The screenshot tests pass on GitHub. "Result" gives the WARP numbers for
      the new scene.
- [x] `cargo run -p gpui --example hello_world` still opens.
- [x] `cargo fmt --all --check`, and clippy for `gpui_renderer_d3d11` and
      `glass-screenshot-tests`.
- [x] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [x] "Result" lists every changed line in GPUI's existing files.

---

## Plan

### Copy, draw and resource lifetime

- Replace the empty `Backdrops(range)` arm with a call taking
  `&scene.backdrops[range]`. In the new `src/directx_renderer/glass_backdrop.rs`
  child module, copy and immediately draw each item in slice order before
  copying the next. Keep the existing quad cursor, viewport depth and opaque
  pass. One scratch texture per renderer suffices because the immediate
  context orders each draw before the next overwrite.
- Intersect `Backdrop::read_bounds()` with the target rectangle in scaled
  pixels. Skip empty intersections before rounding. Floor left/top and
  ceil right/bottom to form a half-open `D3D11_BOX` with front 0 and back 1.
  The source is `DirectXResources::render_target` for both window and
  headless draws. The offset has no role in selecting this region.
- Keep an optional texture, shader resource view (SRV) and capacity together
  in `DirectXResources`, initially absent. Allocate on the first nonempty
  copy using `RENDER_TARGET_FORMAT`, default usage, one mip, slice and
  sample, and `D3D11_BIND_SHADER_RESOURCE`. If either axis is too small,
  replace the pair with capacity `max(old, required)` on each axis. Check
  both creation results and returned objects before replacing the pair.
  Reuse the allocation across consecutive frames with backdrops. Every
  backdrop gets fresh pixels.
- At the start of `render`, before `pre_draw`, call a child-module helper
  that drops the entire scratch option when `scene.backdrops.is_empty()`.
  This releases the texture and SRV on the first frame without glass,
  even though the `Backdrops` arm never runs in that frame.
- Leave the color and depth views bound. Like `read_render_target`,
  `CopySubresourceRegion` takes the source texture directly. Copy into
  (0, 0, 0) of scratch subresource 0. Only the scratch texture becomes
  shader input. Return only its SRV and the integer window origin and
  **valid extent** of this copy. Document the safety of each new unsafe
  block.
- In `try_resize`, take the scratch option beside the render target and
  view, after the same-size early return and before `ResizeBuffers`.
  Resizing mutates the existing resources, so this explicitly frees the
  old capacity even when shrinking or if resizing fails. On device loss
  `handle_device_lost_impl` already drops the whole option via
  `self.resources.take()` and clears the context. New resources start
  empty. Put the device-specific pipeline in `DirectXRenderPipelines::new`
  so it survives resizes and is rebuilt on the replacement device.

### Pipeline and shader

Use `PipelineState` with capacity one and `create_opaque_blend_state` to
replace all four channels. Its constructor supplies `GREATER` with zero
depth writes. The draw step takes the copy result and backdrop, uploads
one instance with `update_buffer`, then calls `draw_range_with_texture`
with start 0, count 1 and a null sampler slot. The helper binds the
instance buffer at t1 and the copy at t0 and clears t0 in both shader
stages after drawing.

Use a private `#[repr(C)]` instance with a 64-byte structured buffer stride.
All components are 32-bit. Assert the Rust size and field offsets at
compile time. The last two words are explicitly zeroed.

| Byte offset | Field | Rust | HLSL | Contents |
|---|---|---|---|---|
| 0 | `bounds` | `[f32; 4]` | `float4` | x, y, width, height |
| 16 | `content_mask` | `[f32; 4]` | `float4` | x, y, width, height |
| 32 | `copy_origin` | `[i32; 2]` | `int2` | left, top |
| 40 | `copy_size` | `[i32; 2]` | `int2` | copied width, height |
| 48 | `offset` | `[i32; 2]` | `int2` | signed device-pixel shift |
| 56 | `padding` | `[u32; 2]` | `uint2` | 0, 0 |

In the new `src/glass_backdrop.hlsl`, mirror the full `GlobalParams` (b0,
48 bytes) and `BatchParams` (b1, 16 bytes) declarations. Index t1 by batch
start plus instance ID. Copy only the clipping and device-position math
from `shaders.hlsl` for the four strip vertices. Pass origin, size and
offset as `nointerpolation` integers. In the fragment shader convert
`SV_Position.xy` to integer pixel indices first, subtract offset and copy
origin, clamp each axis to `[0, copy_size - 1]` and return the unmodified
`Texture2D<float4>.Load` at mip 0. This excludes stale texels after a
smaller copy.

Add `glass_backdrop` as the ninth entry in `SHADER_MODULES` and watch
`src/glass_backdrop.hlsl` for rebuilds. In the fxc module loop select
that source only for this entry. Keep the existing profiles and suffixes
for `glass_backdrop_vertex` and `glass_backdrop_fragment`. The two other
loops already use the same list and `SHADER_STAGES`, so they will copy
`glass_backdrop_vs.cso` and `glass_backdrop_ps.cso` from `GPUI_SHADERS_DIR`
or write both empty placeholders on non-Windows debug hosts. Preserve the
release error. Add the module and both `shader_bytes` arms so embedded
objects get the existing empty-bytecode check.

### One offscreen test for the texture lifetime

In the new `directx_renderer/glass_backdrop.rs` test module, use
`D3D11Renderer::new_offscreen` with local font parameters. Drive finished
scenes through `render` and inspect the private scratch option after each
step. Compare texture handles as in `headless_renderer_reuses_target_for_same_size`.

1. Check that the option is empty at creation. Use `try_resize` to set a
   64 × 48 target, render just a solid quad and check again.
2. Render a backdrop, save a clone of its texture handle and verify the
   same texture on a second frame and for a smaller backdrop. Then request
   a wider, shorter copy. Require a different texture with the new width
   and the previous height. Drop the test's cloned handle.
3. At the same target size, render the quad alone and require an empty
   option. Render a backdrop again and verify the texture exists before
   calling `try_resize` with 48 × 40. Check for an empty option on return.
4. Repopulate the scratch texture and verify it exists before calling
   `handle_device_lost` with fresh `DirectXDevices`. Check for an empty
   option immediately after recovery. Rebuild the scene, call
   `mark_drawable`, render and verify the new texture and pixels with
   `read_render_target`. Use a red quad ending at x = 16 on opaque black,
   with a backdrop spanning x = 12 to 24, reach 4 and offset (4, 0).
   On an interior row, x = 18 must now be red and x = 22 black. Skipping
   the draw would leave both black.

### Oracle and checks

1. In `glass/screenshot-tests/src/screenshot.rs`, add `screenshot_with_oracle`
   beside `screenshot` and `screenshot_against`. Split setup from drawing
   and reading a frame in `capture`. Open one headless window, set scale
   once, draw and capture the actual view, then use `Window::replace_root`
   in `update_window` and draw and capture the oracle. Check both dimensions.
   The test platform creates a renderer per window, so this shares the
   device, font setup and grayscale mode even for different root types.
2. Share the three-number printout and `compare` from `compare.rs`. Require
   equal dimensions and zero changed RGBA pixels for the oracle. On failure
   save `NAME-actual.png`, `NAME-oracle.png` and `NAME-diff.png` under
   `target/glass-screenshots/` and stop before any reference update. Let
   the diff painter mark even one-level changes for the oracle. Keep its
   existing threshold for saved references. Keep the tests in `compare.rs`,
   `CHANNEL_LIMIT` and `PIXEL_LIMIT` unchanged. Clear stale outputs at the start.
   After an exact match, pass the same actual image to the saved-reference
   comparison extracted from `screenshot_against`, preserving its limits,
   distinct names and update guard.
3. First add `backdrop_shifted` in `scenes.rs` and see the oracle fail
   against the empty renderer arm. Use whole pixels at 1×, solid colored rectangles
   and one line of IBM Plex Sans. Paint the canvas last across part of the
   text and rectangles with reach 16 and offset (12, 8) px. The oracle
   repeats the full opaque content inside an absolutely positioned
   `overflow_hidden()` container at the glass bounds, with child origin
   (12, 8) minus the glass origin. It paints no backdrop.
4. With the finished renderer, run the original `paragraph_with_backdrop`
   and record its expected failure in Result. The (8, 0) px offset moves
   the text 16 device pixels at 2×. Only after seeing that failure, replace
   that one call with `paint_backdrop(bounds, px(16.))` as authorized in
   Plan review. Keep the scene, size, scale, reach, `paragraph.png` and
   limits unchanged. Record 0, 0, 0 on the rerun. Leave `task-2.1.md` alone.
5. Require 0, 0, 0 before generating only `references/backdrop_shifted.png`
   with the existing opt-in flow. Rerun with updates off. Temporarily ignore
   the shader offset, verify `backdrop_shifted` fails, restore and rerun.
   Document `scenes::backdrop_shifted`, the exact comparison and
   `NAME-oracle.png` in `glass/screenshot-tests/README.md`.
6. Run the Windows checks under **Done when** and record the GPUI diff
   line by line in Result. Report GitHub WARP measurements when available.

### Existing GPUI files to change

| File | Estimated diff | Changes |
|---|---|---|
| `crates/gpui_renderer_d3d11/src/directx_renderer.rs` | +17 / −2 | Child module, scratch and pipeline fields and initialization, release on frames without backdrops and on resize, batch arm, shader enum and two bytecode arms |
| `crates/gpui_renderer_d3d11/build.rs` | +9 / −3 | Module list, source watch and per-module fxc source selection |

All other implementation work is in the two new renderer files and
`glass/screenshot-tests`.

### WARP difference

I compared all 79,872 RGBA pixels in the 416 × 192 GitHub PNGs in
`target/glass-ci/`. These are the only differences and exactly the four
pink pixels in the diff. Coordinates start at (0, 0) in the top left.
Alpha is 255 throughout this table.

| Destination | Source after subtracting (12, 8) | Source and actual RGB | Oracle RGB | Oracle minus actual RGB |
|---|---|---|---|---|
| (112, 93) | (100, 85) | 54, 197, 172 | 56, 197, 173 | +2, 0, +1 |
| (113, 93) | (101, 85) | 54, 197, 172 | 55, 197, 172 | +1, 0, 0 |
| (112, 99) | (100, 91) | 54, 197, 172 | 56, 197, 173 | +2, 0, +1 |
| (113, 99) | (101, 91) | 54, 197, 172 | 55, 197, 172 | +1, 0, 0 |

**The copy is correct at all four pixels.** The glass covers x = 112…335
and y = 60…131. Its first 12 columns read x = 100…111, which remain
visible outside the glass. I compared that whole 12 × 72 strip with
its source in the same WARP frame. The actual matched all 864 pixels.
The oracle differed at the four above. All four source pixels are plain
teal (`#36c5ac`) in both images. Separately, the WARP actual compared
with the saved local PNG measures **1, 306, 0**. That comparison would
pass, but the **2, 4, 0** oracle failure stops the test first.

**Why the oracle differs.** The left clip edge cuts through the shifted
“f” in “ferry”. Both pairs lie immediately below the right ends of its
hook and crossbar. In both images, the two pixels directly above each
pair are white and partially covered teal (194, 237, 230), respectively.
The oracle adds a trace of that same white coverage one row lower.

`glass_backdrop_fragment` uses integer `Load` on already drawn pixels.
The oracle in `scenes.rs` draws the glyph again with a different position
and clip. In `shaders.hlsl`, `monochrome_sprite_vertex` supplies
`SV_ClipDistance` and interpolated atlas coordinates. The fragment shader
samples the glyph with a linear filter, corrects the coverage for gamma
and blends white over teal. A small change in the interpolated vertical
coordinate on the clipped sprite explains this pattern. As a numerical
check, giving the row above a weight of 1/256 with glyph coverages 255/255
and 128/255, then applying the headless gamma 1.8 correction and blending,
predicts both observed RGB triples after rounding. This is a model of the
difference. The PNGs establish which draw differs, but cannot identify
the precise rounding step inside WARP. I did not reproduce WARP locally.

**Options for the architect.** Both keep the zero-difference rule and
the separate saved-reference check. Neither has been tried.

1. **Build the expected image from an unshifted capture.** Render the
   content once without glass on the same device. On the CPU, use the
   original image as an immutable source and replace just the glass
   rectangle in a duplicate with pixels from (x − 12, y − 8). Use the
   test's known rectangle and shift independently of the renderer.
   This keeps the current scene and PNG and catches even one changed
   channel, a wrong shift, missing text in the copy or a misplaced edge
   wherever the source differs. It can miss a glyph or layout error
   shared by both base renders. It also stops exercising GPUI's clipped
   text redraw in the oracle. This requires changing the oracle design
   in instruction 6.
2. **Move the left edge into a gap between glyphs.** For example, try
   x = 104 and width 232, keeping the right edge at 336. The shifted
   left edge would read x = 92, in the measured blank columns 88…94
   before the “f”. This keeps the two GPUI views and checks the shift,
   rectangle edges, text inclusion and exact colors. It could miss a
   clipping error confined to the original cut through the “f”. A
   one-pixel boundary error over uniform teal can be invisible, and
   another glyph or driver could still show rounding differences.
   This needs a new approved reference and a WARP rerun.

## Plan review
**GO for option 1** (third review, about "WARP difference")

Build the expected picture from a capture, with the conditions below. The
zero-difference rule stays. This replaces the redrawn oracle in instruction 6,
which I had approved, and is the permission to change that test helper.

**What I measured.** In the GitHub images, the same four pixels differ. The
glass has 2,560 pixels whose source is still visible outside it. The backdrop
has all of them right and the oracle has four wrong, so the renderer is
correct. I then ran both options in a temporary copy of the repository,
with a switch to use WARP on this PC. WARP gave the same result twice, and the
old oracle reproduced GitHub's 2, 4, 0 exactly.

| Comparison | WARP | RTX 5090 |
|---|---|---|
| Redrawn oracle, left edge at 112 (now) | 2, 4, 0 | 0, 0, 0 |
| Redrawn oracle, left edge at 104 (option 2) | 0, 0, 0 | 0, 0, 0 |
| Redrawn oracle, left edge at 116, 120 and 150 | 27, 17 and 10 pixels differ | 0, 0, 0 |
| Option 1, at all nine left edges I tried | 0, 0, 0 | 0, 0, 0 |

**Why not option 2.** It works at x = 104, but only because of where that edge
falls. Tasks 2.4 to 2.6 put glass over whole paragraphs and on other glass,
where edges must cut through letters. **Why no tolerance:** option 1 does not
need one, and a tolerance would also hide a faint ghost.

### The one way option 1 can miss a ghost

The pixels moved into the glass must come from a capture of **only what was
painted before the glass**. "The content once without glass" is not precise
enough. I painted a solid 10 × 10 rectangle after the glass, at (100, 62), in
its reach. Trap 1 is not fixed yet, so its ghost is in the glass:

| Source of the moved pixels | Result | |
|---|---|---|
| The whole page without glass | 0, 0, 0 | **The ghost is missed** |
| Only what was painted before the glass | 201, 100, 100 | The ghost is caught |

### Conditions

1. **Two separate inputs.** The function that moves the pixels takes the image
   to change and, as its own read-only argument, the image to read from. Say
   in its doc comment that the second holds only what was painted before the
   glass, and why. In `backdrop_shifted` both start from the same capture,
   because the glass is painted last. From task 2.4 on they differ.
2. **The helper can capture several views** in the same window, and the test
   builds the expected picture from them. Tasks 2.4 to 2.6 must not need
   another redesign. A plain capture without moved pixels must also work as
   the expected picture: task 2.5 step 3 needs that.
3. **Independent of the code under test.** The rectangle and the shift are
   whole device pixels written in the test, not read from the scene or a
   `Backdrop`. Reading outside the image is an error and is never clamped.
4. **Test the function itself** on a tiny image with the expected pixels
   written out, and a shift smaller than the rectangle, so that moving pixels
   within one image by mistake would fail. It must run on every system, like
   the tests in `compare.rs`.
5. **See `backdrop_shifted` fail three times,** each undone, with the numbers
   in "Result":
   - the shader ignores the offset;
   - the shader adds 1/255 to red, which only a zero-difference rule catches;
   - the rectangle from the table above is painted after the glass in the
     test, and is in the page capture but not in the source.
6. **Nothing else changes:** no file under `crates/`, no PNG, no limit, and not
   the scene's content, glass or shift. The saved-reference check stays, since
   it catches mistakes that both captures share. Remove the redrawn oracle
   and update `glass/screenshot-tests/README.md`.
7. The GitHub run must pass, with its WARP numbers in "Result".

### For tasks 2.4 to 2.6

- **Outside the glass,** use a capture of the whole page without glass,
  including what is painted after it.
- **Something on top of the glass:** take its rectangle from that same page
  capture. This is only right if the pixels under it are the same with and
  without the shift, so the test must check that first. I tried it with text
  on the glass: 0, 0, 0 on WARP and on the RTX 5090.
- **Glass on glass:** apply the glass panes in painting order. Each one reads
  from the expected picture as it was just before that pane.
- **Colours:** what could leave a ghost needs a colour that differs clearly
  from what the glass should show there.

The stage `README.md` and tasks 2.4 to 2.6 still describe an oracle that
paints the content again. I was asked not to change other files, so the
architect must update them before task 2.4 is planned.

---

The second review follows. It still applies, except where it is about the
oracle.

**GO** (second review)

The revised plan makes all three changes from the first review, and the rest
is still right. I read it against the source. I did not build or run anything.

- **Release:** `render` drops the texture and its view before `pre_draw` when
  the scene has no backdrops. That covers the first frame without glass, and
  frames in a row with glass still share one texture.
- **Lifetime test:** it covers every case I asked for and can be written with
  what the crate's tests can already reach. Holding a clone of the old
  texture while comparing prevents a false match on a reused address. The
  pixel check after device loss is right: with offset 4, x = 18 reads x = 14
  (red) and x = 22 reads x = 18 (black). Without the draw, both are black.
- **Render target stays bound** during the copy. The copy step still returns
  one value, and the copy still cannot be bound as output.
- **Paragraph test:** the plan stays within the permission in the first
  review below, which still applies. The old version is seen failing first.
- **Unchanged and still right:** the struct layout, device loss, resize, and
  the oracle's demand for zero changed pixels.

While building (no new plan needed):

- See the lifetime test fail twice: once without the release in `render`, and
  once without the release in `try_resize`. Undo both and put the runs in
  "Result".
- The notes under "While building" in the first review still apply.

---

**First review: CHANGES.** Its three points under "Must change" are about the
previous version of the plan and are now done.

One point goes against the task, one check is missing, and one step can go.
The rest of the plan is right. I read the plan against the source. I did not
build or run anything in this repository.

### The paragraph test: allowed

**The implementer may change `paragraph_with_backdrop` in task 2.2.** This is
the permission that `glass/AGENTS.md` asks for.

- The test was right for task 2.1, when a backdrop drew nothing. It now
  contradicts this task's goal: an 8 px offset at 2x must move the text by
  16 device pixels, so the picture cannot match `paragraph.png`.
- With a zero offset it checks something that stays true: a copy drawn back
  unchanged changes nothing. Task 2.5 step 3 asks for this same case.
- It gets weaker in one way: it also passes if the backdrop draws nothing.
  `backdrop_shifted` covers that, so both tests must be in this change.

The permission covers only this: call `paint_backdrop(bounds, px(16.))`
instead of `paint_backdrop_with_offset`. The scene, size, scale, reach,
`paragraph.png` and the limits stay as they are. Before changing it, run the
old version once with the finished renderer. It must fail. Put that run in
"Result", and show that the new version measures 0, 0 and 0. Leave
`task-2.1.md` alone.

### Must change

1. **Release the copy texture in a frame without backdrops.** The task says
   "none at all in a frame without backdrops". The plan only avoids *new*
   work in such a frame and keeps the texture until a resize or device loss.
   A window that showed glass once would hold a texture of up to its own size
   for as long as it stays open. The `Backdrops` arm does not run in such a
   frame, so `render` needs one more line that drops the texture when
   `scene.backdrops` is empty. Between frames with backdrops, keep it as
   planned. Update the line estimate.

2. **Test the texture's lifetime.** No screenshot can show it, and nothing in
   the plan checks it. Add a test in the new `glass_backdrop.rs`, in the style
   of `headless_renderer_reuses_target_for_same_size`, using
   `D3D11Renderer::new_offscreen`:
   - no texture before the first backdrop;
   - the same texture on a second frame, and for a smaller backdrop;
   - a new one when a backdrop needs more room;
   - none after a frame without backdrops, and none right after a resize;
   - none right after `handle_device_lost` with new `DirectXDevices`, and a
     backdrop then draws the right pixels again (trap 4).

3. **Do not unbind and rebind the render target around the copy.**
   `CopySubresourceRegion` does not use the pipeline's bindings.
   `read_render_target` already copies from the render target while
   `pre_draw` has it bound. Removing this saves two state changes per
   backdrop and an unsafe block, and nothing can return early with no target
   bound. Task 2.3 checks this with the debug layer. Stage 3 will need to
   unbind, when it draws into the copies.

### What I checked

- **One value leaves the copy step:** yes. It returns the shader view and the
  position and size of the valid part. The draw step gets only that and the
  backdrop, and the offset plays no part in choosing the area.
- **Trap 5:** correct. The scratch texture has only
  `D3D11_BIND_SHADER_RESOURCE`, so it cannot be bound as output. The render
  target is never shader input. `draw_range_with_texture` clears t0 in both
  stages after drawing.
- **One scratch texture is enough,** because each backdrop is copied and drawn
  before the next copy. Clamping to the valid size, not the capacity, keeps
  old pixels out after a smaller copy.
- **Device loss:** `handle_device_lost_impl` drops `DirectXResources` and
  builds new `DirectXRenderPipelines`, so both new objects are covered.
- **Resize:** releasing next to the render target is right.
  `recreate_resources` changes the existing struct, so the texture would
  otherwise survive.
- **Structs:** they match. I compiled a mock of the planned table with
  `fxc /T vs_4_1` outside the repository. It reports offsets 0, 16, 32, 40, 48
  and 56, and size 64. `GlobalParams` (48 bytes) and `BatchParams` (16 bytes)
  match their Rust structs too. The Rust table has no implicit padding.
- **Depth:** `PipelineState::new` gives `GREATER` without depth writes, and
  `render` already sets the depth for every batch that is not quads.
- **Shader build:** all three paths use `SHADER_MODULES`, so one new entry
  covers them.
- **Oracle:** it demands zero changed pixels, not the shared limits, and stops
  before a reference can be written. `Window::replace_root` exists, and the
  test platform creates one renderer per window, so both pictures come from
  the same device and glyph atlas.

### While building

- In `backdrop_shifted`, keep the coloured rectangles solid, or let the glass
  overlap them. A rounded or bordered one that lies only in the reach can hit
  trap 2.
- Marking one-level differences in the oracle's difference image is fine.
  Leave the existing tests in `compare.rs`, `CHANNEL_LIMIT` and `PIXEL_LIMIT`
  unchanged.
- Add `NAME-oracle.png` and the new scene to
  `glass/screenshot-tests/README.md`.

## Result

### Option 1 follow-up after the WARP failure

The third plan review replaces the redrawn oracle described in the original
results below. The previous GitHub run measured **2, 4, 0** against that
old oracle. The numbers here are maximum RGBA channel difference, changed
pixels and pixels over two levels.

`backdrop_shifted` now captures `BeforeGlass` in the same window and reads
all shifted pixels from that immutable image. Glass is last in this scene,
so a clone supplies the destination. The test specifies columns `112..336`,
rows `60..132` and offset `(12, 8)` in device pixels. `OracleViews::capture`
can capture multiple stages, or the test can return a plain capture. The
oracle still requires zero changed pixels before the saved-reference check.

Added `glass/screenshot-tests/src/oracle.rs` and updated the test README.
The pixel helper and its tests compile independently of GPUI and Windows.
`cargo nextest run --locked -p glass-screenshot-tests -E "test(oracle::)"`
first failed to compile because `shift_pixels` was missing, then passed
both tests. A 4 × 3 image checks a one-pixel shift with overlapping
rectangles and a later mark outside the glass. The second test checks that
an out-of-bounds source fails. I ran these tests on Windows.

#### Deliberate failures with the new oracle

I ran `cargo nextest run --locked -p glass-screenshot-tests -E "test(backdrop_shifted)" --no-capture`
for each change separately, restoring it before the next run.

| Temporary mistake | Oracle measurements | Outcome |
|---|---|---|
| Paint a solid red 10 × 10 rectangle at (100, 62) after the glass and include it in a separate page capture, keeping it out of `BeforeGlass` | 201, 100, 100 | Failed on the shifted ghost. Both images were red at (100, 62). At (112, 70) the actual was red and the oracle was teal. |
| Add 1/255 to the fragment shader's red output | 1, 8878, 0 | Failed even though no pixel exceeded two levels. |
| Ignore the shader offset | 231, 5335, 5335 | Failed on the missing shift. |
| All three changes undone | 0, 0, 0 | Passed. The saved reference also measured 0, 0, 0. |

I checked that the shader and all three reference PNGs had the same SHA-256
hashes as before these runs. This follow-up leaves no diff under `crates/`,
in `compare.rs` or in the references. The GPUI diff below still describes
the original implementation.

#### Local WARP and Windows checks after restoration

For a local software-renderer run I used a Cargo path override in
`target/glass-warp-22/warp.toml`. The renderer copy there differs by one
line in adapter selection, which skips adapters other than Microsoft Basic
Render Driver. With `RUST_LOG=gpui_renderer_d3d11::directx_devices=info`,
`cargo test --locked --offline --config target/glass-warp-22/warp.toml -p glass-screenshot-tests -- --nocapture --test-threads=1`
logged that driver and passed all 10 tests. The regular focused run logged
NVIDIA GeForce RTX 5090.

| Comparison | Local WARP | Local RTX 5090 |
|---|---|---|
| `backdrop_shifted` against the new oracle | **0, 0, 0** | **0, 0, 0** |
| `backdrop_shifted` against its saved reference | 1, 306, 0 | 0, 0, 0 |
| `paragraph` and `paragraph_with_backdrop` against `paragraph.png`, each | 1, 6318, 0 | 0, 0, 0 |
| `rectangles` against its saved reference | 1, 100, 0 | 0, 0, 0 |

I ran the following checks without the override.

| Command | Output summary |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 18 passed, 0 skipped. |
| `cargo run -p gpui --example hello_world` | Opened a responsive window. I closed it and saw exit 0. |
| `cargo fmt --all --check` | Exit 0. |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed. |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed. |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 804 passed, 3 skipped. |
| `git diff --check` | Exit 0. |

#### GitHub WARP results

On 2026-12-22, GitHub ran
`cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast`
on Microsoft Basic Render Driver (WARP, Direct3D feature level 11.1).
Nextest run `5bd82dd0-fc9a-4084-a7fb-16070fb9f838` reported **10 passed,
0 skipped**. The revised oracle matched every pixel, and all measurements
matched the local WARP run.

| Comparison | Max channel difference | Changed pixels | Pixels over 2 |
|---|---:|---:|---:|
| `backdrop_shifted` against the oracle | 0 | 0 | 0 |
| `backdrop_shifted` against its saved reference | 1 | 306 | 0 |
| `paragraph` against `paragraph.png` | 1 | 6318 | 0 |
| `paragraph_with_backdrop` against `paragraph.png` | 1 | 6318 | 0 |
| `rectangles` against its saved reference | 1 | 100 | 0 |

### Original implementation

The Windows renderer now copies and draws each backdrop in batch order.
`src/directx_renderer/glass_backdrop.rs` owns the copy and draw steps and
the offscreen lifetime test. The copy keeps the render target bound.
Successive draws reuse one scratch texture, growing each dimension as
needed. The renderer releases it on the first frame without backdrops,
on resize and on device replacement. `src/glass_backdrop.hlsl` clips the
draw to the content mask and loads from the valid part of the copy.
The shader replaces RGBA without blending.

Added the same-window oracle helper, the `backdrop_shifted` scene and its
416 × 192 reference, and updated the screenshot README. The oracle checks
every channel before the saved reference can be read or written. Its
difference image marks even a one-level change. Existing PNGs, comparison
tests and limits are unchanged.

### Test-first run and reference

Measurements below are maximum RGBA channel difference, changed pixels,
and pixels over two levels, in that order.

- `cargo nextest run --locked -p glass-screenshot-tests -E "test(backdrop_shifted)" --no-capture`
  ran before any renderer changes. The empty batch arm failed the oracle
  with **231, 5335, 5335**. I inspected the actual, oracle and difference
  images in `target/glass-screenshots/`.
- With the renderer in place, the same command gave **0, 0, 0** against
  the oracle and failed because the reference did not exist yet. Running
  it with `GLASS_UPDATE_REFERENCES=1` wrote only `backdrop_shifted.png`
  and failed as designed. With updates off it passed with **0, 0, 0**
  against both the oracle and the saved image.
- `cargo nextest run --locked -p glass-screenshot-tests -E "test(paragraph_with_backdrop)" --no-capture`
  with the finished renderer and the original (8, 0) px offset failed
  against `paragraph.png` with **226, 72706, 72706**. I changed only the
  approved call to `paint_backdrop(bounds, px(16.))`. The rerun passed
  with **0, 0, 0**.

### Deliberate failures

`cargo nextest run --locked -p gpui_renderer_d3d11 -E "test(backdrop_texture_lifetime)" --no-capture`
passed with the releases in place. It checked initial absence, reuse on
equal and smaller draws, growth from 20 × 24 to 28 × 24, release and
recovery. After replacing the device, the shifted edge was red at
(18, 12) and black at (22, 12).

| Temporary change | Observed failure |
|---|---|
| Omit `release_unused_backdrop` in `render` | Lifetime test failed at `frame without backdrops`. |
| Restore that call, then omit `backdrop_scratch.take()` in `try_resize` | Lifetime test failed at `resize`. |
| Restore the resize release, then omit `input.offset` from the fragment shader subtraction | The focused `backdrop_shifted` command failed the oracle with **231, 5335, 5335**. |

I restored the subtraction and checked that both releases and the offset
are present. Both tests passed in the runs below.

### Final local checks on Windows

| Command | Output summary |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 16 passed, 0 skipped. The shifted oracle, shifted reference, paragraph, paragraph with backdrop and rectangles each measured **0, 0, 0**. |
| `cargo run -p gpui --example hello_world` | Opened a responsive window. I verified the window handle, closed the window and saw exit 0. |
| `cargo fmt --all --check` | Exit 0, no output. |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed. |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed. |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 802 passed, 3 skipped, including a rerun after adjusting diagnostics for mismatched image sizes. |
| `git diff --check` | Exit 0. |

PowerShell blocked the Visual Studio startup script. Cargo found the
installed tools and compiled the shaders on Windows. Cargo reported the
existing unused workspace dependency `gpui_platform` and unused
`workspace.package.publish` warnings. I did not run GitHub, WARP CI,
other platforms or the precompiled and placeholder shader paths.

### Every change to existing GPUI files

`git diff --unified=0 -- crates` shows 24 additions and 5 deletions across
the two existing files. The new Rust and HLSL files are separate.

```diff
diff --git a/crates/gpui_renderer_d3d11/build.rs b/crates/gpui_renderer_d3d11/build.rs
index 39447c42..10deaebf 100644
--- a/crates/gpui_renderer_d3d11/build.rs
+++ b/crates/gpui_renderer_d3d11/build.rs
@@ -8 +8 @@ use std::{
-const SHADER_MODULES: [&str; 8] = [
+const SHADER_MODULES: [&str; 9] = [
@@ -16,0 +17 @@ const SHADER_MODULES: [&str; 8] = [
+    "glass_backdrop",
@@ -34,0 +36 @@ fn main() {
+    println!("cargo:rerun-if-changed=src/glass_backdrop.hlsl");
@@ -101,2 +103 @@ mod shader_compilation {
-        let shader_path =
-            PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/shaders.hlsl");
+        let src = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("src");
@@ -111,0 +113,4 @@ mod shader_compilation {
+            let shader_path = src.join(match module {
+                "glass_backdrop" => "glass_backdrop.hlsl",
+                _ => "shaders.hlsl",
+            });
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer.rs b/crates/gpui_renderer_d3d11/src/directx_renderer.rs
index d73eeeef..146c1371 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer.rs
@@ -0,0 +1,2 @@
+mod glass_backdrop;
+
@@ -134,0 +137 @@ struct DirectXResources {
+    backdrop_scratch: Option<glass_backdrop::Scratch>,
@@ -147,0 +151 @@ struct DirectXRenderPipelines {
+    backdrop_pipeline: PipelineState<glass_backdrop::Instance>,
@@ -485,0 +490 @@ impl D3D11Renderer {
+        self.release_unused_backdrop(scene);
@@ -549,2 +554 @@ impl D3D11Renderer {
-                // Backdrops are recorded in the scene but do not draw yet.
-                PrimitiveBatch::Backdrops(_) => Ok(()),
+                PrimitiveBatch::Backdrops(range) => self.draw_backdrops(&scene.backdrops[range]),
@@ -707,0 +712 @@ impl D3D11Renderer {
+        resources.backdrop_scratch.take();
@@ -1056,0 +1062 @@ impl DirectXResources {
+            backdrop_scratch: None,
@@ -1144,0 +1151 @@ impl DirectXRenderPipelines {
+            backdrop_pipeline: glass_backdrop::pipeline(device)?,
@@ -1912,0 +1920 @@ pub(crate) mod shader_resources {
+        GlassBackdrop,
@@ -1936,0 +1945,6 @@ pub(crate) mod shader_resources {
+            (ShaderModule::GlassBackdrop, ShaderStage::Vertex) => {
+                compiled_shader!("glass_backdrop_vs")
+            }
+            (ShaderModule::GlassBackdrop, ShaderStage::Fragment) => {
+                compiled_shader!("glass_backdrop_ps")
+            }
```

## Review
**GO** (second review, the new oracle)

The change meets all conditions of the third plan review that can be checked
here. The GitHub run is still open, so the task is not done until it passes.

**The expected picture is built only from what was painted before the glass**
- `BeforeGlass` draws the background, the three rectangles and the text, and
  nothing else. `Shifted` draws the same content and then the glass.
- `shift_pixels` takes that capture as its own read-only argument,
  `before_glass`, and reads every moved pixel from it. Its doc comment says
  what may be in it, and why.
- The page around the glass starts as a copy of the same capture. That is
  right here because the glass is painted last. The comment and the README say
  that later scenes need a separate page capture.

**The other conditions**
- **Several captures:** `OracleViews::capture` takes any view, in the same
  window and so on the same device. A plain capture can also be the expected
  picture, as task 2.5 step 3 needs.
- **Independent:** the rectangle `112..336` × `60..132` and the shift (12, 8)
  are written in the test in device pixels. Reading outside the image fails.
- **Helper tests:** the expected pixels are written out, the shift is smaller
  than the rectangle, and `oracle.rs` does not depend on Windows or GPUI. I
  ran them on Windows only.
- **Nothing else changed:** no file under `crates/`, no PNG, no limit, and not
  `compare.rs`, the manifests or the workflow. The scene's content, glass and
  shift are the same. The redrawn oracle is gone and the README is updated.

**Deliberate mistakes.** I made them in a temporary copy of the working tree,
with a switch to use WARP, so nothing had to be undone in the repository. The
copy is deleted. Each number is the oracle's, and was the same on WARP and on
the RTX 5090:

| Mistake | Oracle | |
|---|---|---|
| None, before and after the others | 0, 0, 0 | Passes |
| The shader ignores the offset | 231, 5335, 5335 | Caught |
| The shader adds 1/255 to red | 1, 8878, 0 | Caught |
| A rectangle painted after the glass, at (100, 62), source as it should be | 201, 100, 100 | Caught |
| The same rectangle, but the source is the whole page (extra) | 0, 0, 0 | **The oracle misses the ghost** |
| `shift_pixels` reads from the image it writes (extra) | 231, 7528, 7528 | Caught, also by its own test |

The first three mistakes give the numbers in "Result". The fifth row shows
why the source matters: only the saved reference failed there, and a new
scene has no trusted reference yet. In tasks 2.4 to 2.6, check in every
review which capture is passed as `before_glass`.

**Checks I ran in the repository**

| Check | Result |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 18 passed. The oracle and all four reference comparisons measure 0, 0, 0 |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 804 passed, 3 skipped |
| `cargo fmt --all --check` | Exit 0 |
| Clippy for `gpui_renderer_d3d11` and `glass-screenshot-tests` | Passed |
| `hello_world` | Opened, responded and closed with exit 0 |

On WARP all 10 screenshot tests passed, and `backdrop_shifted` measured
1, 306, 0 against its saved reference, within the limits. Expect the same
numbers on GitHub.

**Before you commit:** add the new file `glass/screenshot-tests/src/oracle.rs`.
After the GitHub run, add its WARP numbers to "Result" and tick the last box.
The architect must still update the stage `README.md` and tasks 2.4 to 2.6,
which describe the old oracle, before task 2.4 is planned.

---

The first review follows. It is about the renderer and still applies, except
for its point about the oracle.

**GO**

The code follows the approved plan and every point from the plan reviews. The
GitHub run is still open, so the task is not done until it passes.

**The points from the plan review, checked in the code**
- **One value leaves the copy step.** `copy_backdrop` returns `Captured`: the
  shader view, and the position and size of the valid part. `draw_backdrop`
  gets only that and the backdrop. The offset is not used when copying.
- **Trap 5.** The copy has only `D3D11_BIND_SHADER_RESOURCE`, so it can never
  be bound as output. The render target is never shader input and stays bound
  during the copy. `draw_range_with_texture` clears the slot after each draw.
- **Texture lifetime.** One texture, reused and grown per axis. It is dropped
  at the start of a frame without backdrops and in `try_resize`. On device
  loss it goes with `DirectXResources`, and the pipeline is rebuilt with
  `DirectXRenderPipelines`.
- **Structs.** Same fields, order and types in Rust and HLSL. Compile-time
  checks fix the Rust offsets and the size of 64 bytes. The HLSL struct has
  the layout I compiled with `fxc` for the plan review: the same offsets and
  64 bytes.
- **Oracle.** `screenshot_with_oracle` demands zero changed pixels and equal
  sizes, in one window. It fails before the saved reference is read or
  written.
- **Paragraph test.** Only the permitted call changed. The scene, size, scale,
  reach, `paragraph.png` and limits did not.

**What changed.** The diff under "Result" is identical to
`git diff --unified=0 -- crates`: 24 lines added and 5 removed in two files.
Outside those there are only the two new renderer files, the screenshot tests
with their README and one new PNG, and this file. `paragraph.png`,
`rectangles.png`, the tests in `compare.rs`, both limits, `Cargo.toml` and
`Cargo.lock` are unchanged. I found nothing the task or the plan review did
not ask for.

**Checks I ran on this PC**

| Check | Result |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 16 passed |
| The oracle and all four saved-reference comparisons | 0, 0 and 0 each |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 802 passed, 3 skipped |
| `cargo fmt --all --check` | Exit 0 |
| Clippy for `gpui_renderer_d3d11` and `glass-screenshot-tests` | Passed |
| `hello_world` | Built it and started the program: the window opened, responded, and closed with exit 0 |
| `backdrop_shifted` with `GPUI_SHADERS_DIR` set to the compiled shaders | Passed, 0, 0 and 0. "Result" lists this path as not run |

**Deliberate failures**, each undone afterwards:

| Change | Result |
|---|---|
| Shader ignores the offset | `backdrop_shifted` fails the oracle with 231, 5335 and 5335, as in "Result". The lifetime test's pixel check fails too |
| No release in `render` | Lifetime test fails at `frame without backdrops` |
| No release in `try_resize` | Lifetime test fails at `resize` |

After restoring, SHA-256 hashes of the renderer sources, the screenshot tests
and the references matched those from before, and the tests passed again.

**Not checked here:** GitHub and its WARP numbers, the placeholder shaders on
other systems, and backdrops in a real window. `hello_world` has none. The
example in task 2.3 is the first check of that.

**Before you commit:** look at
`glass/screenshot-tests/references/backdrop_shifted.png`. The text and the
rectangles inside the glass should be moved 12 px right and 8 px down. Add
the three new files: `directx_renderer/glass_backdrop.rs`,
`glass_backdrop.hlsl` and the PNG. After the GitHub run, add its WARP numbers
to "Result" and tick the last box.
