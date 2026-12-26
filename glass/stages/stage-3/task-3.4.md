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
- [x] All tests of steps 1 to 5 pass on this PC, on WARP on this PC and on
      GitHub. "Result" gives the largest difference of each.
- [x] Each of these mistakes makes a test fail. "Result" names it. Undo each.
  - every pane uses the strength of the first one;
  - a pane's reads may go past its own part of the texture;
  - the bubble is copied before the bar is drawn.
- [x] Every new test shows that it can fail, as the stage `README.md` asks.
- [x] The person has done the four steps above.
- [x] `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes.
- [x] `cargo fmt --all --check`, and clippy for the crates that changed.
- [x] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [x] "Result" lists every changed line in GPUI's existing files. I expect none.

---

## Plan

I expect **no renderer change**. `draw_backdrops` already copies, blurs with
that pane's strength and draws before proceeding. Both blur passes use
`Captured.size` for the viewport and sample limits, even when `Scratch` is
larger. I'll test that code as it stands. If a clean test exposes a fault,
I'll reproduce it before fixing it and describe the fix in Result.

### Captures and comparisons

Add scenes under `glass/screenshot-tests/src/scenes/blur/`. Keep every set
of captures in one window on one device via `OracleViews`. Use the independent
`oracle::gaussian` on the **full input image**, giving it device-pixel ranges
and logical σ times scale. Insert its crop into a clone of the input. Check
dimensions and print the largest absolute RGBA channel difference for each
region, scale and comparison. Allow 2 inside the pane and 0 outside, with
no exceptions. Use exact comparisons for zero blur and the properties below.
Keep existing limits and tests intact.

### Six strengths and their batches

Put the table in a test-only fixture beside `scene/glass_backdrop.rs`.
Include it by path in the screenshot tests and in the unit test in
`crates/gpui/src/scene/glass_backdrop.rs`, with no public API. At both
1× and 2×, paint in row order, all bottom edges at y = 128. The windows are
780 × 128 and 627 × 128 logical pixels. The sharp pane has 32 px of caller
reach so its read area too can overlap its neighbours' margins without
touching their visible pixels. The other panes have zero extra reach.

| Pane | σ | Width × height | Apart x | Close x | Total reach at 1× / 2× in device pixels |
|---|---:|---|---:|---:|---|
| A | 20 | 112 × 96 | 16 | 16 | 60 / 120 |
| B | 3 | 36 × 24 | 208 | 192 | 9 / 18 |
| C | 0 | 44 × 32 | 324 | 264 | 32 / 64 |
| D | 11.8 | 80 × 72 | 448 | 369 | 36 / 71 |
| E | 10 | 64 × 56 | 608 | 501 | 30 / 60 |
| F | 3.5 | 28 × 20 | 752 | 599 | 11 / 21 |

Paint a black page with a vertical white block through the right half of
each pane, extending to the bottom. Paint all quads before any glass in
one canvas. B immediately follows A. Its copy is only 54 × 33 at 1× and
has no bottom margin. Below its bright half the reused horizontal texture
still holds dark pixels from A. F also touches the right edge.

- **Batch test, no screenshots.** Insert the same quads and backdrops into
  `Scene` with scaled bounds, window mask, zero offsets and scaled caller
  reach plus `blur_reach`. Check the table's reaches and pairwise
  `read_bounds()` intersections. Neither layout lets any read touch another
  visible pane. The 80 px gaps separate all reads. Close gaps of 64, 36,
  61, 52 and 34 make only consecutive reads overlap at both scales.
  Assert paint orders before `finish()`, then check pane identities and
  actual `PrimitiveBatch::Backdrops` ranges from `batches()`. Expect six
  orders of 1 and one range `0..6` in the apart layout. In the close layout
  expect orders 1 through 6 and six singleton ranges from `0..1` through
  `5..6`. Temporarily ignore reach in ordering, then separately merge
  different orders as before 2.6. Force singleton batches to break the
  apart case.
- **Together and alone, both layouts and scales.** Capture the complete
  page with A–F, the identical sharp page P without glass, and six images
  of P with just one pane each. Capture P again before each solo draw to
  release scratch. For each solo image check its pane against the Gaussian
  of P, and the rest against P exactly. No earlier pane contributes to
  another's crop. Build the exact expected group from P with the six
  measured solo crops inserted. Use `screenshot_against_oracle` to require
  zero changed pixels over the entire group, including gaps. This gives
  every grouped pane the same Gaussian bound as its solo check.
- Assert that each nonzero CPU crop differs from sharp by more than 2
  levels and that a σ 3 blur of C would also exceed 2. Temporarily use
  the first **scene** pane's σ for every draw, including across batch
  boundaries. Separately clamp taps in
  `glass_blur.hlsl` to texture capacity instead of the current copy.
  Require the group comparison to catch the stale edge on B. Also perturb
  one gap pixel by one level to verify the exterior check.

### Position and movement

Use contrasting solid blocks with horizontal and vertical edges, no text,
at 1× and 2×. Specify the following coordinates in device pixels and
divide by scale for painting. Use σ 10 logical px and a 384 × 288 device
window. Check each blurred capture against its own sharp page as above
so returning the sharp page twice cannot pass.

- **Moving glass.** Capture the fixed page alone, then with only a
  208 × 144 pane at (64, 64), then with only a 200 × 120 pane at (81, 75).
  Compare every pixel of the intersection at identical window coordinates,
  including its edges, exactly. Put both kinds of edge in the intersection.
  Verify that comparing one column out differs. Temporarily shift the
  second pane's sampling origin by one device pixel and confirm the exact
  overlap check itself fails.
- **Moving page.** Keep the first pane fixed. Capture the page at x offsets
  0 and +1, each without and with the pane. Move every block, keeping
  edges well inside the window. Verify the sharp translation. Compare
  blurred (x, y) before to (x + 1, y) after, with both points inside the
  pane inset by one pixel. Use a named `PAGE_MOTION_LIMIT` of 0. Require
  an unshifted comparison to exceed the limit. Temporarily move the page
  two pixels in both second captures so their Gaussian still agrees but
  the one-pixel comparison fails.

### Glass on glass

Use the 720 × 288, 1× geometry and bundled paragraph of `glass_stack.rs`.
For every order check below compute the right and deliberately wrong CPU
Gaussians. Print the maximum and require **at least 100 compared glass
pixels differing by at least 40 levels** in some channel. Adjust contrast
or placement until each control passes. Keep these assertions in the tests.

**`blur_on_blur`.** Use the existing bar and bubble rectangles, σ 10 and
3 respectively. Put a high-contrast vertical edge under their overlap
left of the label. Give “Glass bar” an opaque dark backing inside the bar,
partly covered by the bubble, with all text contained on it.

1. Capture P (paragraph and contrast shapes only), L (P plus label and
   backing only), and B (P plus blurred bar only). Check B against the
   Gaussian of P. The wrong input L would put the label in the bar's
   copy. Count only exposed bar pixels outside the backing for this check.
2. Capture BL (P, bar, label, no bubble). Require exact B everywhere
   except the opaque label rectangle, where it must equal L, ink included.
   Check that the bubble covers some ink. This checks the bar in BL
   without filtering the later label or excusing the whole text area.
3. Capture the final P, bar, label, bubble. Use `screenshot_blur` with
   the Gaussian of **actual BL** inside the bubble and exact BL outside.
   Compare against the wrong Gaussian of L, keeping the label identical
   so only the bar's blur accounts for the difference. Also use the
   Gaussian of B as a wrong bubble to prove the label contributes.
   For the early-copy fault, use a temporary renderer copy. Capture the
   bubble before drawing the bar, keep its texture in separate scratch
   and use it at the normal bubble draw. Leave BL
   and the final exterior intact. Require failure inside the bubble.

Save only `blur_on_blur.png` after the pixel checks pass. Set
`GLASS_UPDATE_REFERENCES=1` for that exact test only, clear it in
`finally`, inspect the PNG after the expected write failure and rerun
with updates off. Use the existing strict 4-level blurred reference check.

**Three panes.** Use the three staggered rectangles from `Glass::Stack`
with σ 20, 8 and 3. Put strong edges in both successive overlaps, including
one under panes two and three beyond the first. Capture P (page only),
P1, P12 and P123, each adding just the next pane. Check each against the
Gaussian of the preceding real capture and require exact equality outside
the new pane. For pane two use P as the wrong input, for three use P1.
Also check that the first blur changes the sharp page. Temporarily omit
each predecessor in turn in the affected capture alone. Require a failure
inside the receiving pane in each case, even if the exterior also fails.

### Cached pane

Follow `solid_rectangles.rs` at 2× with a 192 × 112 parent and a fixed
cached child painting only a σ 3.5 pane over a wide contrasting stripe.
Frame one has a purple stripe. Change it to yellow and notify only the
parent. Assert parent/child render counts (1, 1) then (2, 1). Read frame
two with `cx.capture_screenshot` immediately as in `screenshot_after_update`,
without another draw. Add a small blur variant in `screenshot.rs` to use
`check_blur` on that image. Capture the two stripe pages without glass
in the same window. Expect the Gaussian of yellow inside and exact yellow
page outside. Use purple as the wrong input with the 100-pixel/40-level
check. Temporarily drop blur on replay, then separately bypass caching
to fail the pixel and render-count checks respectively.

### Example window

- In `examples/backdrop.rs` create and focus a `FocusHandle` on opening
  and `track_focus` on the full-window root. Use `on_key_down` with
  `KeyDownEvent`. Space toggles blur and M toggles motion, ignoring held
  repeats for both. Up adds 0.5 px and Down subtracts 0.5 px, allowing
  repeats. Store 0–40 half-steps, initially 20 with blur on. Clamp after
  each step and preserve the selected strength across toggles.
- Use `on_scroll` with `ScrollEvent`. Take one step per nonzero vertical
  wheel event by sign, positive up, since Windows can send several lines
  per notch. Accumulate precise pixel deltas in line-height increments,
  retaining the remainder. Ignore horizontal motion. Use the same strength
  update as the arrows. Refresh the title and notify on changes.
- Keep click toggling the stored 0/8 px horizontal offset and keep the
  mouse-following bubble clamped as today. With blur on use
  `paint_blurred_backdrop` at the selected and half strengths (initially
  10 and 5), even at zero. With blur off use the existing
  `paint_backdrop_with_offset` path and 16 px reach for both. Keep the
  outlines, label, badge and paint order. Show on/off, both selected
  strengths including quarter steps, and the offset marked inactive
  while blurred.
- M starts one `window.on_next_frame` callback chain with a weak view
  handle and a pending flag. Clear the flag on delivery, check motion is
  still enabled, advance a signed integer by one device pixel, notify
  and schedule once more. Reverse at bounded endpoints without jumping.
  Stop in place and resume without duplicate callbacks. Input redraws
  never advance the page. Divide displacement by the current
  `window.scale_factor()` for the horizontal position of the paragraph
  and coloured rectangles only. Keep the bar and its children stationary
  relative to the window. Document the controls in the screenshot README.

### Verification on Windows

Run focused tests first. Make each deliberate fault separately in a
temporary copy, record the failing test and numbers, then undo it before
the next. Run the clean checks in Done when from Developer PowerShell,
including clippy with `--locked --all-targets -- -D warnings` for `gpui`
and `glass-screenshot-tests`. Verify the hardware log names the RTX 5090.
Run `git diff --check` and inspect `git diff --unified=0 -- crates` for
the line list in Result. Only the fork's scene tests should change there.

For **local WARP**, copy the clean renderer to `target/glass-warp-34/renderer`,
reuse the local 3.3 temporary workspace manifest, seed its lock from the
root lock and point a new `warp.toml` Cargo `paths` override at that copy.
Apply the 3.3 adapter filter only in the copy's `directx_devices.rs`.
Check with `git diff --no-index` that this is the only difference.
With reference updates off, use the same commands as 3.3 in a fresh shell.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
$env:CARGO_TARGET_DIR = (Resolve-Path target).Path
cargo test --locked --offline --config target/glass-warp-34/warp.toml -p glass-screenshot-tests -- --nocapture --test-threads=1
cargo test --offline --manifest-path target/glass-warp-34/Cargo.toml -p gpui_renderer_d3d11 -- --nocapture --test-threads=1
```

Verify Cargo selected the copy and both logs name **Microsoft Basic Render
Driver**. The batch test runs in the regular GPUI suite and uses no device.
Record each maximum and control count separately for hardware, local WARP
and GitHub when its log is available. Stop and report any WARP limit
failure. Leave the four visual checks and reference approval to the person.

## Plan review
**GO**, with the six points under "While building". They are part of the plan now
and need no new one. The first is a real mistake in the plan: Space would also
move the offset.

I built the planned tests in a temporary copy of the repository and ran them on
this PC's graphics card and on WARP. All passed on both, and the renderer needed
no change. The code is mine, so your numbers can differ a little. I did not build
the new example window, and did not run clippy, the format check, the workspace
tests or GitHub. Nothing in this repository changed except this section.

### The six questions

**1. A small weak pane after a large strong one catches old pixels: yes.** I let
the blur read up to the size of the texture instead of the size of the copy. Every
"alone" picture stayed right, and all four "together" pictures failed. The largest
difference per pane at 1x, the same in both layouts, and at most 8 more at 2x:

| Reads may go too far | A | B | C | D | E | F |
|---|---:|---:|---:|---:|---:|---:|
| Both ways | 0 | 107 | 0 | 25 | 58 | 175 |
| Only down | 0 | 107 | 0 | 25 | 58 | 113 |
| Only to the right | 0 | 0 | 0 | 0 | 0 | **113** |

So B proves only the second step of the blur. **F, at the right edge, is the only
pane that proves the first.** Keep it there.

**2. The panes lie outside each other's area read: yes,** in both layouts and at
both scales. I checked all pairs. The reaches in the table are right. Apart, no
two areas read touch: orders 1, 1, 1, 1, 1, 1 and one batch. Close, only
neighbours' areas read overlap, and none reaches a visible pane: orders 1 to 6 and
six batches.

**3. `blur_on_blur` proves that the bubble saw the bar: yes.** The bar with the
label is exactly the bar without it plus the label, 0 levels. The final picture
differs by 1 inside the bubble and 0 outside. The wrong pictures:

| Wrong picture | Pixels of 40 or more | Largest |
|---|---:|---:|
| Bar that saw the label, outside the label | 2905 | 107 |
| **Bubble that saw the label but not the bar's blur** | 2756 | 79 |
| Bubble that saw the bar but not the label | 2866 | 226 |
| Second of the three panes, without the first | 4404 | 57 |
| Third, without the second | 1323 | 63 |

I used a black block from x = 488 to 524 on the light page. 57 is not far above 40,
so keep the edges in the stack black on nearly white.

**4. The moving page uses solid shapes: yes,** and no text. The sharp page and the
blur both moved by exactly 1 pixel, 0 levels, at 1x and 2x, on both devices. The
two positions of the glass also gave 0 levels.

**5. The three deliberate mistakes are caught: yes.**

| Mistake | New tests that fail |
|---|---|
| Every pane uses the first strength | All four "together" pictures, `blur_on_blur`, the stack |
| Reads past its own part of the texture | All four "together" pictures, and nothing else |
| The bubble is copied before the bar is drawn | `blur_on_blur`, the stack |

I also broke the batches. Order without the reach, all panes in one batch, and
every pane in its own batch each fail the batch test, and none of them fails a
picture. So that test is needed, as the task says.

**6. The example with the blur off works as before: not yet.** The drawing does:
same call, same 16 px, same order. The keys do not. See point 1.

### While building

1. **Space also clicks.** GPUI turns Space and Enter into a click on a focused
   element that has `on_click` (`crates/gpui/src/elements/div.rs`, line 3137).
   The root gets the focus in this plan, so releasing Space would also switch the
   offset, and so would Enter. I tried it: one press of Space gave one key press
   and one click. Return early from the click handler when `event.is_keyboard()`.
2. **A page that moves can tremble by itself between 1x and 2x.** I moved the
   example's paragraph and rectangles 47 times by 1 device pixel, without glass:

   | Scale | Steps that were not exactly 1 pixel, window 840 / 841 wide |
   |---|---|
   | 1x and 2x | 0 / 0 |
   | 1.25x | 27 / 28 |
   | 1.5x | 0 / 47 |
   | 1.75x | 16 / 17 |

   That is rounding of positions, not the blur. Say in the screenshot `README.md`
   that M must be judged at 100% or 200%. Do not change GPUI for it.
3. **Use black and white in the moving page.** At 2x the blur is so soft that the
   unshifted picture differs by only 5 levels, and by 10 at 1x. With less contrast
   that control fails as soon as task 3.6 sets the limit to 3.
4. **Break the renderer too for "position" and "movement".** Moving the page by two
   pixels already fails your check of the sharp page, so the blur is never compared.
   Skip that check for this one experiment. Also make this mistake: in
   `glass_blur.hlsl`, round `pixel` down to an even number. That is what smaller
   copies can get wrong. It gave me 20 levels for position and 10 for movement.
5. **Put at least one edge of the stripe well inside the cached pane.** If the
   stripe is wider than the pane, a lost blur changes nothing. With both edges
   inside, dropping the blur on replay gave 109 levels.
6. **Two small things.** With the blur on, pass a reach of 0: the blur adds its
   own. And add `blur_on_blur` to the list of full test names under "Update one
   reference" in the screenshot `README.md`.

### Checked as well

- Every pane alone differs from the Gaussian by at most 1 level, also strength 20
  at 2x, on both devices.
- Without any blur, all nine picture tests fail.
- `on_scroll`, `ScrollEvent`, `on_next_frame` and `track_focus` exist in this
  checkout. The wheel does send several lines per notch, so one step per event is
  right.
- `blur_on_blur.png` is the second blurred reference. The stage allows three.

## Result

### What changed

I found no renderer fault. The renderer and shaders are unchanged. I added
one GPUI scene test and nine Windows screenshot tests. The scene and the
mixed screenshots share the six rectangles in `scene/glass_backdrop/layout.rs`.
The cached test reads the second frame through the same helper as
`screenshot_after_update`. The parent and child rendered (1, 1) times
before the stripe changed and (2, 1) times afterwards.

The example starts with blur on at 10 and 5 px. Space switches blur, the
arrows and wheel adjust strength, and M starts or pauses the page. A pending
frame flag prevents duplicate steps. Only the paragraph and coloured blocks
move. Blurred draws use zero extra reach. The sharp path keeps 16 px and
the mouse-controlled 0/8 px offset. The click handler ignores keyboard
clicks. The screenshot README documents the controls, the 100% or 200%
scale check for M and the full reference test name.

### Measurements on Windows

Both the NVIDIA GeForce RTX 5090 and Microsoft Basic Render Driver (local
WARP) reported Direct3D 11.1. Numbers are maximum absolute RGBA channel
differences. Every Gaussian comparison had **0 outside**. The mixed rows
list inside maxima in paint order A–F (σ 20, 3, 0, 11.8, 10, 3.5).
On both devices all four complete groups matched the page assembled from
the six solo crops exactly, including all gaps.

| Test and comparison | RTX 5090 | Local and GitHub WARP |
|---|---|---|
| `mixed_apart_1x` | 1, 1, 0, 1, 1, 1 | 1, 1, 0, 1, 1, 1 |
| `mixed_apart_2x` | 1, 1, 0, 1, 1, 1 | 1, 1, 0, 1, 1, 1 |
| `mixed_close_1x` | 1, 1, 0, 1, 1, 1 | 1, 1, 0, 1, 1, 1 |
| `mixed_close_2x` | 1, 1, 0, 1, 1, 1 | 1, 1, 0, 1, 1, 1 |
| `glass_position`, overlap at 1× / 2× | 0 / 0 | 0 / 0 |
| Both positions against Gaussian, 1× / 2× | 1 / 2 each | 1 / 2 each |
| `page_motion`, sharp and blurred translation at 1× / 2× | 0 / 0 each | 0 / 0 each |
| Both frames against Gaussian, 1× / 2× | 1 / 2 each | 1 / 2 each |
| `blur_on_blur`, bar / exact label composite / bubble | 1 / 0 / 1 | 1 / 0 / 1 |
| [Saved bubble reference](../../screenshot-tests/references/blur_on_blur.png) | 0 | 1 on 6,028 pixels |
| `blur_stack`, panes 1 / 2 / 3 | 1 / 1 / 1 | 1 / 1 / 1 |
| `cached_blur`, replay against the new page | 1 | 1 |

`mixed_blur_batches` is device independent. At 1× and 2×, apart gave orders
1, 1, 1, 1, 1, 1 and one range `0..6`. Close gave orders 1 through 6 and
six singleton ranges in paint order. Only consecutive read areas intersected
in the close layout. No read intersected another visible pane in either layout.

For both motion tests the deliberately misaligned comparison differed by
11 levels at 1× and 6 at 2× on both devices. For drawing order, each cell
below gives the count differing by at least 40 levels and the maximum
difference between the right and wrong CPU Gaussians. Each count must
reach 100.

| Wrong input | RTX count / max | Local and GitHub WARP count / max |
|---|---:|---:|
| Bar saw the label early, counting exposed glass only | 2,830 / 107 | 2,830 / 107 |
| Bubble missed just the bar's blur, label retained | 2,757 / 79 | 2,756 / 79 |
| Bubble missed the label | 3,158 / 226 | 3,158 / 226 |
| Second pane missed the first | 2,284 / 58 | 2,283 / 58 |
| Third pane missed the second | 1,079 / 59 | 1,079 / 59 |
| Replayed pane saw the old purple stripe | 11,520 / 138 | 11,520 / 138 |

### Reference and deliberate failures

I ran these focused checks in Developer PowerShell. All pixel checks passed
on the unmodified renderer. Only the missing PNG failed. I then generated
just that reference. The write failed the test as intended. I inspected the
720 × 288 image and saw the blur over the paragraph and the left part of
the label, with the right part of the label sharp. The rerun with updates
off matched exactly. No existing reference or tolerance changed.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
cargo nextest run --locked -p gpui --no-capture mixed_blur_batches
cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast -E "test(blur::mixed::) | test(blur::motion::) | test(blur::stack::) | test(blur::cached::)"
try {
    $env:GLASS_UPDATE_REFERENCES = "1"
    cargo nextest run --locked -p glass-screenshot-tests --no-capture -- --exact scenes::blur::stack::blur_on_blur
} finally {
    Remove-Item Env:GLASS_UPDATE_REFERENCES
}
cargo nextest run --locked -p glass-screenshot-tests --no-capture -- --exact scenes::blur::stack::blur_on_blur
```

I used a working-tree copy in `target/glass-faults-34` on the RTX. I ran
the batch or screenshot command above, narrowing the latter to the affected
module or test for individual faults. Each fault produced a failing test
(nextest exit 100). I restored the source after each run. I verified with
`git diff --no-index` that the renderer, GPUI source, screenshot test source
and example in that copy matched the clean files again.

| Temporary mistake | Failing tests and measured differences |
|---|---|
| **Use the first scene pane's σ for every pane** | All four mixed groups, 207 at 1× and 208 at 2×. `blur_on_blur` 98 and `blur_stack` pane two 55. |
| **Clamp to texture capacity** | All four groups, 175 at 1× and 183 at 2×. Solo images still passed. In the apart images B differed by 107 / 115 and F by 175 / 183 at 1× / 2×. |
| Horizontal or vertical overread alone | Horizontal failed `mixed_apart_1x` by 113. Vertical failed `mixed_close_1x` by 113. |
| **Copy the bubble before drawing the bar** | I kept the early copy in a separate texture until its normal draw. `blur_on_blur` failed by 226 inside, 0 outside. `blur_stack` pane two failed by 58 inside, 0 outside. |
| Copy pane three before pane two | `blur_stack` pane three failed by 59 inside, 0 outside. Both earlier stages passed. |
| Ignore reach, merge orders, or split every batch separately | `mixed_blur_batches` failed three times. The second close order was 1 instead of 2, the close ranges merged into one, or the apart range split into six. |
| Change a gap pixel by one level | `mixed_close_1x` reported one changed pixel and failed. |
| Round blur shader coordinates down to even pixels | `glass_position` failed by 21 and `page_motion` by 11 at 1×. |
| Shift just the second copy origin by one pixel | `glass_position` failed by 11. |
| Move the page two pixels with the sharp assertion disabled | The blurred translation in `page_motion` failed by 11. |
| Drop blur during replay or bypass caching | `cached_blur` failed by 109 inside, 0 outside, or reported render counts (2, 2). |
| Bypass all blurs | All nine screenshot tests failed. Mixed A differed by 189 / 190 at 1× / 2×, both motion tests by 186, bar by 204, first stack pane by 216 and replay by 109. |

I also ran `cargo test --locked --offline -p glass-screenshot-tests --example backdrop -- --nocapture`
with a temporary GPUI input test in that copy. Simulated Space and Enter
presses and releases, a mouse click, arrow keys, a three-line wheel event,
both strength limits and M stop/resume passed. Disabling the keyboard click
guard made Space also set the offset, failing the test. I removed the
temporary test and restored the guard.

### Clean checks

| Command | Result |
|---|---|
| `cargo build --locked -p glass-screenshot-tests --example backdrop` | Passed |
| `cargo nextest run --locked -p gpui -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 638 passed, 2 skipped |
| `cargo fmt --all --check` | Passed |
| `cargo clippy --locked -p gpui --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed after expressing the zero motion limit as an inclusive range |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 877 passed, 3 skipped |
| `git diff --check` | Passed |

For WARP I copied the renderer to `target/glass-warp-34/renderer`, used
the 3.3 temporary workspace manifest and seeded its lock from the root lock.
`git diff --no-index` showed only the adapter filter in the copy of
`directx_devices.rs`. Cargo warned about a duplicate package and selected
the copy via the temporary `paths` override. The screenshot log and the
renderer's adapter query both named Microsoft Basic Render Driver.

```powershell
$env:RUST_LOG = "gpui_renderer_d3d11::directx_devices=info"
$env:CARGO_TARGET_DIR = (Resolve-Path target).Path
cargo test --locked --offline --config target/glass-warp-34/warp.toml -p glass-screenshot-tests -- --nocapture --test-threads=1
cargo test --offline --manifest-path target/glass-warp-34/Cargo.toml -p gpui_renderer_d3d11 -- --nocapture --test-threads=1
```

WARP passed **59 screenshot tests and 14 renderer tests**. I repeated
the screenshot command after the lint fix with the same measurements.
The debug layer was active on both devices with zero messages in both
frames. All 27 exact image comparisons had zero changed pixels on both.
Cargo still warns about the unused workspace publish field.

I tested Windows only. The person recorded the visual checks and reference
approval under [Person's notes](#persons-notes).

### GitHub screenshot results

The supplied GitHub log for 26 December 2026 reports **59 passed, 0 skipped**
in 46.520 seconds on Microsoft Basic Render Driver (WARP), Direct3D 11.1.
The nextest run ID was `b510b144-6438-43dc-9aed-98afe3f9986e`.

```powershell
cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast
```

All nine new screenshot tests matched local WARP, including every maximum
and wrong-input pixel count in the two tables above. All 27 exact image
comparisons had zero changed pixels. The largest Gaussian difference was
2 levels inside the glass and 0 outside. Both motion tests reached 2 at
2× while their overlap and one-pixel translation checks remained exact.
`blur_on_blur.png` differed by at most 1 level on 6,028 pixels.

This log covers only `glass-screenshot-tests`. It does not show the
GitHub result for `mixed_blur_batches`, which runs in `gpui`.

### Changed lines in existing GPUI files

Zero lines in upstream GPUI files. The only existing file changed under
`crates/` is the fork's `scene/glass_backdrop.rs` with 79 test-only
additions. The shared fixture `scene/glass_backdrop/layout.rs` is new.

<details>
<summary>Complete output of <code>git diff --unified=0 -- crates</code></summary>

```diff
diff --git a/crates/gpui/src/scene/glass_backdrop.rs b/crates/gpui/src/scene/glass_backdrop.rs
index 35b79d3c..8f60bc68 100644
--- a/crates/gpui/src/scene/glass_backdrop.rs
+++ b/crates/gpui/src/scene/glass_backdrop.rs
@@ -73,0 +74,3 @@ impl From<Backdrop> for Primitive {
+#[cfg(test)]
+mod layout;
+
@@ -175,0 +179,76 @@ mod tests {
+    #[test]
+    fn mixed_blur_batches() {
+        use crate::PrimitiveBatch;
+
+        for (scale, reaches) in [
+            (1., [60, 9, 32, 36, 30, 11]),
+            (2., [120, 18, 64, 71, 60, 21]),
+        ] {
+            let scaled = |[x, y, w, h]: [u32; 4]| {
+                rect(
+                    x as f32 * scale,
+                    y as f32 * scale,
+                    (x + w) as f32 * scale,
+                    (y + h) as f32 * scale,
+                )
+            };
+            for close in [false, true] {
+                let mut scene = Scene::default();
+                let bounds = scaled([0, 0, layout::width(close), layout::HEIGHT]);
+                let panes = layout::panes(close);
+                scene.insert_primitive(quad(bounds));
+                for pane in panes {
+                    scene.insert_primitive(quad(scaled(pane.block())));
+                }
+                for (pane, reach) in panes.into_iter().zip(reaches) {
+                    let blur = ScaledPixels(pane.sigma * scale);
+                    let copy = BackdropCopy {
+                        bounds: scaled(pane.bounds),
+                        content_mask: ContentMask { bounds },
+                        reach: ScaledPixels(pane.extra as f32 * scale) + blur_reach(blur),
+                    };
+                    assert_eq!(copy.reach, ScaledPixels(reach as f32));
+                    scene.insert_primitive(Backdrop {
+                        order: 0,
+                        copy,
+                        blur,
+                        drawing: BackdropDrawing {
+                            offset: Default::default(),
+                        },
+                    });
+                }
+                for (i, pane) in scene.backdrops.iter().enumerate() {
+                    assert_eq!(pane.order, if close { i as u32 + 1 } else { 1 });
+                    for (j, other) in scene.backdrops.iter().enumerate() {
+                        if i != j {
+                            assert!(!pane.read_bounds().intersects(&other.copy.bounds));
+                            assert_eq!(
+                                pane.read_bounds().intersects(&other.read_bounds()),
+                                close && i.abs_diff(j) == 1
+                            );
+                        }
+                    }
+                }
+                scene.finish();
+                let ranges = scene
+                    .batches()
+                    .filter_map(|batch| match batch {
+                        PrimitiveBatch::Backdrops(range) => Some(range),
+                        _ => None,
+                    })
+                    .collect::<Vec<_>>();
+                println!("{scale}x close={close}: {ranges:?}");
+                if close {
+                    assert_eq!(ranges, [0..1, 1..2, 2..3, 3..4, 4..5, 5..6]);
+                } else {
+                    assert_eq!(ranges.len(), 1);
+                    assert_eq!(ranges[0], 0..6);
+                }
+                for (actual, pane) in scene.backdrops.iter().zip(panes) {
+                    assert_eq!(actual.copy.bounds, scaled(pane.bounds));
+                    assert_eq!(actual.blur, ScaledPixels(pane.sigma * scale));
+                }
+            }
+        }
+    }
+
```

</details>

## Review
**GO.** I found nothing to fix, and nothing is open. GitHub passed on `a9c1a2f4`, the
commit with all the code of this task (run 51972279677). "Result" has its numbers.

The log given to the implementer did not show `mixed_blur_batches`. It ran in the
earlier step `cargo nextest run --locked -p gpui` of the same run, and that step
passed. It uses no graphics device, so it has no differences to report.

I ran the clean checks in this repository. I made the mistakes in a temporary copy
of the working tree, with a switch for each and one for WARP. Checksums of all
changed files were the same before and after.

### Checks I ran

| Check | Result |
|---|---|
| The three packages with `--no-capture` | 638 passed, 2 skipped |
| Workspace without `test_keyboard_mapper` | 877 passed, 3 skipped |
| `cargo fmt --all --check`, `git diff --check`, clippy for `gpui` and `glass-screenshot-tests` | Passed |
| Debug layer on the RTX 5090 | Active, 0 messages in both frames |
| Screenshot tests on WARP, in the copy | 59 passed |

I did not run the renderer's own 14 tests on WARP, because nothing in them or in
the renderer changed. All 27 exact comparisons are 0, 0, 0 on both devices. My
numbers are the same as in "Result", also the pixel counts of the wrong pictures.

### The three deliberate mistakes

| Mistake | New tests that fail, largest difference |
|---|---|
| Every pane uses the first strength | All four `mixed_*` (208), `blur_on_blur` (98), `blur_stack` (55) |
| Reads past its own part of the texture | All four `mixed_*` (183), and no other test |
| The bubble is copied before the bar is drawn | `blur_on_blur` (226), `blur_stack` (58) |

### Every new test can fail

| Other mistake | New tests that fail |
|---|---|
| Too far only to the right, or only down | All four `mixed_*`, by 121 and 120. Each step of the blur is guarded |
| One pane drawn 1 px too wide, only when there are more panes | Both `mixed_*_1x`, 24 pixels in the gap, and both tests in `stack.rs` |
| Third pane copied before the second is drawn | `blur_stack` (59) |
| Second copy 1 px off | `glass_position` (11), and no other test |
| Blur positions rounded down to even pixels | `glass_position` (21), `page_motion` (11) and the other seven |
| Blur lost when a cached view is reused | `cached_blur` (109), and no other test |
| Cached view renders again | `cached_blur`, counts 2, 2 |
| No blur | All nine screenshot tests |
| Order ignores the reach, one batch for all, or one batch each | `mixed_blur_batches`, all three times. The new pictures pass, as expected |

The captures are right: each Gaussian gets only what is painted before that pane.

### The example

- **With the blur off it draws exactly what it did.** I rendered the old and the
  new example next to each other in 64 situations: 1x, 1.25x, 1.5x and 2x, two
  window widths, offset 0 and 8, and four mouse positions. 0 pixels differ.
- **With the blur on, the offset does nothing:** 0 pixels differ.
- **Keys, with simulated input:** Space and Enter no longer click. Up, down and the
  wheel go in steps of 0.5 and stop at 0 and 20. A sideways wheel does nothing. The
  title is right each time.
- **M:** 200 frames gave 200 steps of exactly 1 pixel, turning at 48. Moving the
  mouse adds no steps. Off and on again within one frame does not double the speed.
- I did not open the real window. The person did, see "Person's notes".

### What changed

- **No renderer or shader code, and no existing GPUI file.** The only changed file
  under `crates/` is the fork's own `scene/glass_backdrop.rs`, with tests only. The
  list in "Result" is identical to `git diff --unified=0 -- crates`.
- **Nothing that the task did not ask for.** Old references, limits and `Cargo.lock`
  are unchanged. `screenshot_after_update` in `screenshot.rs` was split so that the
  cached test can use it. It does the same as before.
- All six points of the plan review are done.
- `blur_on_blur.png` is the second of at most three blurred references. It looks
  right to me. The person approves it by committing it.

### The person's notes

I read them after this review was first written. They agree with what I measured:
even growth, no ghosts or flicker, smooth motion at 100%, and the reference approved.

**Strength 3 looking sharper than the demo's clear card is no fault in our blur.**
Ours is within 2 levels of a true Gaussian. By my calculation from `frosted()` in
`engine.ts`, the demo's own 3 works out at about 2.9. The card is what differs, and
the demo has two that are called clear. The notes do not say which one it was:

- The frosted card with `tintAmount="clear"` has strength 6, so 3 should look sharper.
- The card with `surface="clear"` has 0 to 3, depending on how busy the page is. It
  can also dim what is behind it, which lowers the contrast. That is for stage 4.

### For task 3.6

`glass_position` and `page_motion` at 2x already differ from the Gaussian by the
full 2 levels, like `blur_strongest`. Of the 4 levels that task 3.6 may use, 2 are
gone there.

## Person's notes

Checked on 26/12/2026, Windows scaling 100%, screen 1440p at 144 Hz.

1. Growing 0 to 20 px, blur on and off: grows evenly, no jumps.
2. Bubble over text, bar edge and label: no ghosts, no flicker, no dark or bright
   rim. The bubble shows the blurred bar.
3. M, moving page: the colours glide smoothly, no trembling.
4. Compared with the demo at 100% zoom: strength 3 looks 
   SHARPER THAN the demo's clear card; strength 10 looks LIKE the frosted
   card. The demo's cards also have tint, saturation and a bright rim, which we
   do not have yet.
5. blur_on_blur.png: looks right, approved.

Anything odd: NONE.
