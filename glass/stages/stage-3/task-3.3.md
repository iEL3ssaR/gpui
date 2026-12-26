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
- [x] Every new test shows that it can fail, as the stage `README.md` asks.
- [x] Each of these mistakes makes at least one test fail. "Result" names it.
      Undo each one.
  - the target, the depth buffer or the depth range is not restored;
  - a texture stays bound as input while it is drawn into.
- [x] The debug-layer test ran with the debug layer on this PC, with 0 messages.
- [x] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes. The tests of stage 2 still measure 0, 0 and 0.
- [ ] The largest difference in each blur test is in "Result", for this PC, for
      WARP on this PC and for GitHub.
- [x] `cargo fmt --all --check`, and clippy for `gpui_renderer_d3d11` and
      `glass-screenshot-tests`.
- [x] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [x] "Result" lists every changed line in GPUI's existing files. I expect none.

---

## Plan

### Bindings in task 3.2

I traced `pre_draw`, `render`, `set_viewport_depth_range` and
`PipelineState::draw_range_with_texture` in `directx_renderer.rs`, then
`copy_backdrop`, `draw_backdrops` and `draw_backdrop` in `glass_backdrop.rs`
and `blur_backdrop` in `glass_backdrop/blur.rs`.

- W is the window or offscreen BGRA8 UNORM target. D is its D32_FLOAT depth
  view. S is the sharp BGRA8 scratch copy. H and V are the horizontal
  RGBA16_FLOAT and vertical BGRA8 UNORM targets.
- Both viewports start at (0, 0). Window means `resources.viewport` dimensions.
  Copy means `Captured.size`, the clipped, outward-rounded read rectangle,
  even when the allocation is larger. Depth endpoints below are inclusive.
- `d = quad_depth(quad_cursor, quad_depth_scale(scene.quads.len()))` from
  `gpui/src/scene.rs`. Only ordinary quad batches advance the cursor.
  The input column gives the texture in **both** VS and PS slot `t0`.
  The shaders use `t1` for the draw's instance buffer. Glass uses `Load`
  with a null sampler. The textured draw helper clears both `t0` slots.

| Step | Texture input | Written texture | Bound RTV | Bound DSV | Viewport | MinDepth, MaxDepth |
|---|---|---|---|---|---|---|
| `pre_draw` and first opaque range up to the first pane | None | W, depth cleared to 0 then written by opaque quads | W | D | Window | 0, 1 |
| Enter backdrop batch, `CopySubresourceRegion` | None, W is the copy source | S at (0, 0), no RTV for S | W | D | Window | d, d |
| Save active viewport, clear both inputs, set copy viewport | None | None | W | D | Copy | 0, 1 |
| Bind H, draw instance 0 sideways | S then clear | H | H | None | Copy | 0, 1 |
| Replace H with V before reading H, draw instance 1 vertically | H then clear | V | V | None | Copy | 0, 1 |
| Replace V with window views, restore saved viewport before propagating the draw result | None | None | W | D | Window | d, d |
| `draw_backdrop` for this pane | V then clear, or S then clear at σ 0 | W | W | D | Window | d, d |
| Next pane in this batch, if any | None, copy W again | S | W | D | Window | d, d |
| After the last pane, nonempty `opaque_quad_range` | None | W and D | W | D | Window | 0, 1 |
| Next ordinary quad batch | None | W | W | D | Window | 0, 1 |
| Next non-quad batch instead | Its own input, e.g. glyph atlas then clear for text, none for another copy | W for text, S for a copy | W | D | Window | d, d recomputed at that cursor |

At σ 0 the copy goes straight to the pane draw. Otherwise the saved viewport
comes from `RSGetViewports`. Restoring the cached 0–1 range would put the
pane vertex shader's z = 0 against a `GREATER` test. Only opaque quads write
depth. At frame end `DiscardView` can discard depth contents while D stays bound.

### Drawing order

Add five cases in `glass/screenshot-tests/src/scenes/blur.rs`. Use a 320 × 192
black page at 1x, a white stripe at x = 88..104, y = 48..144 and glass at
x = 64..256, y = 32..160. Call `paint_blurred_backdrop` with σ 6 and zero
extra reach. The stripe makes a missing blur visible even without the item.

For each later item use `screenshot_against_oracle` with no reference.
The actual capture is **page, glass, item**, in that order. In the same window
use `OracleViews::capture` for **G** (page and glass only), **B** (page alone)
and **P** (page and item only). Page always includes the stripe. Build the
exact expected image from P outside the pane and G inside, putting P back
only on the item pixels below. Require zero changed pixels over the whole
image. Also compare G to B with the independent Gaussian of B inserted in
the pane via `compare_blur` (maximum 2 inside, 0 outside).

| Test | Item in actual and P | Exact comparison and failure control |
|---|---|---|
| Solid on glass | White 48 × 48 rectangle at (152, 72). Immediately before it, after the pane, paint a translucent red inset fully covered by white. Omit both from G and B. | The entire rectangle must equal P. With D detached, the ordinary inset can paint over the white drawn in the opaque pass. Check for a ghost outside the rectangle. |
| Text on glass | White “HHH” at 48 px in the bundled IBM Plex Sans on the flat black part, clear of the stripe and edges. | Use the nonempty set of pixels where P differs from B, including antialiasing. Assert the ink is inside the pane and G equals B underneath it before using P there. Compare every gap between strokes to G. |
| Later rectangle in reach | White x = 257..274, y = 48..144, one pixel clear of the pane and within the 18 px reach. | All pane pixels must equal G. The rectangle itself must remain visible outside. |
| Same layer | White 48 × 48 rectangle at (152, 72). Wrap the pane and rectangle in **one** `Window::paint_layer` callback, retaining the wrapper when omitting either. | Compare the solid area to P and every other pane pixel to G. Without the layer split the quad can sort ahead of the pane. |
| Earlier rectangle in reach | Reverse the reach case. Capture page, rectangle, glass as actual, P as the complete pre-glass input and B as the omission control. No later paint. | Use `screenshot_blur` with P outside and the Gaussian of P inside. Require 0 outside and at most 2 inside. Omitting the rectangle from the copy must lose the bright band inside the pane. |

For **each** row compute two CPU crops with `oracle::gaussian` on the full
no-glass inputs. For later items B is right and P deliberately wrong. For
the earlier item P is right and B wrong. Count only compared glass pixels
outside the item, translating crop coordinates back to the window. Assert
and print at least 100 pixels with maximum absolute RGBA channel difference
of at least 40. Adjust geometry or ink coverage if necessary, keeping the
limits fixed. To isolate ghosts, temporarily duplicate the later mark before
the glass in the actual capture alone, keeping the foreground item in place.
For the earlier rectangle, move it after the glass instead. Confirm failures
in the exposed pane pixels and undo each change.

### D3D11 tests

In `glass_backdrop/safety.rs::setup` keep the red quad on black and five
offset panes. Give panes 1, 3 and 5 σ 1 and leave 2 and 4 sharp. Set reach
to 4 plus `blur_reach` before insertion. The first two read areas remain
disjoint and the last draw uses V. Run both existing tests for two frames.

- **`backdrop_debug_layer`** captures the flushed info queue per frame.
  Require the active debug layer locally and verify zero total messages in
  each frame. Deliberately bind H as PS input just before setting H as RTV,
  after the explicit clears. Require a hazard message and test failure.
  Simply removing one redundant clear may leave the other protection intact.
- **`backdrop_shader_inputs`** captures context state immediately after each
  render. Compare underlying `IUnknown` identities for S, H and V against
  every SRV slot on all six stages. Keep the VS/PS slot 0 checks. Inspect
  all RTV slots and the DSV with `OMGetRenderTargets`. Require precisely W
  in slot 0 and D, both present and matching the renderer's views. Check
  the single 64 × 48 viewport and final fixed depth (1, 1 for one quad).
  Bind V in a spare shader slot after the final draw to prove the scan fails
  even with both `t0` slots clear.
- **`backdrop_texture_lifetime`** in `glass_backdrop.rs` keeps the sharp
  sequence and repeats it blurred with the same red edge, black clear,
  +4 px shift and σ 1 (total reach 7 px). Capture resource identities after
  each frame. Require all three to persist for identical and smaller panes
  and all three to change on growth, holding the first identities through
  comparison. Release test references. Check that the scratch allocation
  holds both targets before removing all panes, resizing or replacing the
  device. Require scratch to be absent after each event and all three
  textures to return on the next blurred frame. Read back the rebuilt
  edge after `mark_drawable`, checking red, intermediate and black pixels.
  Force fresh blur targets on every frame to break reuse.
- **Translucency** uses `new_offscreen`, `render` with transparent black
  and `read_render_target` for each pair, with and without a full-window
  zero-offset pane at σ 3. Readback swaps B and R and preserves premultiplied
  values. For flat half-transparent red, verify the baseline has nonzero,
  nonopaque alpha and require exact RGBA equality everywhere. Force alpha
  to 1 in the blur to break it. For the same red on the left half and transparency
  on the right, verify the sharp step first. Require every blurred row to
  fall monotonically from the original alpha to zero, with intermediate
  values on both sides, R = A and G = B = 0 throughout. Bypassing the blur
  must fail the transition check. Multiplying RGB by alpha again must fail
  the colour check. Print the flat and edge channel errors.

Independently restore D alone, restore W alone, and restore both views with
the cached viewport instead of the saved one. Check the binding test and
pixel tests for each. Run all deliberate faults one at a time, name the
actual failing tests in Result, undo each fault and rerun clean.

### Files and verification

I expect **zero upstream GPUI changes**. Besides the screenshot and renderer
test files above, add a `#[cfg(test)]` helper in the fork's
`glass_backdrop/blur.rs` to obtain the two private targets' resource
identities for the sibling tests. No production changes planned. If a real
renderer failure appears, reproduce it first, fix only that fault and list
every changed line under `crates/` in Result. Leave references and limits alone.

Run all commands under “Done when” from Developer PowerShell, including
`cargo clippy --locked -p CRATE --all-targets -- -D warnings` for each
crate, plus `git diff --check`. Keep reference updates off.

For local WARP copy the finished renderer crate to
`target/glass-warp-33/renderer`. Reuse the temporary workspace manifest from
`target/glass-warp-32` and point the new `warp.toml` Cargo `paths` override
at `C:/dev/personal/gpui/target/glass-warp-33/renderer`. Only in the copy,
filter `directx_devices.rs::get_adapter` to Microsoft Basic Render Driver.
Verify that sole difference with `git diff --no-index`. Test the copied
renderer directly so its own unit tests also use WARP. Seed the temporary
workspace lock from the root lock and resolve it offline there.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo test --locked --offline --config target/glass-warp-33/warp.toml -p glass-screenshot-tests -- --nocapture --test-threads=1
cargo test --offline --manifest-path target/glass-warp-33/Cargo.toml -p gpui_renderer_d3d11 -- --nocapture --test-threads=1
```

Confirm the copy's build path, driver name and feature level in the log.
Print `gpu_specs()` in the offscreen test for independent adapter confirmation.
Record per-test maxima, sensitivity counts, debug messages and stage 2
exact triples (0, 0, 0) separately from PNG differences on the default GPU
and local WARP. Stop and report any WARP limit failure. Add GitHub's own
figures from the glass workflow when available after the person pushes.

## Plan review
**GO**, with the three points under "While building". They are part of the plan
now and need no new one.

I built the planned tests in a temporary copy of the repository and ran them on
this PC's graphics card and on WARP. All passed on both, and so did the existing
tests of the two crates. The renderer needed no change. I did not run clippy,
the format check, the workspace tests or GitHub. The scenes follow the plan, but
the code is mine, so your numbers can differ a little. Nothing in this repository
changed except this section.

### The five questions

**1. The table matches the code: yes.** I checked every row against `pre_draw`,
`render`, `draw_backdrops`, `blur_backdrop` and `draw_range_with_texture`. After
a frame I found the window's target and depth buffer bound, one 64 × 48 viewport
with depth 1 to 1, and none of S, H and V bound anywhere. One thing is left out
and does no harm: other batches can come between the first two rows.

**2. Every "nothing later" test can fail: yes.** The wrong picture must differ by
at least 40 levels on at least 100 pixels:

| Test | Pixels of 40 or more, card / WARP | Largest | Item also painted before the glass |
|---|---:|---:|---|
| Solid on glass | 1088 / 1088 | 119 | Fails by 119 |
| Text on glass | 1847 / 1848 | 95 | Fails by 95 |
| Later rectangle in reach | 464 / 464 | 102 | Fails by 102 |
| Same layer | 1088 / 1088 | 119 | Fails by 119 |
| Earlier rectangle in reach | 464 / 464 | 102 | Fails by 102, painted after the glass instead |

The right pictures differed by 0 in the first four, and by 1 inside and 0 outside
in the last. No sizes need adjusting. I put the text at x = 130, clear of the
stripe's blur, which ends at x = 122.

**3. The captures hold only what is painted before the pane: yes.** B goes into
the Gaussian for the four later items, and P for the earlier rectangle. P is used
for a later item only as the deliberately wrong picture, and for the pixels
outside the glass or on the item itself. The red inset is in neither G nor B.

**4. The translucent edge catches straight alpha and darkening: yes.** Red
equalled alpha in every pixel, from 127 down to 0 on the card and from 128 on
WARP. So compare with the sharp picture, as planned, and not with a fixed 128.
Mistakes I made in the shader:

| Mistake | Flat colour | Edge |
|---|---|---|
| Colour times alpha once more | Fails | Fails |
| Averaged as straight alpha, and left straight | Fails | Fails |
| Averaged as straight alpha, then multiplied again (the dark rim) | **Passes** | Fails |
| Alpha always 1 | Fails | Fails |
| No blur | Passes | Fails |

**5. Both deliberate mistakes are caught: yes.**

| Mistake | Tests that fail |
|---|---|
| Target not restored | `backdrop_shader_inputs`, `backdrop_debug_layer`, and nearly every blur picture |
| Depth buffer not restored | `backdrop_shader_inputs` and solid on glass (128 levels). **No other picture** |
| Depth range not restored | `backdrop_shader_inputs`, and nearly every blur picture |
| H bound as input while it is drawn into | **Only** `backdrop_debug_layer`, 6 messages |

The red inset is what makes solid on glass notice the depth buffer. Keep it.

### While building

1. **Add the dark rim as a deliberate mistake:** divide each pixel by its alpha,
   average, then multiply by the averaged alpha. The planned mistake, colour times
   alpha once more, also breaks the flat colour. It does not show that the edge
   test adds anything. This one does.
2. **Also break the real drawing order,** not only the test's own scene. Painting
   the item twice shows that the comparison works, but not that it guards GPUI's
   code. Make these three mistakes one at a time, undo each, and name the failing
   tests in "Result":

   | Mistake | New tests that failed for me |
   |---|---|
   | `opaque_quad_range` returns all quads at the start (trap 1) | Solid, later rectangle in reach, same layer |
   | `order_bounds` ignores the reach (trap 2) | Later rectangle in reach |
   | `splits_layer` leaves out backdrops (trap 8) | Same layer |

   The last two are in `crates/gpui/src/scene/glass_backdrop.rs`. None of the
   three makes the text test fail. For text, painting it twice is enough.
3. **Say in "Result" that only the debug layer catches an input left bound during
   a draw.** Direct3D unbinds it by itself, so the picture stays right and nothing
   is bound after the frame. Without a debug layer nothing would notice. For the
   same reason, note whether GitHub's log says `D3D11 debug layer active`.

   Clearing the inputs is safer than the plan says. I removed **both** clears and
   still got 0 messages, because the order S, H, V never draws into the texture
   that was read last. Only the check of slot 0 failed. So bind H on purpose, as
   planned.

### Checked as well

- Making new blur textures for every pane fails only the new lifetime test.
- Leaving the blur's reach out of the copy fails the earlier rectangle by 102.
- The WARP command for the renderer's own tests works, with the lock file copied
  from the root. Those tests start no logger, so the driver's name is not in their
  output. The planned `gpu_specs()` line is the only proof there.

## Result

### What changed

I found no renderer fault. All implementation changes are tests or test-only
helpers. The five drawing-order tests live in
`glass/screenshot-tests/src/scenes/blur/order.rs`, registered from `blur.rs`.
They compare same-device captures, including the actual ink mask for text.
Only the deliberately wrong Gaussian sees a later item. For the earlier
neighbor the correct input includes the rectangle. No reference images,
limits, production shaders or production renderer code changed.

The D3D11 tests now alternate blurred and sharp panes, inspect all shader
resource and render target slots, verify the depth view and viewport, and
track the three texture identities through reuse and replacement. Two new
readback tests clear to transparent and check a flat red field and a red
edge separately. I used `rgba(0xff000080)` and read the actual alpha from
the sharp frame. It was 128 on both devices.

### Maximum channel differences

Pairs give inside / outside against the independent CPU Gaussian. The
four later-item rows give the exact whole-image error, followed by the
Gaussian check on the glass without the item. On both devices these four
exact comparisons, both flat strengths and zero blur had zero changed pixels.

| Test | RTX 5090 | Local WARP |
|---|---:|---:|
| `blur_at_window_edge` | 1 / 0 | 1 / 0 |
| `blur_paragraph` | 1 / 0 | 1 / 0 |
| `blur_rectangles` | 1 / 0 | 1 / 0 |
| `blur_strongest` | 2 / 0 | 2 / 0 |
| `blur_flat` at 3 and 20 | 0 each | 0 each |
| `blur_zero` | 0 | 0 |
| `blur_under_solid` | 0, then 1 / 0 | 0, then 1 / 0 |
| `blur_under_text` | 0, then 1 / 0 | 0, then 1 / 0 |
| `blur_before_neighbor` | 0, then 1 / 0 | 0, then 1 / 0 |
| `blur_in_layer` | 0, then 1 / 0 | 0, then 1 / 0 |
| `blur_after_neighbor` | 1 / 0 | 1 / 0 |
| `blur_translucent_flat`, RGBA against sharp | 0 | 0 |
| `blur_translucent_edge`, red against alpha | 0 | 0 |
| Saved `blur_paragraph` PNG | 0 | 1 on 14,617 pixels |

Alpha decreased monotonically to zero with intermediate values on both
sides of the edge. All 16 stage 2 exact comparisons measured **0, 0, 0**
on both devices. All nine earlier PNG checks were exact on the RTX.
WARP differed by one level on 306 pixels in the shifted reference, 6,318
in each paragraph comparison and 100 in each rectangles comparison.
The other four were exact.

### Deliberate failures on the RTX 5090

I first ran the first two commands on the unchanged renderer. All five
drawing-order tests and seven renderer tests passed. I then used the
filters below for the deliberate mistakes. Each of the 15 experiments
exited 100 with test failures. I restored the source after each experiment
and ran the clean checks below.

```powershell
cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast scenes::blur::order::
cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture --no-fail-fast glass_backdrop
cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture --no-fail-fast glass_backdrop scenes::blur::
cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture --no-fail-fast backdrop_shader_inputs
cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture --no-fail-fast backdrop_texture_lifetime
cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture --no-fail-fast blur_translucent_
```

**Drawing order.** For the scene experiment I duplicated the later item
behind the glass in the actual frame, leaving it on top too. For the earlier
neighbor I moved it after the glass. All five failed. The CPU controls count
only exposed glass pixels with a difference of at least 40 in one channel.
The minimum required count is 100.

| Test | CPU count, RTX / WARP | CPU max, RTX / WARP | Wrong scene max, RTX |
|---|---:|---:|---:|
| `blur_under_solid` | 1088 / 1088 | 119 / 119 | 119 |
| `blur_under_text` | 1847 / 1848 | 95 / 95 | 95 |
| `blur_before_neighbor` | 464 / 464 | 102 / 102 | 102 |
| `blur_in_layer` | 1088 / 1088 | 119 / 119 | 119 |
| `blur_after_neighbor` | 464 / 464 | 102 / 102 | 102 |

I also broke the actual ordering code with the test scenes restored.

| Temporary mistake | Failing tests out of five and maximum errors |
|---|---|
| Trap 1, return all quads from the initial `opaque_quad_range` | `blur_under_solid` 119, `blur_before_neighbor` 102, `blur_in_layer` 119 |
| Trap 2, ignore reach in `order_bounds` | `blur_before_neighbor` 102 |
| Trap 8, omit backdrops from `splits_layer` | `blur_in_layer` 183 |

**Direct3D state.** The first four experiments ran the 18 blur and
backdrop tests together. The last two ran the named test alone.

| Temporary mistake | Observed failures |
|---|---|
| Restore only the depth buffer | 13 failed, including `backdrop_shader_inputs`, `backdrop_debug_layer` and all five new order tests (183 levels) |
| Restore only the render target | Only `backdrop_shader_inputs` and `blur_under_solid`. The latter was the only picture to catch this. The red inset changed all 1,024 covered pixels by 128 levels. |
| Restore the cached depth range | 12 failed, including `backdrop_shader_inputs` (0–1 instead of 1–1) and all five new order tests (183 levels) |
| Bind H to PS slot 0 just before drawing into H | Only `backdrop_debug_layer` failed. Frame 0 had six messages, three pairs of IDs 9 and 7. |
| Leave V in PS slot 7 | `backdrop_shader_inputs` identified that slot in frame 0 |
| Allocate blur targets for every pane | `backdrop_texture_lifetime` saw both blur textures change on the second identical frame while the sharp texture stayed the same |

**Only the debug layer caught the input/output conflict.** Direct3D forced
the conflicting input to null. The pictures were correct and the frame ended
with clean bindings. Without the debug layer this mistake would go undetected.

**Transparency.** Values are maximum absolute RGBA differences from the
sharp capture for `blur_translucent_flat` and maximum absolute red minus
alpha for `blur_translucent_edge`.

| Temporary mistake | Flat | Edge |
|---|---:|---:|
| Divide each sample's RGB by nonzero alpha, average, multiply by averaged alpha (dark rim) | 0, passed | 31, failed |
| Average straight colours and leave them straight | 127, failed | 255, failed |
| Multiply premultiplied RGB by alpha again | 96, failed | 96, failed |
| Force output alpha to 1 | 127, failed | 255, failed |
| Bypass blur | 0, passed | 0, failed because the edge had no intermediate alpha |

The dark rim and the bypass each demonstrate what the edge test adds to
the flat colour check.

### Clean checks on Windows

I ran these from the root in Developer PowerShell, with reference updates
off. Both local adapters reported Direct3D 11.1. On **each** adapter the
debug layer was active and reported **0 messages in frame 0 and frame 1**.

| Command | Result |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 64 passed, 0 skipped |
| `cargo fmt --all --check` | Passed |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 867 passed, 3 skipped |
| `git diff --check` | Passed |

For WARP I copied the finished renderer to `target/glass-warp-33/renderer`,
reused the 3.2 temporary workspace manifest and seeded the temporary lock
from the repository lock. I pointed the new `warp.toml` paths override
at the copy. `git diff --no-index` confirmed that only the one-line
adapter filter in the copy's `directx_devices.rs` differed.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
$env:CARGO_TARGET_DIR = (Resolve-Path target).Path
cargo test --locked --offline --config target/glass-warp-33/warp.toml -p glass-screenshot-tests -- --nocapture --test-threads=1
cargo test --offline --manifest-path target/glass-warp-33/Cargo.toml -p gpui_renderer_d3d11 -- --nocapture --test-threads=1
```

All **50 screenshot tests** and **14 renderer tests** passed on WARP.
The screenshot log and the renderer test's `gpu_specs()` both named
Microsoft Basic Render Driver. Cargo warned about the duplicate renderer
and selected the copy. The temporary workspace reported unused dependencies.
The root manifest still warns about `workspace.package.publish`.

### GitHub screenshot results

The supplied GitHub log for 26 December 2026 shows **50 passed, 0 skipped**
in 14.051 seconds on Microsoft Basic Render Driver (WARP), Direct3D 11.1.
Nextest run ID `2c68332b-1eb7-4c7b-86ad-c67c08815739`.

```powershell
cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast
```

All screenshot measurements matched local WARP. Gaussian maxima are
inside / outside the pane. For the four later items the Gaussian checks
the glass alone and the exact comparison checks the full scene. The
last column counts exposed pixels that differed by at least 40 levels
in the deliberately wrong CPU picture and gives the largest difference.

| Test | Gaussian max | Exact max | Wrong order, pixels / max |
|---|---:|---:|---:|
| `blur_at_window_edge` | 1 / 0 | — | — |
| `blur_paragraph` | 1 / 0 | — | — |
| `blur_rectangles` | 1 / 0 | — | — |
| `blur_strongest` | 2 / 0 | — | — |
| `blur_flat` at 3 and 20 | — | 0 each | — |
| `blur_zero` | — | 0 | — |
| `blur_after_neighbor` | 1 / 0 | — | 464 / 102 |
| `blur_before_neighbor` | 1 / 0 | 0 | 464 / 102 |
| `blur_in_layer` | 1 / 0 | 0 | 1,088 / 119 |
| `blur_under_solid` | 1 / 0 | 0 | 1,088 / 119 |
| `blur_under_text` | 1 / 0 | 0 | 1,848 / 95 |

The saved `blur_paragraph` PNG differed by one level on 14,617 pixels.
All 16 stage 2 exact comparisons measured **0, 0, 0**. The earlier saved
references matched the local WARP counts above.

The supplied log covers only `glass-screenshot-tests`. The separate
`gpui_renderer_d3d11` log is still needed for the two translucent blur
maxima and to confirm whether the D3D11 debug layer was active on GitHub.

### Changed lines under `crates/`

Zero upstream GPUI lines changed. The three files below belong to the fork.
The helper in `blur.rs` is gated by `#[cfg(test)]`. The other changes are
inside the renderer's test modules.

<details>
<summary>Complete output of <code>git diff --unified=0 -- crates</code></summary>

```diff
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
index e6ffd4f9..77295c1c 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
@@ -265,0 +266,4 @@ mod tests {
+        scene_with_blur(backdrop_size, ScaledPixels(0.))
+    }
+
+    fn scene_with_blur(backdrop_size: Option<(f32, f32)>, blur: ScaledPixels) -> Scene {
@@ -287 +291 @@ mod tests {
-                    reach: ScaledPixels(4.),
+                    reach: ScaledPixels(4.) + gpui::blur_reach(blur),
@@ -289 +293 @@ mod tests {
-                blur: ScaledPixels(0.),
+                blur,
@@ -367,0 +372,16 @@ mod tests {
+        check_lifetime(ScaledPixels(0.))?;
+        check_lifetime(ScaledPixels(1.))
+    }
+
+    fn check_lifetime(blur: ScaledPixels) -> Result<()> {
+        let scene = |bounds| scene_with_blur(bounds, blur);
+        let textures = |renderer: &D3D11Renderer| -> Result<_> {
+            let scratch = scratch(renderer).unwrap();
+            assert_eq!(scratch.blur.is_some(), blur.0 > 0.);
+            let targets = scratch
+                .blur
+                .as_ref()
+                .map(blur::Targets::resources)
+                .transpose()?;
+            Ok((scratch.texture.clone(), targets))
+        };
@@ -376 +396 @@ mod tests {
-        let first = scratch(&renderer).unwrap().texture.clone();
+        let first = textures(&renderer)?;
@@ -378 +398 @@ mod tests {
-        assert_eq!(scratch(&renderer).unwrap().texture, first);
+        assert_eq!(textures(&renderer)?, first);
@@ -380 +400 @@ mod tests {
-        assert_eq!(scratch(&renderer).unwrap().texture, first);
+        assert_eq!(textures(&renderer)?, first);
@@ -383,4 +403,8 @@ mod tests {
-        let grown = scratch(&renderer).unwrap();
-        assert_ne!(grown.texture, first);
-        // Keep the taller allocation, including four pixels of reach on each side.
-        assert_eq!((grown.width, grown.height), (28, 24));
+        let (copy, targets) = textures(&renderer)?;
+        assert_ne!(copy, first.0);
+        if let Some(old) = &first.1 {
+            for new in targets.unwrap() {
+                assert!(!old.contains(&new));
+            }
+        }
+        drop(copy);
@@ -387,0 +412,4 @@ mod tests {
+        // Keep the taller allocation, including both sides of the reach.
+        let grown = scratch(&renderer).unwrap();
+        let extra = 2 * gpui::blur_reach(blur).0 as u32;
+        assert_eq!((grown.width, grown.height), (28 + extra, 24 + extra));
@@ -392 +420 @@ mod tests {
-        assert!(scratch(&renderer).is_some());
+        textures(&renderer)?;
@@ -397 +425 @@ mod tests {
-        assert!(scratch(&renderer).is_some());
+        textures(&renderer)?;
@@ -403 +431 @@ mod tests {
-        assert!(scratch(&renderer).is_some());
+        textures(&renderer)?;
@@ -405,3 +433,9 @@ mod tests {
-        // Both pixels started black. The shifted red edge must land between them.
-        assert_eq!(image.get_pixel(18, 12).0, [255, 0, 0, 255]);
-        assert_eq!(image.get_pixel(22, 12).0, [0, 0, 0, 255]);
+        // The shifted edge is at x = 20, with a radius of 3 for the blurred pane.
+        if blur.0 == 0. {
+            assert_eq!(image.get_pixel(18, 12).0, [255, 0, 0, 255]);
+            assert_eq!(image.get_pixel(22, 12).0, [0, 0, 0, 255]);
+        } else {
+            assert_eq!(image.get_pixel(16, 12).0, [255, 0, 0, 255]);
+            assert!((1..255).contains(&image.get_pixel(20, 12)[0]));
+            assert_eq!(image.get_pixel(23, 12).0, [0, 0, 0, 255]);
+        }
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs
index 84e83f10..957b9e70 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/blur.rs
@@ -43,0 +44,15 @@ pub(super) struct Targets {
+#[cfg(test)]
+impl Targets {
+    pub(super) fn resources(&self) -> Result<[windows::core::IUnknown; 2]> {
+        use windows::core::Interface;
+
+        // SAFETY: Each view keeps its underlying texture alive.
+        unsafe {
+            Ok([
+                self.horizontal.input.GetResource()?.cast()?,
+                self.vertical.input.GetResource()?.cast()?,
+            ])
+        }
+    }
+}
+
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
index e54afd6a..fa094eb6 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs
@@ -9 +9,2 @@ use windows::Win32::Graphics::Direct3D11::{
-    D3D11_MESSAGE_SEVERITY_WARNING, ID3D11DeviceContext, ID3D11InfoQueue, ID3D11ShaderResourceView,
+    D3D11_MESSAGE_SEVERITY_WARNING, D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT, D3D11_VIEWPORT,
+    ID3D11DeviceContext, ID3D11InfoQueue, ID3D11ShaderResourceView,
@@ -47,3 +48,3 @@ fn setup() -> Result<(DirectXDevices, D3D11Renderer, Scene)> {
-    for bounds in [
-        rect(8., 8., 24., 16.),
-        rect(48., 36., 16., 12.),
+    for (bounds, sigma) in [
+        (rect(8., 8., 24., 16.), 1.),
+        (rect(48., 36., 16., 12.), 0.),
@@ -51,3 +52,3 @@ fn setup() -> Result<(DirectXDevices, D3D11Renderer, Scene)> {
-        rect(8., 33., 14., 10.),
-        rect(14., 33., 14., 10.),
-        rect(20., 33., 14., 10.),
+        (rect(8., 33., 14., 10.), 1.),
+        (rect(14., 33., 14., 10.), 0.),
+        (rect(20., 33., 14., 10.), 1.),
@@ -54,0 +56 @@ fn setup() -> Result<(DirectXDevices, D3D11Renderer, Scene)> {
+        let blur = ScaledPixels(sigma);
@@ -60 +62 @@ fn setup() -> Result<(DirectXDevices, D3D11Renderer, Scene)> {
-                reach: ScaledPixels(4.),
+                reach: ScaledPixels(4.) + gpui::blur_reach(blur),
@@ -62 +64 @@ fn setup() -> Result<(DirectXDevices, D3D11Renderer, Scene)> {
-            blur: ScaledPixels(0.),
+            blur,
@@ -87,2 +89,3 @@ fn backdrop_shader_inputs() -> Result<()> {
-        let scratch = renderer
-            .resources
+        let resources = renderer.resources.as_ref().context("missing resources")?;
+        let scratch = resources
+            .backdrop_scratch
@@ -90 +92,0 @@ fn backdrop_shader_inputs() -> Result<()> {
-            .and_then(|resources| resources.backdrop_scratch.as_ref())
@@ -92 +94,6 @@ fn backdrop_shader_inputs() -> Result<()> {
-        let copy: IUnknown = scratch.texture.cast()?;
+        let [horizontal, vertical] = scratch
+            .blur
+            .as_ref()
+            .context("no blur targets")?
+            .resources()?;
+        let textures = [scratch.texture.cast::<IUnknown>()?, horizontal, vertical];
@@ -103,2 +110,2 @@ fn backdrop_shader_inputs() -> Result<()> {
-                    resource != copy,
-                    "frame {frame}, {stage} slot {slot} still holds the copy"
+                    !textures.contains(&resource),
+                    "frame {frame}, {stage} slot {slot} still holds a backdrop texture"
@@ -113,0 +121,30 @@ fn backdrop_shader_inputs() -> Result<()> {
+        let mut targets = [const { None }; D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT as usize];
+        let mut depth = None;
+        let mut viewport = D3D11_VIEWPORT::default();
+        let mut count = 1;
+        // SAFETY: The slices and output pointers cover the requested slots.
+        // The returned views own their references through the checks below.
+        unsafe {
+            devices
+                .device_context
+                .OMGetRenderTargets(Some(&mut targets), Some(&mut depth));
+            devices
+                .device_context
+                .RSGetViewports(&mut count, Some(&mut viewport));
+        }
+        assert!(targets[0].is_some() && targets[1..].iter().all(Option::is_none));
+        assert_eq!(targets[0], resources.render_target_view);
+        assert!(depth.is_some());
+        assert_eq!(depth, resources.depth_stencil_view);
+        // The last pane follows the only quad, so its fixed depth is 1.
+        assert_eq!(count, 1);
+        assert_eq!(
+            viewport,
+            D3D11_VIEWPORT {
+                Width: 64.,
+                Height: 48.,
+                MinDepth: 1.,
+                MaxDepth: 1.,
+                ..Default::default()
+            }
+        );
@@ -121,0 +159 @@ fn backdrop_debug_layer() -> Result<()> {
+    println!("Offscreen adapter: {}", renderer.gpu_specs()?.device_name);
@@ -141 +179 @@ fn backdrop_debug_layer() -> Result<()> {
-        let warnings = report_messages(&queue, frame)?;
+        let messages = report_messages(&queue, frame)?;
@@ -144,4 +182 @@ fn backdrop_debug_layer() -> Result<()> {
-        ensure!(
-            warnings == 0,
-            "frame {frame}: {warnings} D3D11 warnings or errors"
-        );
+        ensure!(messages == 0, "frame {frame}: {messages} D3D11 messages");
@@ -152 +187 @@ fn backdrop_debug_layer() -> Result<()> {
-fn report_messages(queue: &ID3D11InfoQueue, frame: usize) -> Result<usize> {
+fn report_messages(queue: &ID3D11InfoQueue, frame: usize) -> Result<u64> {
@@ -156 +190,0 @@ fn report_messages(queue: &ID3D11InfoQueue, frame: usize) -> Result<usize> {
-    let mut warnings = 0;
@@ -172 +205,0 @@ fn report_messages(queue: &ID3D11InfoQueue, frame: usize) -> Result<usize> {
-            warnings += 1;
@@ -193 +226,92 @@ fn report_messages(queue: &ID3D11InfoQueue, frame: usize) -> Result<usize> {
-    Ok(warnings)
+    Ok(count)
+}
+
+// Headless screenshots always clear to opaque black. Use the same offscreen
+// target twice with a transparent clear so readback includes the real alpha.
+fn translucent_red(width: f32) -> Result<(image::RgbaImage, image::RgbaImage)> {
+    let mut renderer = super::tests::offscreen_renderer()?;
+    renderer.try_resize(size(DevicePixels(64), DevicePixels(48)))?;
+    let bounds = |w| {
+        Bounds::new(
+            point(ScaledPixels(0.), ScaledPixels(0.)),
+            size(ScaledPixels(w), ScaledPixels(48.)),
+        )
+    };
+    let mut capture = |glass| -> Result<_> {
+        let mut scene = Scene::default();
+        let mask = ContentMask {
+            bounds: bounds(64.),
+        };
+        scene.insert_primitive(Quad {
+            bounds: bounds(width),
+            content_mask: mask,
+            background: gpui::rgba(0xff000080).into(),
+            ..Default::default()
+        });
+        if glass {
+            let blur = ScaledPixels(3.);
+            scene.insert_primitive(Backdrop {
+                order: 0,
+                copy: BackdropCopy {
+                    bounds: mask.bounds,
+                    content_mask: mask,
+                    reach: gpui::blur_reach(blur),
+                },
+                blur,
+                drawing: BackdropDrawing {
+                    offset: Default::default(),
+                },
+            });
+        }
+        scene.finish();
+        renderer.render(&scene, [0.; 4])?;
+        renderer.read_render_target()
+    };
+    Ok((capture(false)?, capture(true)?))
+}
+
+#[test]
+fn blur_translucent_flat() -> Result<()> {
+    let (sharp, blurred) = translucent_red(64.)?;
+    let alpha = sharp[(0, 0)][3];
+    assert!((1..255).contains(&alpha));
+    assert!(sharp.pixels().all(|p| p.0 == [alpha, 0, 0, alpha]));
+    let maximum = sharp
+        .iter()
+        .zip(blurred.iter())
+        .map(|(a, b)| a.abs_diff(*b))
+        .max()
+        .unwrap();
+    println!("flat red: alpha {alpha}, max RGBA difference {maximum}");
+    assert_eq!(maximum, 0);
+    Ok(())
+}
+
+#[test]
+fn blur_translucent_edge() -> Result<()> {
+    let (sharp, blurred) = translucent_red(32.)?;
+    let alpha = sharp[(0, 0)][3];
+    assert!((1..255).contains(&alpha));
+    for (x, _, pixel) in sharp.enumerate_pixels() {
+        let a = if x < 32 { alpha } else { 0 };
+        assert_eq!(pixel.0, [a, 0, 0, a]);
+    }
+    let maximum = blurred.pixels().map(|p| p[0].abs_diff(p[3])).max().unwrap();
+    println!("red edge: alpha {alpha}, max red/alpha difference {maximum}");
+    assert_eq!(maximum, 0);
+    for y in 0..blurred.height() {
+        let mut previous = alpha;
+        for x in 0..blurred.width() {
+            let pixel = blurred[(x, y)];
+            let a = pixel[3];
+            assert_eq!(pixel.0, [a, 0, 0, a]);
+            assert!(a <= previous, "alpha increased at {x},{y}");
+            previous = a;
+        }
+        assert_eq!(blurred[(0, y)][3], alpha);
+        assert_eq!(previous, 0);
+        // The fall must cross the original edge in both directions.
+        assert!((1..alpha).contains(&blurred[(31, y)][3]));
+        assert!((1..alpha).contains(&blurred[(32, y)][3]));
+    }
+    Ok(())
```

</details>

## Review
**GO**

GitHub is the only open item. Its run must pass, and "Result" still needs its
largest differences and whether its log says `D3D11 debug layer active`.

I ran the clean checks in this repository. I made the mistakes in a temporary
copy of the working tree, with a switch for each and one for WARP, so nothing had
to be undone here. Checksums of all changed files were the same before and after.

### Checks I ran

| Check | Result |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 64 passed, 0 skipped |
| The same two crates on WARP, in the copy | 14 and 50 passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 867 passed, 3 skipped |
| `cargo fmt --all --check`, clippy for both crates, `git diff --check` | Passed |

- **Debug layer:** active, with 0 messages in both frames, on the RTX 5090 and on
  WARP. The test now fails on any message, not only on warnings.
- **Stage 2:** all 16 exact comparisons measure 0, 0, 0 on both. The saved
  references are exact on the card. On WARP they differ by at most 1 level, on the
  same numbers of pixels as in "Result".
- **The numbers in "Result" are right.** I got the same largest differences and
  the same pixel counts for the wrong pictures, on both devices.

### Every new test can fail

| Mistake | Tests that failed for me |
|---|---|
| Item also painted before the glass, or the earlier one after it | All five in `order.rs`: 119, 95, 102, 119 and 102 levels |
| Trap 1: all solid rectangles first | `blur_under_solid`, `blur_before_neighbor`, `blur_in_layer` |
| Trap 2: order ignores the reach | `blur_before_neighbor` |
| Trap 8: layer not split | `blur_in_layer` |
| Copy without the blur's reach | `blur_after_neighbor`, `backdrop_texture_lifetime` |
| **Target not restored** | `backdrop_shader_inputs`, `backdrop_debug_layer`, all five in `order.rs` and two more |
| **Depth buffer not restored** | `backdrop_shader_inputs`, `blur_under_solid` (128 levels) |
| **Depth range not restored** | `backdrop_shader_inputs`, all five in `order.rs` and two more |
| **H bound as input while it is drawn into** | `backdrop_debug_layer`, 6 messages |
| V left in slot 7 | `backdrop_shader_inputs`, `backdrop_debug_layer` |
| Both clears of slot 0 removed | `backdrop_shader_inputs` |
| New blur textures for every pane | `backdrop_texture_lifetime` |
| Old blur textures kept when the copy grows | `backdrop_texture_lifetime` |
| Dark rim | `blur_translucent_edge` (31). The flat test passes, as expected |
| Straight alpha, alpha always 1, colour times alpha again | Both translucent tests |
| No blur | `blur_translucent_edge` and most others |

The three points of the plan review are done.

### What changed

- **No existing GPUI file changed.** The three files under `crates/` do not exist
  on `main`. The changes there are tests, plus one helper that is only compiled
  for tests. The list in "Result" is the same as the real diff.
- No reference image, limit or comparison code changed.
- The captures are right. Only the picture that is wrong on purpose holds a later
  item, and the item's own pixels come from the page without glass.

### Not blocking

`backdrop_debug_layer` now also fails on a message that is only information, but
`report_messages` prints the text of warnings and errors only. Such a failure
would show a number without a reason. Print every message the next time this file
is changed.
