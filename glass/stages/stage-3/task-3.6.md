# Task 3.6: Smaller copies for strong blurs, and the limits

**Plan review needed:** yes

## Goal
A strong blur costs less than a weak one and looks the same as before, still and
moving. `performance.md` gives the limits that later stages must keep.

## Context
Read "How the blur works" in the stage `README.md`, the "Result" of tasks 3.2 to
3.5, and `glass/docs/performance.md`.

**Why.** At full size, a blur reads `2 * (2 * ceil(3 * strength) + 1)` pixels for
every pixel. After halving a picture `n` times, it has `4^n` times fewer pixels,
and the strength in it is `2^n` times lower. My count for the design below,
without borders:

| Strength in device pixels | Halvings | Reads per pixel, full size | Reads per pixel, smaller copies |
|---:|---:|---:|---:|
| 3 | 0 | 38 | 38 |
| 6 | 0 | 74 | 74 |
| 10.25 | 1 | 126 | 19 |
| 20.5 | 2 | 250 | 9 |
| 40 | 3 | 482 | 6 |

**The design.** `f` is `2^n`, the size of one small pixel in device pixels.
1. Halve `n` times. Each small pixel is the average of the 2 × 2 below it.
2. Blur sideways, then up and down, as in task 3.2.
3. Draw back at full size, mixing the 2 × 2 nearest small pixels.

Steps 1 and 3 blur a little too. So step 2 must blur less, or the result is too
strong:

    small strength² = strength² / f² - (1 - 1 / f²) / 12 - 1 / 6

Step 2 reads `floor(3 * strength / f - 1.5)` small pixels to each side. All steps
together then stay within `ceil(3 * strength)` device pixels, so the reach from
task 3.1 does not change.

**Trap: the glass moves, and the blur swims.** If the small pixels start at the
corner of the glass, they cover other device pixels each time the glass moves.
They must lie on a fixed grid in the **window**: small pixel `i` covers device
pixels `i * f` to `i * f + f - 1`, counted from the window's corner. The first
halving therefore starts up to `f - 1` pixels before `Captured::origin`.

**Trap: the edge of the window.** Beyond the window, the edge pixels must repeat.
A small pixel at the edge is an average of several device pixels, so repeating
**that** one is wrong: up to 58 levels in my test. Make the small copies larger
than the copy, by what step 2 and step 3 read, and repeat edge pixels only while
reading the full-size copy in the first halving.

### The AMD chip

Task 3.5 judged "too slow" on an RTX 5090. That says little about a laptop. This PC
also has a small AMD Radeon chip in its processor (Ryzen 9 9950X3D). It is one of the
smallest, so take it as a **pessimistic floor**: I expect an ordinary laptop to be
faster. No laptop was measured.

I measured both cards on 28 December 2026, in a temporary copy. "Planned" is a quick
version of the design above, made only to measure it. On the existing tests it stayed
within 4 levels of the Gaussian, and the place of the glass gave 0. The new tests of
step 3 did not exist yet. Milliseconds on the graphics card per frame, **including
1.3 ms for the page** on the AMD chip and 0.04 ms on the RTX:

| Scene, at 2x | AMD, full size | AMD, planned | RTX, full size | RTX, planned |
|---|---:|---:|---:|---:|
| Page | 1.3 | 1.3 | 0.043 | 0.043 |
| Sharp card | 2.1 | 2.1 | 0.051 | 0.051 |
| Input 3.5 | 2.6 | 2.6 | 0.062 | 0.062 |
| Card 3 | 4.7 | 4.7 | 0.075 | 0.075 |
| Card 3.5 | 5.2 | 5.2 | 0.078 | 0.078 |
| Card 3.9 | 5.7 | 5.7 | 0.081 | 0.081 |
| Card 10 | **12.7** | 2.5 | 0.124 | 0.074 |
| Card 20 | **30.0** | 2.5 | 0.232 | 0.079 |
| Bar and bubble | 8.3 | 2.9 | 0.113 | 0.089 |
| Six panes | **24.2** | 6.7 | 0.279 | 0.189 |
| Whole window 3 * | **45** | **45** | 0.34 | 0.34 |
| Whole window 3.5 * | **52** | **52** | 0.37 | 0.37 |
| Whole window 10 * | **137** | **8.5** | 0.78 | 0.16 |
| Whole window 20 * | **268** | 7.1 | 2.0 | 0.16 |

Bold is more than 8.3 ms, one frame at 120 Hz. A frame at 60 Hz is 16.7 ms.
Scenes with * were measured in one single frame. The others are medians. Input is
400 × 44, the other sizes are those of task 3.5.

I checked that the AMD chip did the work, and not the processor. While Card 10 ran,
the chip was 99 to 100% busy with the benchmark, and the benchmark used 0.3 of the 32
processor threads.

### Where this design is not enough

**Strong blurs: enough.** From 8 device pixels, a card costs 1.2 ms more than the
page, and even the whole window fits in a 60 Hz frame on the AMD chip.

**Weak blurs: not enough for large glass.** Below 8 device pixels nothing is halved,
so nothing gets faster. At 2x that is every strength below 4, also the 3 and 3.5 that
Liquid Glass UI uses for cards and inputs.
- One card or some inputs fit. But a card at 3 now costs almost three times as much
  extra as a card at 20.
- The whole window at 3 or 3.5 takes 45 to 52 ms. That is about 20 frames per second.
- A popup that opens goes through these strengths too. At the size of the card it fits.

**What I tried for weak blurs:**

| Idea | Card 3.5 | Whole window 3.5 | Problem |
|---|---:|---:|---|
| Halve while at least 3 pixels remain | 2.6 ms | 12 ms | Up to 5 levels from the Gaussian. The limits are 2 below 8 device pixels and 4 above |
| Read two pixels at once with a sampler | 4.4 ms | 40 ms | Still too slow. The place of the glass changed a pixel by 1 level, and must give 0 |

**My choice:** keep 4 pixels, and limit the **area** of weak glass. Large weak glass
is not in the list of strengths in the stage `README.md`. If the person wants it, the
first idea is the way, and the person must then accept the looser limits. That is a
decision for the person, not for the implementer. Reusing a blur (stage 5) helps only
when nothing behind the glass changes.

### Proposed limits

All for the AMD chip, at 2x in a window of 1920 × 1080. They become real only when
step 7 confirms them and the person approves them.

| What | Limit | Planned design |
|---|---|---|
| Page and all live glass together, in normal use | 8.3 ms: half a frame at 60 Hz. The other half is for the app itself | Card, bar and bubble, and six panes fit |
| The worst case: the whole window, from strength 4 | 16.7 ms: one frame at 60 Hz | 8.5 ms at 10, 7.1 ms at 20 |
| Strong glass, from 8 device pixels | One layer over the whole window, or the scenes above | Fits |
| Weak glass, below 8 device pixels | At most 0.8 million copied device pixels per frame, borders included | One card and two inputs at 3.5 are 0.76 million: about 7.8 ms with the page, added up from separate scenes |
| Weak glass over the whole window | **Not supported as live glass** | 45 to 52 ms |
| A second layer | Only small, like the bubble. Two layers over the whole window would take about 16 ms | Bar and bubble: 2.9 ms |

At 120 Hz the same scenes just fit on this chip, but leave nothing for the app.

## Instructions
1. **See the tests fail first.** Add the new tests of step 3. Set the limits
   below. Then build the simplest version, with small pixels starting at the
   glass and edges repeated in the small copy. "Result" shows which tests fail.

2. **Build the design above** in `glass_backdrop/blur.rs` and `glass_blur.hlsl`.
   - Halve while at least 4 pixels of strength remain. So below 8 device pixels
     nothing changes, and task 3.2's path stays.
   - Keep the small copies in `DXGI_FORMAT_R16G16B16A16_FLOAT`, and read with
     `Load`. Do not use Direct3D's `GenerateMips`: a driver may choose its own
     filter, and the grid would start at the texture's corner.
   - Reuse the textures between panes and frames, as the copy is reused.
   - The result is still a full-size `Captured`. The copy step, the draw step and
     the sharp copy do not change.

3. **Tests.** All tests of tasks 3.2 to 3.4 stay. Only these limits may change:

   | Test | Limit |
   |---|---|
   | Inside the glass, against the Gaussian, below 8 device pixels | 2, as it is |
   | The same, from 8 device pixels | 4 |
   | The page moves behind a still pane (task 3.4, step 3), from 8 device pixels | 3. Below that it stays 0 |

   Every other limit stays 0: flat colours, strength 0, later items, the place of
   the glass, and a pane alone or together with others.

   New:
   - The place of the glass, with the two panes 1 to 7 pixels apart, and at the
     left, right, top and bottom edge of the window. The window's size is **not**
     a multiple of 8. 0 levels.
   - The page moves by 1, 3, 4 and 7 device pixels, at strengths 8, 16, 20.5, 32
     and 40.
   - **No jump where the number of halvings changes:** strengths just below and
     just above 8, 16 and 32 differ by at most 4 levels.
   - A very small pane (4 × 4), and one that is a single pixel wide, at strength
     40.

4. **Safety.** Add a pane with two or more halvings to `setup` in `safety.rs`,
   after a stronger one and before a weaker one. Each small copy is read right
   after it was drawn: the most likely place for trap 5. The checks of task 3.3
   cover all new textures.

5. **Counters and speed.** Update the numbers in the test of task 3.5, again
   worked out by hand. Add these scenes to the benchmark: a card at 3.5 and at 3.9,
   an input of 400 × 44 at 3.5, and the whole window at 3 and 3.5.

   **Measure every scene on both cards**, the RTX 5090 and the AMD chip, before and
   after the change. Add the new tables to `performance.md` below the old one.
   - **Do not change `get_adapter` in the repository.** Make a temporary copy under
     `target`, as for WARP. Only in that copy, add this to `get_adapter` in
     `directx_devices.rs`, first inside `if let Ok(desc)`:

         if desc.VendorId != 0x1002 { continue; }

   - Give the copy its own `CARGO_TARGET_DIR`. With a shared one, Cargo took the old
     build of another copy for the new one, without a warning.
   - **Prove which card was used.** Run once with
     `RUST_LOG=gpui_renderer_d3d11::directx_devices=info` and give the name in "Result".
     Also look in Task Manager, under Performance, at the graph of "AMD Radeon(TM)
     Graphics". It must be close to 100% during the run. The normal benchmark uses
     only the RTX, so then this graph stays flat.
   - Run the whole-window scenes on the AMD chip with `-- --test` as long as they
     take more than a frame at 60 Hz. The other scenes run three times.

6. **Try "at least 3 pixels" too**, only as a measurement: the largest difference,
   the flicker, the reads and the time. It costs less for strengths from 6 to 8,
   16 to 24 and so on, but in my test it flickered by up to 5 levels. Report both,
   and keep 4 unless the plan review or the person says otherwise. Do this on the AMD
   chip too, with the weak scenes: there it matters most (see "Where this design is
   not enough").

7. **Choose the limits**, in `performance.md`. Start from "Proposed limits" and
   correct them with your own measurements on the AMD chip. The architect checks them
   and the person approves them.
   - **Work**, checked by the test: the most pixel reads per copied pixel, for
     weak blurs (below 8 device pixels) and for strong ones. I expect about 100
     and 40, borders included, for the card. My quick version needed 98 for the card
     at 3.9, and 10 for the card at 10.
   - **Use:** the largest area and strength for live glass, and what the second
     layer costs. Decision 7 asks for two fast layers.
   - **Time:** what one card, and a bar with a bubble, may add to a frame on both
     cards. This is a guide and not a test.
   - Describe the AMD chip as a pessimistic floor. Say what follows for an ordinary
     laptop, and that no laptop was measured.
   - **Say plainly what does not fit,** also if it is this design that fails. Do not
     leave a slow scene out of the table, and do not judge it on the RTX.

## Out of scope
Changing `get_adapter`, or a setting to choose the graphics card.
Reusing a blur between frames or panes (stage 5). Another kind of blur. Using
samplers instead of `Load`: if the times say it is needed, write that in
"Result".

## For the person
Run the example again. Do the four steps of task 3.4 and compare with your notes.

- Press M and watch the strongest blur. Nothing may tremble or crawl.
- Change the strength slowly past 4, 8 and 16 px (at 2x). There is no jump. At 1x
  these places are 8 and 16 px.
- Move the bubble along the edge of the window's page.

This is also the check for the whole of stage 3 (see the stage `README.md`).
Approve the limits in `performance.md`.

Decided in task 3.5: weak glass below strength 4 at 2x stays on small areas in
version 0.1. See glass/docs/performance.md.

## Done when
- [ ] "Result" shows which tests fail for the simplest version of step 1, and
      that all pass for the design.
- [ ] Each of these mistakes makes a test fail. "Result" names it. Undo each.
  - small pixels start at the glass and not at the window's corner;
  - the edge is repeated in the small copies;
  - the small strength is not reduced for steps 1 and 3;
  - one halving too few or too many for the strength that is used.
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes on this PC and on WARP on this PC. "Result" gives the largest
      difference of every blur test on both.
- [ ] The same tests pass on GitHub. "Result" gives those numbers.
- [ ] The debug-layer test ran with the debug layer, with 0 messages.
- [ ] Saved references still pass within their limit. If one does not, stop and
      show both pictures to the person. Only the person approves a new one.
- [ ] `performance.md` has the numbers before and after for every scene, on the
      RTX 5090 and on the AMD chip, and the limits. It says what does not fit.
- [ ] "Result" proves that the AMD chip was used, and `get_adapter` has no changes.
- [ ] `cargo fmt --all --check`, and clippy for the crates that changed.
- [ ] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [ ] "Result" lists every changed line in GPUI's existing files. I expect none.

---

## Plan

### Phase A

Steps 1–4, Windows D3D11 only. Keep the sequence for each pane in
`draw_backdrops`. Copy the earlier paint, blur that copy, then draw the
pane before starting the next one. Leave the sharp texture intact.

#### Tests first

Keep all tests from 3.2–3.4. Pass device σ to `screenshot_blur` and use
the same rule there and in `check_stage`. The maximum RGBA error against
the independent Gaussian is 0 at zero strength, 2 below 8 and 4 from 8
inside the pane, always 0 outside. Only translated **blurred** page pixels
get the motion allowance of 3 from 8, otherwise 0. Keep flat colours,
later paint, pane position, solo versus grouped panes and sharp translations
exact. Keep both blurred PNGs and their separate limit of 4 unchanged.

Use the same device and window for each comparison at 1× and 2×. Specify
the new geometry, displacement and σ in device pixels. For each new scene
capture the black page and contrasting solid shapes alone, then the same
page with one pane painted last. Only the matching pane-free frame goes
into the CPU Gaussian. Check each pane against it, including both sides
of each transition. Keep the existing stacked tests' inputs, including
the finished bar and label before the bubble.

| Case | Additional comparison |
|---|---|
| Moving glass | Use a 337 × 277 logical window, so neither device dimension is divisible by 8 at either scale. At σ 40 shift the pane by each of 1–7 pixels in the interior and along each of the four edges. Keep room for the copy origin to move along the edge. Require zero difference at identical window coordinates throughout the overlap. Put a contrasting one-pixel stripe on each window edge to expose incorrect edge repetition in the Gaussian check. |
| Moving page | Keep the pane fixed. Capture sharp and blurred frames for the original shapes and for shifts of 1, 3, 4 and 7 at each of σ 8, 16, 20.5, 32 and 40, plus a weak control. Compare corresponding translated crops inside the pane, keeping moving shapes clear of window clipping. Check that a deliberately misaligned crop differs. |
| Changing strength | For each threshold T of 8, 16 and 32, compare the same pane and page at T − 0.01 and T + 0.01. Allow at most 4 levels between images. |
| Tiny panes | At σ 40 put a 4 × 4 pane and a one-pixel-wide strip across contrasting edges, one per capture. Check every pixel and verify the expected blur differs from the sharp page. |

Run the new tests on the full-size renderer, then on the deliberately
simple version with a copy-local grid and repeated small edge texels.
Record failures and maxima in Result before correcting either mistake.

#### Strength and grid

Use `Backdrop::blur` as supplied in device pixels, already capped at 64
by the window. Zero still returns immediately. Start at `n = 0, f = 1`.
While `σ / (2f) >= 4`, double `f` and increment `n`. The first four
halvings start at 8, 16, 32 and 64. With none, keep the full-size two
passes at σ with radius `blur_reach(σ) = ceil(3σ)`.

For `n > 0`, use the same normalized Gaussian on both axes with
`σsmall = sqrt(σ²/f² - (1 - 1/f²)/12 - 1/6)`. The subtractions account
for averaging and bilinear reconstruction respectively. Choose the inclusive
radius `r = floor(3σ/f - 1.5)` from the original σ. The farthest contributing
device pixel is at most `(r + 1.5)f - 1` pixels away on either axis.
The existing reach, scene order and copy box therefore suffice.

Work in signed window coordinates on each axis. Cell `i` covers
`[i*f, (i+1)*f)` from window zero, so a moving pane always averages the
same groups of pixels. For capture interval `[o, o+s)`, round out to
`[floor(o/f), ceil((o+s)/f))` in small cells. This aligns the start up
to `f-1` device pixels before `o`, even for a partial last cell.

1. Extend that interval by one cell on each side for interpolation.
   Call the resulting rectangle **U**. Extend U by `r` on all sides for
   the Gaussian to get **P**. Keep the padding even beyond the window.
2. Halving number `k` (starting at 1) writes rectangle `P * (f / 2^k)`,
   scaling both endpoints. Each output is the mean of four input texels.
   In the first draw, local output pixel `j`
   reads a 2 × 2 block starting at `P.min*f - copy.origin + 2*j`.
   Clamp each of the four reads to `[0, copy.size-1]`. This repeats
   individual window-edge pixels before averaging. At interior copy edges
   the reach keeps this extension out of the visible result.
3. Each subsequent halving reads complete 2 × 2 blocks starting at `2*j`
   in the preceding texture. Blur P horizontally, trimming `r` columns
   on each side, then vertically, trimming `r` rows on each side to leave U.
   Offset the centre by `r` along the active axis. No small edge is repeated.
4. For full-size local pixel `j`, use the centre coordinate
   `q = (copy.origin + j + 0.5)/f - 0.5 - U.min`. Mix the four neighbours
   starting at `floor(q)` with the fractional parts of `q`. This uses
   the same window grid even when the copy origin changes.

#### Textures and bindings

Keep `Scratch.blur` as owner. Use the existing half-float horizontal
target **A**, add one optional **B** of the same
`DXGI_FORMAT_R16G16B16A16_FLOAT` format, and keep the full-size BGRA8
vertical target **V** for the result. Each has one mip, an SRV and an RTV.
Allocate A and V on demand for nonzero blur and B only for a halved blur.
Before drawing, size each float target for the largest width and height
assigned to it, including padding. Grow each dimension only when needed,
even if the sharp copy still fits. Reuse storage between panes and frames,
overwriting each valid rectangle completely. Never sample spare capacity.
Replacing `Scratch` on copy growth, a frame without backdrops, resize or
device loss releases the targets. Device replacement resets the pipeline too.

Keep the existing opaque `GlassBlur` pipeline and shader entry points.
Upload all instances once per pane, one per draw (two for weak blur,
`n + 3` for strong). Include the operation, valid input size, offsets,
factor, axis, σ and radius as needed. Match Rust and HLSL
layouts with explicit padding and size and field-offset assertions.
Use mip-zero `Load` throughout and average stored premultiplied RGBA
directly. No mip generation, samplers or colour conversion.

| Draw | VS/PS `t0` source | Sole RTV at slot 0 | Viewport size |
|---|---|---|---|
| First halving | Sharp SRV | A | P scaled by `f/2` |
| Each further halving | Last written A or B | Other float target | P scaled by `f/2^k` |
| Small horizontal | Last halving result X | Other float target Y | U width × P height |
| Small vertical | Y | X | U |
| Bilinear reconstruction | X | V | `copy.size` |
| Full-size path for 0 < σ < 8 | Sharp, then A | A, then V | `copy.size` for both |

Save the active viewport with `RSGetViewports`, including the batch's
fixed depth. Clear VS/PS `t0` before the first RTV change. For each row
bind the new RTV without a depth view **before** reading the preceding
output. Set the destination viewport at (0, 0), depth 0–1.
`draw_range_with_texture` selects the instance with VS `b1`, binds the
instance buffer at VS/PS `t1`, sets PS sampler 0 to null and clears both
`t0` slots after each draw. Restore the window RTV, depth-stencil view
and saved viewport on success or error. Return V's SRV in a full-size
`Captured` with unchanged origin and size. The existing `draw_backdrop`
then reads V at `t0` and draws into the window.

#### Safety and verification

Add overlapping panes at σ 40, 20.5 and 3 in that order to `setup` in `safety.rs`
alongside the sharp and weak cases. Extend `Targets::resources` and the
two-frame checks to include A, B, V and the sharp copy. Inspect all six
shader stages, all RTV slots, depth and viewport. Require an active debug
layer with zero messages. Check resource identities on repeated and smaller
draws, growth, release without glass, resize and device replacement, then
read back a rebuilt strong blur.

Check the actual pass instances against hand-worked cases at and around
the thresholds, including the cap. For example, σ 8 needs one halving,
radius 10 and squared small strength `16 - 11/48` on both axes. This
catches a missing correction or a wrong pass count even if the image
passes. Separately introduce and undo each grid, edge, strength and
halving mistake in Done when, including one too few and one too many.
Record which test catches each.

Run the renderer and screenshot nextest suites with `--no-capture` and
`--no-fail-fast` on the default Windows adapter and a WARP copy under
`target` with its own `CARGO_TARGET_DIR`. Verify adapter names, record
per-test maxima and debug messages, and report GitHub results when available.
Keep reference updates off. Stop and show both pictures if a saved comparison
fails. Run format, clippy for both crates, the stated workspace check and
`git diff --check`. Report the expected `backdrop_work_per_frame` mismatch
separately. Its 3.5 expectations assume two full-size draws. Leave counters,
their test, benchmarks and performance limits for Phase B.

#### Files

**No upstream GPUI files change.** The complete list of existing files
for Phase A, all owned by the fork, is below.

- Renderer files under `crates/gpui_renderer_d3d11/src/`
  - `directx_renderer/glass_backdrop/blur.rs`
  - `directx_renderer/glass_backdrop/safety.rs`
  - `glass_blur.hlsl`
- Test files under `glass/screenshot-tests/src/`
  - `screenshot.rs` and `scenes/blur.rs` for the Gaussian limits and test registration
  - `scenes/blur/motion.rs` for movement checks
  - `scenes/blur/order.rs` and `scenes/blur/stack.rs` to pass the existing
    device strengths 6 and 3 to `screenshot_blur`
- `glass/stages/stage-3/task-3.6.md` for Plan and later Result

Add `glass/screenshot-tests/src/scenes/blur/small.rs` for the new edge,
threshold and tiny-pane scenes.

### Phase B

1. Extend `count_test.rs` first. Work out the padded rectangles by hand
   and check all five totals plus separate weak and strong card budgets.
   Count four loads per halving or expansion pixel and the actual kernel
   width per Gaussian pixel in `blur.rs` and `counts.rs`.
2. Add the five scenes in `glass/benches/benches/windows/mod.rs`. Use the
   same fixture on 76ea451a, Phase A and a temporary three-pixel variant.
   Keep independent build directories and filter for AMD only in copies.
   Check adapter logs and Windows GPU engine activity. Run serially, with
   three runs per scene except slow AMD whole windows in single-frame mode.
3. Compare Gaussian error and motion for both thresholds, including weak
   strengths. Keep four. Record work, timings and proposed 60 Hz limits in
   `performance.md`, then report the Windows, WARP and workspace checks here.
   No upstream GPUI edits.

## Plan review
### Phase A
**GO**, with the six points under "While building". They are part of the plan now
and need no new one. The design is right. The points are about the tests: as
written, some of them could pass although a mistake is there.

I read the plan against the source, and built the planned steps as a small model on
the processor: same grid, borders, radius, strength and 16-bit storage. I ran the
planned kinds of scenes through it, and each deliberate mistake. It has **not** run
on a graphics card or on WARP, and I ran no tests of the repository. Nothing in the
repository changed except this section.

#### The questions

**1. The grid starts at the window's corner: yes.** Cells are counted from window
zero in the first halving and in the drawing back. In the model, panes 1 to 7 pixels
apart gave 0 levels at strengths 8 to 64, inside the window and along its edges.

**2. The window edge is not repeated in the small copies: right.** Only the first
halving clamps, and it reads the full-size copy. **U** and **P** are exactly large
enough: no step of the model read outside its picture. The claim about the reach
is right too: the farthest pixel is `(r + 1.5)f - 1` away, which is less than `3σ`.

**3. The small strength is reduced for both steps: yes.** The formula is that of the
task, and `16 - 11/48` is right for strength 8. But no picture test can see
this. See point 3.

**4. No jump where the number of halvings changes: right.** The largest difference
between just below and just above:

| Threshold | 8 | 16 | 32 | 64 |
|---|---:|---:|---:|---:|
| Levels, limit 4 | 3 | 2 | 2 | 2 |

When the page moves sideways by 1, 3, 4 or 7 pixels, the largest difference is 2.
The limit is 3.

**5. Trap 5 is handled for every new step: yes.** In every row of the table the source
and the target are different textures. The new target is bound before the old one is
read, and `draw_range_with_texture` clears `t0` for both shaders after each draw. Render
target, depth buffer and viewport are put back, also after an error. Textures are made
before the first draw. In the 64 × 48 window of `safety.rs`, the small copies are larger
than the sharp copy, so that case is tested as well.

**6. The four mistakes: each is caught, but two only by the check of the pass
instances, and one only just.**

| Mistake | What the model shows | Caught by |
|---|---|---|
| Grid starts at the glass | **1 level**, and 0 where the pane has no edge of a shape in it | Place of the glass (limit 0), after point 1 |
| Edge repeated in the small copies | 113 levels at the left and top | Gaussian at the window edge, see point 2 |
| Strength not reduced | Still within every limit | **Only** the pass instances |
| One halving too few | More exact than the right design | **Only** the pass instances |
| One halving too many | 5 to 12 levels at 8, 16 and 32, but within 4 in some scenes | The pass instances, and some pictures |

#### While building

1. **Every pane in the test of the place needs contrast inside it.** With some large
   shapes and the stripes at the edge, the grid mistake gave 0 levels at the left,
   right and bottom edge at 2x. With white lines of 8 pixels, about 60 apart, across
   the whole page, all five places showed it at both scales, for all seven distances.
   When you make this mistake on purpose, print the difference for each place and
   scale. **Each one must be above 0.** One failing place is not enough.

2. **Use a window of 339 × 275, not 337 × 277.** At 1x, the last cell of 337 holds one
   window pixel, and the rest of the cell repeats it. So repeating that cell is right
   there, and the mistake can't be seen at the right edge: 3 levels, within the limit.
   With 339 × 275 it is at least 29 at every edge and both scales.

3. **The check of the pass instances is a permanent test,** of the same function that
   `blur_backdrop` uses to fill the buffer. Write the expected numbers in the test. Do
   not calculate them with the formula. Allow 0.001 for the squared strength.

   | Strength | 7.99 | 8 | 15.99 | 16 | 20.5 | 31.99 | 32 | 40 | 64 |
   |---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
   | Halvings | 0 | 1 | 1 | 2 | 2 | 2 | 3 | 3 | 4 |
   | Radius | 24 | 10 | | 10 | 13 | | 10 | 13 | 10 |
   | Small strength² | | 15.7708 | | 15.7552 | 26.0208 | | 15.7513 | 24.7513 | 15.7503 |

   Also check the start of the first halving for two copy origins that are not a
   multiple of `f` apart. That catches the grid mistake without depending on 1 level.

4. **Add a translucent flat colour with a strong blur.** "Flat colours stay 0" also
   holds for translucent ones, but `blur_translucent_flat` in `safety.rs` only uses
   strength 3. Run it at 20.5 and 40 too. Run `blur_flat` at 40 as well.

5. **Do not adjust a scene to stay within 4 levels.** The limit has no room to spare.
   With the two blocks of `motion.rs` the model gives 4 at strengths 16, 20.5 and 32.
   A single white square of 2.5 to 4.5 times the strength gives **5** at 8, 16, 20.5,
   32 and 64, on a few dozen pixels in the quarter of the square that I checked. So
   the "4" in the stage `README.md` is what I measured then, and not the worst case.
   This comes from the design, not from your plan.
   - Use the blocks of `motion.rs` for the moving page and for the thresholds.
   - If a planned scene gives 5, stop and report the scene, the place and the number of
     pixels. Do not change the scene or the limit. The person decides.

6. **Do not push phase A alone.** `glass.yml` runs the renderer's tests first. The
   expected failure of `backdrop_work_per_frame` stops the job, so the screenshot tests
   would never run on GitHub. Push after phase B, and give the GitHub numbers then.
   - Until then it must be the **only** failing test, first at "card 10". Page, sharp
     card and card 3 come before that and must still pass.
   - Leave the existing call to `counts::blur` where it is. Its numbers for strong
     blurs mean nothing until phase B.

Two small things. `Targets::resources` should return a list without an entry for a
missing **B**: `check_lifetime` in `glass_backdrop.rs` compares old and new entries, and
two missing ones would count as the same texture. If the new lifetime checks need the
test helpers in that file, you may change its `tests` module. Name that in "Result".

## Result

### Phase A

#### Tests first on the RTX 5090

I ran these from the root in PowerShell with reference updates off.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture --no-fail-fast scenes::blur::motion:: scenes::blur::small:: blur_flat blur_translucent
cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture --no-fail-fast scenes::blur:: glass_backdrop::blur:: glass_backdrop::safety::
```

The first run passed all 8 tests on the full-size renderer. For the second
I anchored the grid at the copy, rounded each halving up and repeated the
outer small texels in both Gaussian passes and reconstruction. **27 passed
and 3 failed.**

- `glass_position` differed by 1 in the overlap at 1×.
- `small_grid_position` gave overlap maxima of 3, 4, 4, 1, 1 at 1× and
  1 throughout at 2×, in order of interior, left, right, top and bottom.
  Gaussian maxima were 7, 98, 98, 96, 84 and 1, 95, 96, 95, 95 respectively,
  with 0 outside.
- `first_halving_origin` got (0, 0) instead of (−114, −115).

#### Implementation

The renderer keeps the sharp copy and returns the full-size BGRA8 result
at the same origin. Below 8 device pixels it keeps the original two
Gaussian draws, with no blur work at zero. From 8 it alternates between
two half-float targets, aligning the first 2 × 2 reads to the window and
padding them with individual sharp edge pixels. Each Gaussian draw
consumes its own margin. The last draw mixes four neighbours at each
device pixel centre. The existing texture draw helper unbinds both inputs
at slot 0 between passes. The window target, depth view and actual viewport
are restored before returning, including on error.

The new tests use a 339 × 275 logical window with lines 8 device pixels
wide every 60 pixels and single-pixel window borders. The page motion
and transition tests keep the two blocks from 3.4. I split the motion
cases across three tests after the initial combined run took 42 seconds
of nextest's 60-second timeout. The shapes and limits stayed the same.

#### Deliberate mistakes

I ran the following command in `target/glass-36/faults` on the RTX with
a separate `CARGO_TARGET_DIR` of `target/glass-36/fault-out`. I appended
the test names in each row as filters. Each run exited 100. I restored
the Rust and HLSL sources after each run. A final `git diff --no-index`
against the working renderer crate showed no differences.

```powershell
cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture --no-fail-fast
```

| Temporary change | Failing tests and observations |
|---|---|
| Zero the grid phase in both directions | `first_halving_origin` got (−112, −112) instead of (−114, −115). `glass_position` differed by 1. `small_grid_position` differed by 1 in **all 70** comparisons. |
| Repeat the outer small texels in the Gaussian instead of using the padded samples | `small_grid_position` exceeded 4 at every edge. The overlap still matched exactly. |
| Use σ/f without either variance correction | `blur_pass_instances` got squared strength 16 at σ 8. Expected 15.7708 within 0.001. |
| One halving too few | `blur_pass_instances` got 0 instead of 1 at σ 8. |
| One halving too many | `blur_pass_instances` got 2 instead of 1 at σ 8. `strength_transitions` reached 7 inside and 0 outside at σ 8.01, 1×. |

These are maxima for the isolated mistakes. For the grid mistake each
distance from 1 through 7 gave the value shown.

| Place | Wrong grid overlap 1× | 2× | Wrong edge Gaussian 1× | 2× |
|---|---:|---:|---:|---:|
| Interior | 1 | 1 | 3 | 1 |
| Left | 1 | 1 | 97 | 96 |
| Right | 1 | 1 | 25 | 66 |
| Top | 1 | 1 | 96 | 96 |
| Bottom | 1 | 1 | 25 | 66 |

I reran the five distinct filters together in that copy after restoring
the files. The first rerun failed four tests. Copying back preserved the
older timestamps, so Cargo reused the last faulty binary (two halvings
at σ 8). I refreshed the timestamps of `blur.rs` and `glass_blur.hlsl`
there and repeated the command. Cargo recompiled both crates and **all
five passed**. The logs show both crates also recompiled for each of the
five mistakes and for both final adapter runs.

#### Maximum differences with the final design

Both devices reported Direct3D 11.1. Numbers are maximum absolute RGBA
channel differences across all pixels. Gaussian values are inside the
pane. **Every Gaussian comparison gave 0 outside.** The largest inside
value was 4 on each device. No planned scene exceeded the limit.

| Test and comparison | NVIDIA GeForce RTX 5090 | Local WARP |
|---|---:|---:|
| `blur_paragraph` | 1 | 1 |
| `blur_rectangles` | 1 | 1 |
| `blur_at_window_edge` | 1 | 1 |
| `blur_strongest` | 4 | 4 |
| `blur_flat` at 3, 20, 40 against sharp | 0, 0, 0 | 0, 0, 0 |
| `blur_zero` against sharp | 0 | 0 |
| `blur_translucent_flat` at 3, 20.5, 40 against sharp | 0, 0, 0 | 0, 0, 0 |
| `blur_translucent_edge` red against alpha | 0 | 0 |
| `blur_under_solid` exact composite / Gaussian | 0 / 1 | 0 / 1 |
| `blur_under_text` exact composite / Gaussian | 0 / 1 | 0 / 1 |
| `blur_before_neighbor` exact composite / Gaussian | 0 / 1 | 0 / 1 |
| `blur_in_layer` exact composite / Gaussian | 0 / 1 | 0 / 1 |
| `blur_after_neighbor` | 1 | 1 |
| `mixed_apart_1x` panes A–F | 3, 1, 0, 2, 3, 1 | 3, 1, 0, 2, 3, 1 |
| `mixed_apart_2x` panes A–F | 3, 1, 0, 2, 3, 1 | 3, 1, 0, 2, 3, 1 |
| `mixed_close_1x` panes A–F | 3, 1, 0, 2, 2, 1 | 3, 1, 0, 2, 2, 1 |
| `mixed_close_2x` panes A–F | 3, 1, 0, 2, 3, 1 | 3, 1, 0, 2, 3, 1 |
| All four mixed groups against solo crops including gaps | 0 | 0 |
| `glass_position` overlap / first Gaussian / second, 1× | 0 / 2 / 2 | 0 / 2 / 2 |
| `glass_position` overlap / first Gaussian / second, 2× | 0 / 3 / 4 | 0 / 3 / 4 |
| `small_grid_position` overlap at both scales, all distances and positions | 0 | 0 |
| Same, Gaussian interior, left, right, top, bottom at 1× | 2, 2, 2, 1, 2 | 2, 2, 2, 1, 1 |
| Same, Gaussian at 2× | 1, 1, 1, 1, 1 | 1, 1, 1, 1, 1 |
| `tiny_panes` 4 × 4 / 1 × 72, both scales | 1 / 1 | 1 / 1 |
| `blur_on_blur` bar / exact label composite / bubble | 2 / 0 / 1 | 2 / 0 / 1 |
| `blur_stack` panes 1, 2, 3 | 2, 2, 1 | 2, 2, 1 |
| `cached_blur` | 1 | 1 |
| Saved `blur_paragraph.png` | 1 on 56,467 changed pixels | 1 on 48,487 changed pixels |
| Saved `blur_on_blur.png` | 2 max, 16,395 changed pixels | 2 max, 17,663 changed pixels |

For motion, the first number is the largest Gaussian error across the
five frames. The four following numbers give the shifted blur errors for
1, 3, 4 and 7 device pixels. Sharp translations gave 0 throughout.
Both new scale tests gave the same maxima.

| Test and device σ | RTX 5090 | Local WARP |
|---|---:|---:|
| `page_motion` 6 at both scales | 1 / 0, 0, 0, 0 | 1 / 0, 0, 0, 0 |
| `page_motion` 10 at 1× | 2 / 1, 1, 0, 1 | 2 / 1, 1, 0, 1 |
| `page_motion` 20 at 2× | 3 / 1, 1, 0, 1 | 3 / 1, 1, 0, 1 |
| `page_motion_1x` and `page_motion_2x` 8 | 3 / 1, 1, 0, 1 | 3 / 1, 1, 0, 1 |
| Same at 16 | 4 / 2, 2, 0, 2 | 4 / 2, 2, 0, 2 |
| Same at 20.5 | 4 / 1, 1, 0, 1 | 4 / 1, 1, 0, 1 |
| Same at 32 | 4 / 1, 2, 2, 1 | 4 / 1, 2, 2, 1 |
| Same at 40 | 3 / 1, 1, 2, 1 | 3 / 1, 1, 2, 1 |

`strength_transitions` gave identical results at 1× and 2×. Columns
show the Gaussian errors 0.01 below and above the threshold, then the
direct difference between the two pictures.

| Threshold | RTX 5090 | Local WARP |
|---|---:|---:|
| 8 | 1 / 3 / 2 | 1 / 3 / 2 |
| 16 | 2 / 4 / 2 | 2 / 4 / 2 |
| 32 | 2 / 4 / 3 | 2 / 4 / 3 |

#### Checks on Windows

I ran the following in the checkout and in a copy under
`target/glass-36/warp`. The latter used the absolute path of
`target/glass-36/warp-out` as `CARGO_TARGET_DIR`. Only the copy's
`directx_devices.rs` filtered for Microsoft Basic Render Driver. I checked
the renderer and screenshot sources with `git diff --no-index`. The only
renderer difference was that one line. The screenshot sources matched.
The adapter logs and `backdrop_debug_layer` confirmed both device names.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture --no-fail-fast
```

On **each** adapter, 64 screenshot tests passed and 17 of 18 renderer
tests passed, with 0 skipped. The D3D11 debug layer was active with
**0 messages in each of two frames**. `backdrop_shader_inputs` passed
with all four texture identities, all shader stages, render targets,
depth view and fixed viewport checked. Both translucent tests read alpha
128. `small_texture_lifetime` verified reuse, replacement, release, resize
and recovery with zero image difference after replacing the device.
`zero_blur_allocates_no_blur_resources`, `blur_pass_instances` and
`first_halving_origin` passed too.

The only failure on both adapters was the expected
`backdrop_work_per_frame` assertion at **card 10**, after page, sharp
card and card 3 passed. The test received `[1, 662400, 5, 1021200, 3373680]`
and expected `[1, 662400, 2, 1324800, 160300800]`. The existing
`counts::blur` call still counts every draw as a Gaussian, so these
strong-blur read counts are invalid until step 5. Both runs exited 100.

| Other command in the checkout | Result |
|---|---|
| `cargo fmt --all --check` | Passed |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)" --no-fail-fast` | 885 passed, 3 skipped, only the same counter failure |
| `git diff --check` | Passed |

Cargo warned about the existing unused `workspace.package.publish` field.
**Zero upstream GPUI lines changed.** The only files changed under
`crates/` are the fork's `glass_backdrop/blur.rs`,
`glass_backdrop/safety.rs` and `glass_blur.hlsl`. No changes to the
parent module, adapter selection in the checkout, reference images,
counters or benchmark. I tested Windows only. No speed measurements,
commit or push. GitHub results remain for Phase B.

### Phase B

#### Work counters

I extended `backdrop_work_per_frame` before changing the counters. I ran
`cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture --no-fail-fast count_test`.
The weak cases passed. Card 10 still reported 3,373,680 reads, so the new
assertion failed. The copy has 920 × 720 pixels. The two halvings write
5 × 258 × 208 pixels and the two Gaussian draws write 232 × (208 + 182).
That gives 4 × (662,400 + 268,320) + 27 × 90,480 = **6,165,840** reads.
The hand calculations for the other scenes are in `count_test.rs`.

I changed `blur.rs` to pass the number of loads per pixel to `counts.rs`.
The counter multiplies by the actual draw area, including padding. The same
command then passed both tests, including `card_read_budget`. The latter
checks the centre card on both sides of each change in the number of halvings
through the 64 device pixel cap.

#### Builds and adapter checks

The five new scenes are in `glass/benches/benches/windows/mod.rs`. I used
the same benchmark in six copies under `target/glass-36/b`. Each GPU had
the renderer from `76ea451a3914`, Phase A with corrected counters, and a
temporary build with both comparisons in `blur_passes` changed from 8 to 6.
Only AMD copies skipped adapters with `desc.VendorId != 0x1002`. Each copy
had its own absolute `CARGO_TARGET_DIR` with cached dependencies. I checked
the build logs for recompilation of the renderer, Windows platform and bench.

```powershell
cargo tree --locked -p glass-benches --features bench-support -e normal,build,dev -f "{p} [{f}]"
cargo bench --locked -p glass-benches --features bench-support --bench blur --no-run
```

No tree enabled `test-support`. I ran each optimized executable with
`--bench --discard-baseline`. First I added `--test` with
`RUST_LOG=gpui_renderer_d3d11::directx_devices=info`. All six reported
Direct3D 11.1. The three normal builds logged **Using GPU: NVIDIA GeForce
RTX 5090** and the three AMD builds logged **Using GPU: AMD Radeon(TM)
Graphics**. I disabled logging for timings.

I could not read the Performance graph in the Task Manager capture.
I checked Windows' `GPU Engine` counters by benchmark PID and matched the
adapter IDs to `AdapterLuid` in `HKLM\SOFTWARE\Microsoft\DirectX` on
the same boot. During round one, Phase A PID 46152 had 568 3D samples
on AMD (0x18f50) and none on NVIDIA. The median busy fraction was
**99.1%** over 380 active intervals. PID 32476 had 559 samples on NVIDIA
(0x15cb6) and **none on AMD**. These are process observations. They
cannot show unrelated desktop activity. I divided the increase in engine
running time by elapsed time in 100 ns units between samples up to 180 ms
apart, excluding idle intervals and counter resets.

#### Measurements

I ran a quick check with `--quick 'Card 3[.]5$'`, then three rounds
serially, changing build order. Every invocation had a 295 s timeout.
The last log entry for the second round's experimental RTX run was at
01:57:11. At 01:57:12 Windows logged a normal restart from the Start menu
under the person's account (System log, User32, event 1074). There was
no crash report. I discarded the partial run, checked the six device names
again with `--test Page` and logging, then reran that invocation from the
start. All completed runs used the same executables. The
[tables](../../docs/performance.md#smaller-copies--task-36) include both boots.

| Renderer | Regular scenes per round | Single-frame `--test` scenes per round |
|---|---|---|
| RTX before and after | All 14 each | None |
| AMD before | All 10 except the whole windows | Whole window 3, 3.5, 10 and 20 |
| AMD after | The same 10 plus whole window 10 and 20 | Whole window 3 and 3.5 |
| Three-pixel experiment on each GPU | Page, input, cards 3, 3.5 and 3.9, bar and bubble, six panes, whole window 3 and 3.5 | None |

That gave **222 scene results**. I checked the five work counts and
the minimum and maximum vertex and fragment counts in each report.
The fragments matched Page plus the blur writes and visible pane areas.
The page alone had zero glass work in all builds.

For step 6 I added a temporary `threshold_probe` next to `page_motion`
only in the four comparison copies. I ran
`cargo test --locked -j 5 -p glass-screenshot-tests threshold_probe -- --nocapture --test-threads=1`
with adapter logging. Both GPUs agreed at all 14 strengths and seven
transition checks. The largest Gaussian error / aligned motion difference
was **4 / 2** for four pixels and **7 / 3** for three. Three also gave
**3 / 1** at device strength 6 where only **2 / 0** is allowed. I kept
four and changed no image limits or reference files.

For step 7 I used two more temporary Phase A copies with the same
benchmark settings. I logged the adapters in test mode and used
`--quick Solo` before timing. Both had Page, the bar alone, bar and
bubble and a card at 7.99. On AMD I added a card with one or two inputs
at y = 270 and 750, whole-window strengths around the halving points
and two overlapping whole windows. Three more rounds yielded 63 scene
results. Whole window 7.99 used `--test` on AMD. The other controls used
the regular settings. The [additional measurements](../../docs/performance.md#checking-the-limits-on-amd)
show why 0.8 million weak pixels and a whole window at every strength
from 4 are too broad. The [limits](../../docs/performance.md#proposed-limits)
are proposals for the architect and person. The measured card and
bar cases fit using `Load`. A faster path would be needed for large
live weak blur. The three-pixel experiment fails the quality checks.

#### Checks in the checkout and local WARP copy

I refreshed the WARP copy and checked the sources as in Phase A. The
adapter filter remained the only renderer difference. The screenshot
sources matched. All blur maxima in the Phase A tables above were
unchanged on the respective adapters. Both debug layers ran with zero
messages in each of two frames. Saved references passed.

| Command | Result |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture --no-fail-fast` | 83 passed, 0 skipped each on RTX 5090 and Microsoft Basic Render Driver. Both counter tests passed |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)" --no-fail-fast` | 887 passed, 3 skipped |
| `cargo fmt --all --check` | Passed |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-benches --all-targets --features bench-support -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed |
| `git diff --exit-code -- crates/gpui_renderer_d3d11/src/directx_devices.rs` and `git diff --check` | Passed |

Cargo warned about the existing unused `workspace.package.publish` field.
**Zero existing upstream GPUI lines changed.** Phase B's code changes
are confined to the fork's `glass_backdrop/{blur,count_test,counts}.rs`
and `glass/benches/benches/windows/mod.rs`. Windows only. No commit or
push. GitHub results, the person's example check and approval of the
limits are pending.

### GitHub

The glass job used **Microsoft Basic Render Driver (WARP)** with Direct3D
11.1. All **83 renderer and screenshot tests passed** (19 renderer, 64
screenshot, 0 skipped). The separate GPUI suite passed 565 tests and
skipped 2, for **648 passed and 2 skipped** across the job.

The table gives the largest absolute RGBA channel difference in levels
out of 255 for each blur test. Every Gaussian comparison gave **0 outside
the glass**. The saved references are listed separately from the Gaussian
comparisons in the same row.

| Test | Max | Differences by comparison |
|---|---:|---|
| `blur_at_window_edge` | 1 | Gaussian 1 |
| `blur_flat` | 0 | 0 at all three strengths |
| `blur_paragraph` | 1 | Gaussian 1, saved reference 1 |
| `blur_rectangles` | 1 | Gaussian 1 |
| `blur_strongest` | 4 | Gaussian 4 |
| `blur_zero` | 0 | Sharp image 0 |
| `blur_translucent_edge` | 0 | Red against alpha 0 |
| `blur_translucent_flat` | 0 | 0 at all three strengths |
| `cached_blur` | 1 | Gaussian 1 |
| `mixed_apart_1x` | 3 | Panes A–F 3, 1, 0, 2, 3, 1. Solo crops 0 |
| `mixed_apart_2x` | 3 | Panes A–F 3, 1, 0, 2, 3, 1. Solo crops 0 |
| `mixed_close_1x` | 3 | Panes A–F 3, 1, 0, 2, 2, 1. Solo crops 0 |
| `mixed_close_2x` | 3 | Panes A–F 3, 1, 0, 2, 3, 1. Solo crops 0 |
| `glass_position` | 4 | Overlap 0 at both scales. Gaussian 2 and 2 at 1×, 3 and 4 at 2× |
| `page_motion` | 3 | Gaussian 2 at 1× and 3 at 2×, shifted blur 1, sharp 0 |
| `page_motion_1x` | 4 | Gaussian 4, shifted blur 2, sharp 0 |
| `page_motion_2x` | 4 | Gaussian 4, shifted blur 2, sharp 0 |
| `strength_transitions` | 4 | At thresholds 8, 16 and 32 at both scales, Gaussian just below 1, 2, 2 and just above 3, 4, 4. Direct jumps 2, 2, 3 |
| `blur_after_neighbor` | 1 | Gaussian 1 |
| `blur_before_neighbor` | 1 | Glass alone 1, composite 0 |
| `blur_in_layer` | 1 | Glass alone 1, composite 0 |
| `blur_under_solid` | 1 | Glass alone 1, composite 0 |
| `blur_under_text` | 1 | Glass alone 1, composite 0 |
| `small_grid_position` | 2 | All overlaps 0. Gaussian in the interior and at the left, right, top and bottom edges 2, 2, 2, 1, 1 at 1× and 1 throughout at 2× |
| `tiny_panes` | 1 | Both sizes at both scales 1 |
| `blur_on_blur` | 2 | Bar 2, label composite 0, bubble 1, saved reference 2 |
| `blur_stack` | 2 | Panes 1–3 gave 2, 2, 1 |

## Review
### Phase A

**GO**

I read the diff and ran everything in my own copies under `target/review-36`, on
the RTX 5090, on WARP and on the AMD chip. The code follows the plan and my six
points. The saved references pass, and no file of GPUI itself changed.

| Check | Result |
|---|---|
| Renderer and screenshot tests | 83 passed, 0 skipped, on the RTX and on WARP |
| Largest differences | On both devices the same as the tables in "Result". Inside the glass at most 4, outside always 0. The place of the glass and flat colours give 0 |
| Saved references | Unchanged, and they pass. `blur_paragraph` 1 level, `blur_on_blur` 2 levels, limit 4 |
| Debug layer | Active on both devices, 0 messages in both frames |
| Files | All under `glass/`, or the fork's own `glass_backdrop/` and `glass_blur.hlsl`. None of them exists on `main`. `directx_devices.rs` has no changes |
| Test limits | Only the three that the task allows. No scene was adjusted to pass |

**The deliberate mistakes.** I made each one again, in my own way, and ran all 83
tests on the RTX each time. Without a mistake the same build passes.

| Mistake | Failing tests | What caught it |
|---|---:|---|
| Grid starts at the glass | 4 | `first_halving_origin`, `glass_position`, the counts, and `small_grid_position` with a difference of 1 in all 70 comparisons |
| Edge repeated in the small copies | 3 | `small_grid_position`: 25 to 96 levels at every edge. Also `first_halving_origin` and the counts |
| Strength not reduced | 1 | Only `blur_pass_instances`, as expected |
| One halving too few | 4 | `blur_pass_instances`, `first_halving_origin` and both count tests. No picture test, as expected |
| One halving too many | 19 | `blur_pass_instances` and many pictures |
| Extra: a pass reads the texture it draws to (trap 5) | 19 | `backdrop_debug_layer` and many pictures |

For the simplest version of step 1 I did not build it again. The saved log shows the
same 27 passed, 3 failed and numbers as "Result".

**How long the tests take.** On WARP on this PC, one test at a time as on GitHub:

| Test | Seconds |
|---|---:|
| `page_motion_2x` | 16.5 |
| `page_motion_1x` | 16.4 |
| `small_grid_position` | 6.4 |
| `strength_transitions` | 6.3 |
| `page_motion` | 6.0 |
| `mixed_apart_2x`, the slowest one that is not about motion | 2.6 |
| All 83 together | 71 |

- **Splitting the test was right.** The slowest one may now be 3.6 times slower on
  GitHub before it reaches 60 seconds.
- **Fewer processor threads do not matter much, a slower processor does.** The time
  goes into the Gaussian on the CPU, which uses one thread. With 4 threads instead
  of 32, `page_motion_2x` took 16.8 seconds.
- Two of my runs with 4 threads waited 7 and 18 seconds longer without using the
  processor. It did not come back in three more runs. I found no cause.
- **I have no times from GitHub.** The person can check this before the push: open
  the last green GitHub run and find the time of `mixed_apart_2x`. If it is above
  about 9 seconds there, the two motion tests will probably fail on time. Then split
  them by strength first. Do not raise the 60 seconds.

### Phase B

**CHANGES**

Only the text of `performance.md` and one line in "Result" need work. The code, the
tests and the measurements are good and do not have to be repeated.

#### What to change

1. **Give the strengths in "Live use" in device pixels.** The renderer only knows
   device pixels: the window multiplies the strength by the scale before it stores
   it. The table now only has logical strengths at 2×, and those are wrong at any
   other scale. Example: a strength of 10 at 1.5× is 15 device pixels. The table
   allows it over the whole window ("8 through 20"), but on a 3840 × 2160 screen it
   is almost as slow as 7.99 at 2×, which took 19.6 ms. Put device pixels first, and
   the logical values next to them:

   | Device pixels | At 2× | At 1.5× | At 1× |
   |---|---|---|---|
   | Up to 7 | Up to 3.5 | Up to 4.67 | Up to 7 |
   | Above 7, below 8 | Above 3.5, below 4 | Above 4.67, below 5.33 | Above 7, below 8 |
   | 8, below 16 | 4, below 8 | 5.33, below 10.67 | 8, below 16 |
   | 16 through 40 | 8 through 20 | 10.67 through 26.67 | 16 through 40 |

   Give every area in copied device pixels too, also for "card-sized".

2. **Add an area limit for 8 to 16 device pixels.** The table says that a card fits
   and that the whole window does not. It says nothing about the sizes between, such
   as a side panel or half the window. I measured those on the AMD chip, in one
   round, with the page included:

   | Pane at 2× | Strength at 2× | Copied | Median | p95 | Max |
   |---|---:|---:|---:|---:|---:|
   | 960 × 540 | 7.99 | 2,219,904 | 6.75 ms | 6.91 ms | 7.79 ms |
   | 1920 × 540 | 4 | 4,239,360 | 7.55 ms | 7.94 ms | 9.06 ms |
   | 1920 × 540 | 6 | 4,285,440 | 9.40 ms | 9.54 ms | 10.19 ms |
   | 1920 × 540 | 7.99 | 4,331,520 | 11.30 ms | 11.42 ms | 12.16 ms |

   I propose **2,200,000 copied device pixels** in normal use (8.3 ms). Up to
   4,300,000 fits the 16.7 ms of the worst case. You may use my numbers if you say
   that they are the architect's and come from one round.

3. **The restart was not a crash.** Windows logged a normal restart from the Start
   menu, under the person's own account, at 01:57:12 (System log, User32, event
   1074). The last line of the interrupted run is from 01:57:11. There is no crash
   report. So nothing suggests that the benchmark or the driver caused it. Replace
   "The cause of the interruption is unknown" in "Result".

#### What I checked

| Question | Result |
|---|---|
| Were the counts worked out by hand? | Yes. The sums are in the comments of `count_test.rs`. I calculated all 28 glass scenes again from the sizes alone, without the Rust code: every copied area and read count is right |
| Can the count test fail? | Yes. Counting 1 read instead of 4 when drawing back fails at card 10 |
| Are the budgets of 98 and 30 right? | Yes. My highest values for the card are 98.00 below 8 device pixels and 29.41 above |
| Was the AMD chip used? | Yes. The logs of all AMD builds name it. From the raw data I get the same 99.1% busy, and nothing on the RTX. The person saw it in Task Manager. My own AMD run gave the same medians within 0.01 ms |
| Is `get_adapter` unchanged? | Yes. The filter is only in the temporary copies |
| Was something slow left out, or judged on the RTX? | No. All 14 scenes are there for both cards. The slow whole windows are in the table and named under "What does not fit". The limits come from the AMD chip |
| Do the tables match the logs? | Yes. I calculated the medians, ranges, p95 and maximum on the graphics card again for every run, and compared them with the tables |
| Do the limits follow from the measurements? | Yes, except points 1 and 2. Lowering my 800,000 to 760,000 and 665,000 is right, and so is starting the whole window at 16 device pixels instead of 8 |
| Keep 4 pixels instead of 3? | Yes. The logs show 7 levels at strength 24 with 3 pixels, on both cards |

My own look at the load of the graphics cards listed the benchmark only under the
AMD chip, but showed 0% there. So it proves the card, and not how busy it was.

| Command | Result |
|---|---|
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)" --no-fail-fast` | 887 passed, 3 skipped |
| `cargo fmt --all --check` and `git diff --check` | Passed |
| Clippy for the renderer, the benchmark and the screenshot tests | Passed |

#### Still open

- The tests on GitHub, with their numbers. Only possible after the push.
- The person approves the limits, after points 1 and 2.

The person checked the example window: "All looks normal/as expected".

After these changes I only need to read the text again.

### Phase B, second review

**GO**

I read the new text and compared every number in it with the measurements. No code
changed since the first review, so I did not run the tests again.

| Point | Result |
|---|---|
| 1. Strengths in device pixels | Done, with the logical values at 2×, 1.5× and 1×. All areas are in copied device pixels |
| 2. Limit for 8 to 16 device pixels | Done: 2,200,000 in normal use and 4,300,000 for the worst case. The text says that I measured this in one round |
| 3. The restart | Corrected in "Result" |

One thing to remember when using the limits: each row assumes that all glass in the
frame is in that row. A frame may not use the full area of two rows at once. This
does not need a change now.

Still open: the person approves the limits, and the tests must pass on GitHub.
