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

**Premultiplied or straight alpha.** Find out from the source which of the two
GPUI's render target holds, and say which in the plan. A blur must average
premultiplied colours, or translucent edges turn dark.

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

2. **Blur in two steps**, in the new `glass_backdrop/blur.rs` and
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

3. **Trap 5, only what the blur needs to work.** Unbind a texture as input before
   drawing into it, and as output before reading it. After the last step, restore
   the render target, the depth buffer and the viewport with its depth range.
   Task 3.3 lists what is bound where, and proves it.

4. **One saved reference:** `blur_paragraph`, with the limit for blurred
   references. The person looks at it.

5. Name the shader inputs that Rust and HLSL share as in `Instance`, with the
   same compile-time checks on size and offsets.

## Out of scope
Speed: a strong blur at full size is slow, and task 3.6 fixes that. Proving
that nothing later shows up and that trap 5 is handled (task 3.3). Several
strengths and glass on glass (task 3.4). The example window (task 3.4). Sharing
or keeping blurs (stage 5).

## For the person
Look at the new reference `blur_paragraph.png` before you commit. The text
behind the glass is soft and even, with no lines, blocks or dark rim. The text
beside the glass is as sharp as before.

## Done when
- [x] The tests in step 1 fail before step 2 and pass after, except the
      ones that hold without a blur. "Result" lists both runs.
- [x] Each of these mistakes makes at least one test fail. "Result" names it.
      Undo each one.
  - the weights are not divided by their sum;
  - the strength is 10% too large;
  - the second step is left out.
- [x] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes. The tests of stage 2 still measure 0, 0 and 0.
- [ ] The largest difference in each blur test is in "Result", for this PC, for
      WARP on this PC and for GitHub.
- [x] `cargo fmt --all --check`, and clippy for `gpui_renderer_d3d11` and
      `glass-screenshot-tests`.
- [x] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [x] "Result" lists every changed line in GPUI's existing files. Expect a few
      in `build.rs` and in the pipeline and shader lists of
      `directx_renderer.rs`, and none in `render`.

---

## Plan

### Tests first

Add the six tests in `glass/screenshot-tests/src/scenes/blur.rs`. Paint the
pane last with zero extra reach. Capture the actual scene, then replace the
root in the same window with `OracleViews::capture`. Each second capture below
contains only the paint before the pane, except for the sharp control in
`blur_zero`. No scene has later paint.

| Test | Second capture and comparison |
|---|---|
| `blur_paragraph` | Cream page and paragraph alone at 2x. Cover part of the text. Logical σ 10.25 gives device σ 20.5 and renderer radius 62. |
| `blur_rectangles` | The three rectangles on their dark page at 1x. Cross the rounded corners with the pane, σ 3. |
| `blur_at_window_edge` | Background and high-contrast horizontal and vertical stripes crossing the pane boundary at 1x. Put the pane against two window edges so the 18 px reach at σ 6 is clipped. |
| `blur_strongest` | Large contrasting blocks with edges in both directions at 1x. Place the pane across them at σ 40, radius 120. |
| `blur_flat` | Uniform non-black page alone at 1x. Compare the entire image exactly at σ 3 and 20, with distinct output names. |
| `blur_zero` | Detailed page with `paint_backdrop` at the same bounds and reach. Require exact equality with `paint_blurred_backdrop` at zero. |

Add a scene entry point in `screenshot.rs` that calls `prepare_output` before
opening the window. For the first four, give the full earlier image, explicit
device-pixel pane ranges and device σ to task 3.1's independent five-deviation
`gaussian`. Replace only that rectangle in a clone of the earlier image.
Use `check_blur` for every RGBA channel, at most 2 inside and 0 outside, with
no exceptions. Use `screenshot_against_oracle` without a reference for the
last two. Run before touching the renderer and again after the change.

```powershell
cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast scenes::blur::
```

Expect four failures against the Gaussian while rendering is sharp. Check
the paragraph reference only after its Gaussian passes. Give blurred
references a separate comparison using `max_channel <= 4`, equal dimensions
and a diff threshold of 4. Keep the old reference rules and constants intact.
Set `GLASS_UPDATE_REFERENCES=1` only for `-- --exact scenes::blur::blur_paragraph`
on the default device. Expect the write to fail the test, unset the variable
and rerun. Leave this one new PNG for the person's visual check.

### Colour and storage

The Windows target holds **premultiplied alpha**. In
`crates/gpui_renderer_d3d11/src/directx_renderer.rs:1535` the composition
swap chain sets `AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED`. The actual writes
follow from `create_blend_state` at lines 1707–1712. Line 1709 sets
`SrcBlend = D3D11_BLEND_SRC_ALPHA`, so straight shader RGB contributes
`src.rgb * src.a`. Source alpha contributes `src.a` and both destination
terms use `1 - src.a`. Transparent windows clear to zero (lines 1503–1507).
Average all four stored channels directly, with no alpha or colour-space
conversion. Disable blending for both passes so each write replaces the texel.

| Texture | Format | Views and use |
|---|---|---|
| Sharp copy in `Scratch` | `RENDER_TARGET_FORMAT` (`DXGI_FORMAT_B8G8R8A8_UNORM`, line 73) | Existing shader resource view (SRV) only. Preserve the copy. |
| Horizontal result | `DXGI_FORMAT_R16G16B16A16_FLOAT` | Render target view (RTV) for pass one, SRV for pass two |
| Vertical result | `RENDER_TARGET_FORMAT` | RTV for pass two, SRV for `draw_backdrop` |

Insert the blur in `draw_backdrops` immediately after a successful copy.
At zero return that same `Captured` before any blur allocation, upload or
state change. Lazily create the two single-sample, single-mip textures with
both bind flags as one optional pair in `Scratch`, at its capacity. Reuse
their storage across panes and frames, overwriting the valid area each time.
Growth replaces `Scratch` and drops the pair. A frame without backdrops,
resize or device loss already drops it. Keep one lazy opaque blur pipeline
in `DirectXRenderPipelines` so device replacement resets it too. Check all
created views and textures for null and document each unsafe call.

### Shader and shared layout

Register `glass_blur` for both 4.1 stages, its source file and rebuild trigger.
Use one `PipelineState` with `create_opaque_blend_state`. Upload two instances
once per blurred pane, with axes (1, 0) and (0, 1). Define `Instance` in
`blur.rs` and `glass_blur.hlsl` with identical names and order. Use Rust
`#[repr(C)]` and const assertions for `size_of` of 32 and every `offset_of!`.

| Field | Rust | HLSL | Byte offset |
|---|---|---|---:|
| `copy_size` | `[i32; 2]` | `int2` | 0 |
| `axis` | `[i32; 2]` | `int2` | 8 |
| `sigma` | `f32` | `float` | 16 |
| `radius` | `i32` | `int` | 20 |
| `padding` | `[u32; 2]` (zero) | `uint2` | 24 |

`glass_blur_vertex` generates four clip-space corners from `SV_VertexID`,
independent of the window size. Use the existing vertex `BatchParams` at
`b1` (start index and three padding words) plus `SV_InstanceID` to read
`StructuredBuffer<Instance>` at `t1`. Pass the fields without interpolation.
`glass_blur_fragment` uses integer local `SV_Position.xy` and mip-zero
`Texture2D<float4>.Load` at `t0`. Clamp **each** coordinate
`pixel + i * axis` to `[0, copy_size - 1]` componentwise in both passes.
Only `Captured::size` is valid, even when the allocation is larger. The
window origin only matters when drawing back.

Use the unrounded device σ from `Backdrop::blur` and the integer radius from
`gpui::blur_reach` (ceil of 3σ, up to 192). Start with the centre at weight
one, then accumulate both sides through the radius inclusive with weights
`exp(-0.5 * (i / sigma)^2)`. Divide the float4 sum by the accumulated weight
including both sides on each pass.

### Bindings for each pane

1. `copy_backdrop` copies from the window target into the unbound sharp
   texture. The window RTV and depth-stencil view (DSV) are still bound.
   Before switching targets, retain those views from `DirectXResources` and
   save the single active viewport with `RSGetViewports`. The cached
   `resources.viewport` lacks the fixed `MinDepth = MaxDepth = quad_depth(...)`
   set for this batch at lines 524–525.
2. Clear vertex and pixel shader slot `t0` before binding the horizontal
   RTV alone via `OMSetRenderTargets`, detaching the window RTV and DSV.
   Set a viewport at (0, 0) of exactly `Captured::size`, depth 0 to 1.
   `draw_range_with_texture` draws instance 0 with the sharp SRV at VS/PS
   `t0`, instances at VS/PS `t1` and null PS sampler 0. It clears both
   `t0` bindings immediately after drawing.
3. With both inputs clear at `t0`, replace the horizontal RTV with the
   vertical RTV alone. This unbinds the horizontal output before reading
   it. Keep the copy viewport and no DSV. Draw instance 1 with the horizontal
   SRV at both `t0` slots. The helper clears both again.
4. Restore the window RTV and DSV together without clearing either, removing
   the vertical output. Restore the saved viewport including both depth
   endpoints with `RSSetViewports`. Run the passes inside a fallible closure
   and restore before propagating its result, including on error.
5. Return the vertical SRV with unchanged `origin` and `size`. The existing
   `draw_backdrop` rebinds its own pipeline and `t1`, reads the result at
   `t0` and clears it in both stages. Finish this sequence for **each pane**
   before the next copy, even within a batch. Leave the existing viewport
   reset for subsequent opaque quads alone.

### Verification on Windows

Run the scene filter with three individual temporary changes. Omit weight
normalization, increase shader σ by 10%, then bypass the vertical pass by
returning the horizontal SRV. Record a failing test for each, reverting
each change before the next. Run the clean checks from Developer PowerShell.

```powershell
cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture
cargo fmt --all --check
cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings
cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings
cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"
git diff --check
```

Repeat task 3.1's local WARP run with a fresh copy of the finished renderer
crate in `target/glass-warp-32/renderer`. In that copy alone, have
`directx_devices.rs::get_adapter` skip every adapter except Microsoft Basic
Render Driver. Verify that is the only difference. Set Cargo's `paths` in
`target/glass-warp-32/warp.toml` to
`["C:/dev/personal/gpui/target/glass-warp-32/renderer"]`. With reference
updates off, run from the root and verify the driver and feature level in
the log before counting the run as WARP.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo test --locked --offline --config target/glass-warp-32/warp.toml -p glass-screenshot-tests -- --nocapture --test-threads=1
```

Record both test-first runs, each blur's maxima and the reference comparison
in Result for the default GPU and local WARP. Check stage 2's local triples
remain 0, 0, 0 and distinguish WARP's exact oracles from its known reference
differences. Stop and report any WARP limit failure. Add GitHub's separate
numbers from the glass workflow when available after the person pushes.

### Existing files and approximate lines touched

| File | Lines | Change |
|---|---:|---|
| `crates/gpui_renderer_d3d11/build.rs` | 4–5 | Module count, name, source match and rebuild trigger |
| `crates/gpui_renderer_d3d11/src/directx_renderer.rs` | 5–9 | Pipeline field and initialization, shader enum and two bytecode entries |
| `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs` | 5–8 | Fork module declaration, optional scratch pair and initialization, per-pane blur call |
| `glass/screenshot-tests/src/scenes.rs` | 1 | Register the blur tests |
| `glass/screenshot-tests/src/screenshot.rs` | 40–65 | Blur capture helper and separate reference rule |
| `glass/screenshot-tests/README.md` | 4–8 | Document the blurred reference limit and update command |

The first two are the only upstream GPUI files. Record the exact existing
file changes under `crates/` in Result. Zero lines in `render`, `copy_backdrop`,
`draw_backdrop` or `glass_backdrop.hlsl`. New files are the renderer's
`src/directx_renderer/glass_backdrop/blur.rs` and `src/glass_blur.hlsl`,
the scene test file and `glass/screenshot-tests/references/blur_paragraph.png`.

## Plan review
**GO**, with the three points under "While building". They are part of the plan
now and need no new one.

I built the plan in a temporary copy of the repository and ran it on this PC's
graphics card and on WARP. All tests passed on both: the existing ones of the
two crates, the six planned ones and four small renderer tests of mine. I did
not make the saved reference, and did not run clippy, the format check, the
workspace tests or GitHub. Nothing in this repository changed except this
section.

| | Graphics card | WARP |
|---|---|---|
| The four Gaussian tests, largest difference inside / outside | 1 / 0 | 1 / 0 |
| `blur_flat` at 3 and 20, `blur_zero` | 0, 0, 0 | 0, 0, 0 |
| Exact oracles of stage 2 | 0, 0, 0 | 0, 0, 0 |
| Debug layer, with blurred and sharp panes in `safety.rs` | 0 messages | 0 messages |

My scenes follow the plan's table, but the exact shapes are mine. Yours can
measure a little differently.

### The seven questions

**1. Premultiplied alpha: right.** The proof is the blend state (lines
1707–1712): colour is stored times alpha. The swap chain line only says how
Windows shows the result. ClearType text is the one exception, as it does not
write alpha, but GPUI only uses it in opaque windows. I also blurred the edge of
a translucent red over a transparent window: red equalled alpha in every pixel,
from 128 down to 0, with no darker rim.

**2. The blur reads exactly as far as `blur_reach` says: yes.** The renderer
calls that function, and the loop includes the last pixel. The radii 62, 18 and
120 are right. The copy grows by the same number, so with zero extra reach every
read of a visible pixel lands in the copy, or repeats the window's edge. That
the *test* notices a shorter reach is not certain: see point 2.

**3. Reads are clamped to the valid part: yes,** in both passes and to
`Captured::size`. **No test in this task can notice the opposite.** With one pane
the texture is exactly as large as the valid part. Task 3.4 covers it. See "For
task 3.4".

**4. Nothing left bound, everything restored: yes.** Each texture is unbound
before it changes role, also between two panes of one batch. The plan saves the
real viewport, with this batch's fixed depth, and restores on an error too. After
a frame I found the window's target and depth buffer bound and slot 0 empty. A
solid rectangle painted on the glass was exactly right.

**5. Strength 0 allocates nothing: yes,** neither textures nor pipeline. But no
planned test proves it: see point 1.

**6. `copy_backdrop`, `draw_backdrop` and `glass_backdrop.hlsl` stay unchanged:
yes.** They needed no change in my copy.

**7. No line in `render`: yes.** GPUI's files took 5 changed lines in `build.rs`
(4 added, 1 of them replacing the old count) and 5 added in
`directx_renderer.rs`.

### Deliberate mistakes

I made each of these on the graphics card. "Planned tests" are the six in the
plan.

| Mistake | Planned tests that fail |
|---|---|
| Weights not divided by their sum | All except `blur_zero` |
| σ 10% too large | The four Gaussian tests: 3 to 12 levels |
| Second step left out | The four Gaussian tests: 100 levels or more |
| Depth range not restored | The four Gaussian tests: the glass disappears |
| Reach of 2.5 deviations | Window edge (5) and strongest (3). **Not** paragraph and rectangles (1) |
| Strength 0 not skipped | **None** |
| Clamped to the texture | None. Task 3.4 |
| Depth buffer not restored, or alpha always 1 | None. Task 3.3 |

### While building

1. **Test that strength 0 allocates nothing.** `blur_zero` cannot: a blur with
   strength 0 gives the same picture, only slower. No later task covers it
   either. Add one small renderer test beside the blur: after a frame with only
   a strength of 0 there are no blur textures and no blur pipeline, after a
   frame with a strength there are both. In my copy it failed when 0 was not
   skipped.
2. **Make a reach of 2.5 deviations a fourth deliberate mistake,** and name the
   failing test in "Result". It only shows with the strongest contrast. Use
   black next to white in `blur_at_window_edge` and `blur_strongest`, with a
   large area of each. If neither fails, change the scene, not the limit.
3. **σ 10% too large gave only 3 levels in `blur_paragraph`,** one above the
   limit. Do not count on that test alone for this mistake.

### For task 3.4

To notice reads past a pane's own part, the small pane must lie against the
**right or bottom** edge of the window, after a larger pane. Anywhere else the
reads never pass the valid part. In my copy such a pane was off by 178 levels
when clamped to the texture, and by 0 as planned. Task 3.4 does not say this yet.
I was asked not to change other files, so the architect must add it before that
task is planned.

## Result
### What changed

Windows now blurs the sharp copy at full resolution. The horizontal pass
writes premultiplied RGBA to a half-float texture. The vertical pass writes
the final BGRA8 image. Both use the inclusive radius from `blur_reach`,
clamp to the current copy and normalize the weights. The two targets live
in `Scratch`. The pipeline and targets are created on the first nonzero blur.
Each pane restores the window target, depth buffer and active viewport,
including its fixed depth, before returning either success or an error.

The screenshot tests reuse the stage 3.1 Gaussian and exact comparisons.
The [paragraph reference](../../screenshot-tests/references/blur_paragraph.png)
check allows up to 4 levels per channel with no outliers.
The existing references and limits are unchanged.

### Tests first and clean rerun

I ran these from the root in Developer PowerShell on Windows. The driver
log showed NVIDIA GeForce RTX 5090 and Direct3D 11.1.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast scenes::blur::
cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture zero_blur_allocates_no_blur_resources
```

With the sharp renderer, four scenes failed against the Gaussian. The flat
and zero tests passed. The new allocation test first failed to compile
because `Scratch.blur` and `blur_pipeline` did not exist. After implementation
it passed for a zero frame followed by a nonzero frame.

The first run with the blur passed all the pixel comparisons. Only
`blur_paragraph` failed, for the missing PNG. I ran the following once.
The test failed as expected after writing the reference. I inspected the
PNG and saw an even blur inside the pane and sharp text outside. With
updates off, all six tests passed.

```powershell
try {
    $env:GLASS_UPDATE_REFERENCES = "1"
    cargo nextest run --locked -p glass-screenshot-tests --no-capture -- --exact scenes::blur::blur_paragraph
} finally {
    Remove-Item Env:GLASS_UPDATE_REFERENCES
}
```

### Maximum RGBA channel differences

Pairs give inside / outside against the independent CPU Gaussian. The
flat and zero rows give the maximum over the entire image. All three
exact comparisons had zero changed pixels on both devices.

| Scene | Before blur, RTX 5090 | Final RTX 5090 | Local WARP |
|---|---:|---:|---:|
| `blur_paragraph` | 206 / 0 | 1 / 0 | 1 / 0 |
| `blur_rectangles` | 109 / 0 | 1 / 0 | 1 / 0 |
| `blur_at_window_edge` | 182 / 0 | 1 / 0 | 1 / 0 |
| `blur_strongest` | 190 / 0 | 2 / 0 | 2 / 0 |
| `blur_flat` at 3 | 0 | 0 | 0 |
| `blur_flat` at 20 | 0 | 0 | 0 |
| `blur_zero` | 0 | 0 | 0 |

At σ 40 the high-contrast blocks reached the full two-level allowance.
The saved paragraph PNG matched the RTX exactly. WARP differed by at most
1 level across 14,617 changed pixels.

### Deliberate mistakes on the RTX 5090

I reran the six-scene command above for each change, undoing it before
the next. The four numeric columns are the inside maxima. Outside stayed
at 0 throughout. Bold values exceeded 2 and failed.

| Temporary change | Paragraph | Rectangles | Window edge | Strongest | Failed tests |
|---|---:|---:|---:|---:|---:|
| Return the unnormalized sum | **46** | **231** | **253** | **253** | 5 |
| Multiply shader σ by 1.1 | **3** | **7** | **9** | **10** | 4 |
| Skip the vertical draw and return the horizontal result | **117** | **100** | **119** | **125** | 4 |
| Shorten the sample radius to ceil(2.5σ) | 1 | 1 | **3** | **6** | 2 |

The fifth failure without normalization was `blur_flat` at 3, with a
maximum of 201. The test stopped before 20. Both black-and-white scenes
caught the shorter radius. I also disabled the zero early return and
reran the allocation test. It failed because the zero frame allocated
blur targets. I restored the early return and verified all five changes
were gone before the final checks.

### Local WARP

I copied the finished renderer to `target/glass-warp-32/renderer`, reused
the temporary workspace manifest from 3.1 and pointed Cargo's `paths`
override at the new copy. `git diff --no-index` showed only the one-line
adapter filter in the copy's `directx_devices.rs`.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo test --locked --offline --config target/glass-warp-32/warp.toml -p glass-screenshot-tests -- --nocapture --test-threads=1
```

All 45 tests passed. Cargo warned about a duplicate package but compiled
the renderer under `target/glass-warp-32`. The log confirmed Microsoft Basic
Render Driver and Direct3D 11.1. All 16 stage 2 exact oracles measured
0, 0, 0 on both devices. All nine earlier reference comparisons measured
0, 0, 0 on the RTX. WARP matched the 3.1 results. The shifted reference
differed by 1 level on 306 pixels, the paragraph pair by 1 on 6,318 each,
and the rectangles pair by 1 on 100 each. The other four were exact.

### Final checks

| Command | Result |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 57 passed, 0 skipped. The existing debug-layer test reported 0 messages in both frames. |
| `cargo fmt --all --check` | Passed |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 860 passed, 3 skipped |
| `git diff --check` | Passed |

Cargo still warns about the unused `workspace.package.publish` field.
I tested Windows only and skipped GitHub as requested. Its numbers are
pending. The debug-layer scene still uses sharp panes. Task 3.3 covers
blurred panes there. The smaller pane after a larger one at the right or
bottom window edge remains for task 3.4.

### Every changed line in existing files under `crates/`

The two upstream files have 9 additions and 1 deletion. The other
existing file belongs to the fork. Three test helpers gained sibling
visibility so the allocation test can share the offscreen setup.
`render`, `copy_backdrop`, `draw_backdrop` and `glass_backdrop.hlsl`
are unchanged.

<details>
<summary>Complete output of <code>git diff --unified=0 -- crates</code></summary>

```diff
diff --git a/crates/gpui_renderer_d3d11/build.rs b/crates/gpui_renderer_d3d11/build.rs
index 10deaebf..547434f5 100644
--- a/crates/gpui_renderer_d3d11/build.rs
+++ b/crates/gpui_renderer_d3d11/build.rs
@@ -8 +8 @@ use std::{
-const SHADER_MODULES: [&str; 9] = [
+const SHADER_MODULES: [&str; 10] = [
@@ -17,0 +18 @@ const SHADER_MODULES: [&str; 9] = [
+    "glass_blur",
@@ -36,0 +38 @@ fn main() {
+    println!("cargo:rerun-if-changed=src/glass_blur.hlsl");
@@ -114,0 +117 @@ mod shader_compilation {
+                "glass_blur" => "glass_blur.hlsl",
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer.rs b/crates/gpui_renderer_d3d11/src/directx_renderer.rs
index 64e3bea5..c4585bd1 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer.rs
@@ -151,0 +152 @@ struct DirectXRenderPipelines {
+    blur_pipeline: Option<PipelineState<glass_backdrop::blur::Instance>>,
@@ -1154,0 +1156 @@ impl DirectXRenderPipelines {
+            blur_pipeline: None,
@@ -1924,0 +1927 @@ pub(crate) mod shader_resources {
+        GlassBlur,
@@ -1954,0 +1958,2 @@ pub(crate) mod shader_resources {
+            (ShaderModule::GlassBlur, ShaderStage::Vertex) => compiled_shader!("glass_blur_vs"),
+            (ShaderModule::GlassBlur, ShaderStage::Fragment) => compiled_shader!("glass_blur_ps"),
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
index 5bfac7e6..e6ffd4f9 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
@@ -0,0 +1,2 @@
+pub(super) mod blur;
+
@@ -19 +21 @@ use super::{
-/// One allocation per renderer, reused until the next frame without backdrops or a resize.
+/// The sharp copy and optional blur targets grow and drop together.
@@ -20,0 +23 @@ pub(super) struct Scratch {
+    blur: Option<blur::Targets>,
@@ -52,0 +56 @@ impl Scratch {
+            blur: None,
@@ -206,0 +211 @@ impl D3D11Renderer {
+                let copy = self.blur_backdrop(copy, backdrop.blur)?;
@@ -260 +265 @@ mod tests {
-    fn scene(backdrop_size: Option<(f32, f32)>) -> Scene {
+    pub(super) fn scene(backdrop_size: Option<(f32, f32)>) -> Scene {
@@ -294 +299 @@ mod tests {
-    fn scratch(renderer: &D3D11Renderer) -> Option<&Scratch> {
+    pub(super) fn scratch(renderer: &D3D11Renderer) -> Option<&Scratch> {
@@ -303 +308 @@ mod tests {
-    fn offscreen_renderer() -> Result<D3D11Renderer> {
+    pub(super) fn offscreen_renderer() -> Result<D3D11Renderer> {
```

</details>

## Review
**GO.** One box stays open: the GitHub run, with its WARP numbers in "Result".

I read the whole diff and ran every check myself on this PC, in a temporary
copy of the repository, now deleted. The deliberate mistakes were made there
too. I changed nothing but this section. The person has looked at
`blur_paragraph.png`.

### The questions

**1. Do the stage 2 tests still measure 0, 0 and 0? Yes.** All 16 exact oracles
and all nine saved references do, on the graphics card. On WARP the oracles are
0, 0, 0 as well, and the references give the same numbers as in task 3.1.

**2. Was anything added to `render`? No.** `copy_backdrop`, `draw_backdrop` and
`glass_backdrop.hlsl` are unchanged too. `draw_backdrops` gained one line, the
call to the blur.

**3. Does "Result" list every changed line in GPUI's existing files? Yes.** The
diff in "Result" is identical to `git diff --unified=0 -- crates`. GPUI's own
files have 9 lines added and 1 removed: 4 and 1 in `build.rs`, 5 and 0 in
`directx_renderer.rs`.

**4. Did anything change that the task did not ask for? No.** The old
references, `CHANNEL_LIMIT`, `PIXEL_LIMIT` and `Cargo.lock` are as they were. The
task, the plan and the plan review were not edited, apart from ticked boxes.
Three helpers in the renderer's tests became visible to the new allocation test,
and the doc comment of `Scratch` changed. Both belong to this fork and follow
from the task.

The code does what the plan says. The three points of the plan review are done:
the allocation test, the fourth mistake, and strong contrast in the two scenes
that need it.

### Checks

| Check | Result |
|---|---|
| The two crates, `--no-capture` | 57 passed. Debug layer active, 0 messages |
| Workspace, without `test_keyboard_mapper` | 860 passed, 3 skipped |
| `cargo fmt --all --check` | Passed |
| Clippy for the two crates | Passed |
| The two crates on WARP on this PC | 57 passed |
| Screenshot tests with the shaders compiled as for a release (`/O3`) | 45 passed on both devices, with the same blur numbers |

| Largest difference, inside / outside | Graphics card | WARP |
|---|---|---|
| `blur_paragraph`, `blur_rectangles`, `blur_at_window_edge` | 1 / 0 | 1 / 0 |
| `blur_strongest` | 2 / 0 | 2 / 0 |
| `blur_flat` at 3 and 20, `blur_zero` | 0 | 0 |
| Saved reference `blur_paragraph` | 0 | 1 |

### Deliberate mistakes

The numbers are the largest difference inside the glass. Above 2 fails. The first
four rows are the same as in "Result".

| Mistake | Paragraph | Rectangles | Window edge | Strongest | Also fails |
|---|---:|---:|---:|---:|---|
| Weights not divided by their sum | 46 | 231 | 253 | 253 | `blur_flat` |
| Strength 10% too large | 3 | 7 | 9 | 10 | |
| Second step left out | 117 | 100 | 119 | 125 | |
| Reach of 2.5 deviations | 1 | 1 | 3 | 6 | |
| Both steps sideways | 110 | 100 | 119 | 125 | |
| Depth range not restored | 206 | 109 | 182 | 190 | |
| No blur at all, as before step 2 | 206 | 109 | 182 | 190 | Allocation test |
| Strength 0 not skipped | 1 | 1 | 1 | 2 | Allocation test |

I also changed one pixel of the saved reference. 4 levels passed and 5 failed,
so the new limit has no exceptions.

### `blur_strongest` is exactly on the limit

That is no fault, and I expect GitHub to pass. I calculated both Gaussians
exactly for this scene. Stopping at 3 deviations instead of 5 differs by at most
1.28 levels. Rounding to whole levels makes that 2 in some pixels. For a 3, a
device would have to be about 0.7 of a level wrong by itself. If it does happen,
stop and report the numbers, as the stage `README.md` says.

It does leave task 3.6 little room: smaller copies may differ by 4 here, and
reading only 3 deviations already uses 2 of those.

### Not checked

GitHub, and systems other than Windows. Left for later tasks, as planned:
translucent pictures, blurred panes in the debug-layer test and the depth buffer
(task 3.3), and a small pane after a larger one (task 3.4). For that last one the
architect must still add to task 3.4 that the small pane lies against the right
or bottom edge of the window.
