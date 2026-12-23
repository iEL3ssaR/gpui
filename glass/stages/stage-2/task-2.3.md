# Task 2.3: Edges, safety and the example window

**Plan review needed:** yes

## Goal
Backdrops at the window's edge draw without errors, tests prove trap 5, and
the person can open a window and see the copy.

## Context
Read the stage `README.md`, `glass/docs/architecture.md`, and task 2.2's
"Result".

**The render target** is `DirectXResources::render_target`: buffer 0 of the
swap chain in a window, a plain texture when headless
(`create_render_target_and_its_view`). Task 2.2 clips each copy to it.

**Trap 5.** Direct3D 11 never binds one texture as input and output at the
same time. It silently replaces the input with nothing, and a shader that
reads nothing gets zeros. In task 2.2 that means: never read the render
target in a shader, and unbind the copy after drawing it. Stage 3 draws
into the copies to blur them.

**The debug layer.** In debug builds, `directx_devices.rs` creates the device
with `D3D11_CREATE_DEVICE_DEBUG` when it is available. It is installed on the
person's PC (`d3d11_3SDKLayers.dll`). Its warnings can be read through
`ID3D11InfoQueue`, cast from the device. It may be missing on GitHub.

**Tests.** `crates/gpui_renderer_d3d11/src/headless.rs` has tests that draw
hand-made scenes. `glass/screenshot-tests/src/screenshot.rs` has `capture`
and `screenshot`.

**The example.** Headless tests draw into a plain texture. Only a real window
copies from a swap chain buffer, so the example is the only check of that
path. `crates/gpui/examples/hello_world.rs` shows how a window is opened with
`gpui_platform::application()`. The root `Cargo.toml` declares
`gpui_platform` with `default-features = false`.

## Instructions
1. **Screenshot test.**
   - `backdrop_at_window_edge`: a backdrop whose reach crosses the window's
     edge and whose offset points inward, away from that edge, so that it
     reads pixels from beyond the edge. For example, glass in the top left
     corner with offset (12, 8) px. Compare with a reference only: the oracle
     (stage `README.md`) cannot build clamped pixels, because `shift_pixels`
     refuses to read outside the image.

2. **Trap 5 tests** in `gpui_renderer_d3d11`, on a hand-made scene with two
   backdrops, one of them at the window's edge, drawn twice:
   - After each frame, no shader input slot holds a copy.
   - The debug layer reports no message of severity warning or worse. If the
     layer is missing, the test says so in its output. It may then pass only
     when the environment variable `CI` is set, as it is on GitHub.

3. **Example window** in `glass/screenshot-tests/examples/backdrop.rs`, run
   with `cargo run -p glass-screenshot-tests --example backdrop`. Keep it
   short. It shows the paragraph and the coloured rectangles, and over them:
   - a glass bar with a solid label on it (trap 1, task 2.5), and a rounded
     badge just outside the bar but inside its reach, painted after it
     (trap 2, task 2.4);
   - a small glass bubble on the bar that follows the mouse (task 2.6);
   - a thin outline painted after each glass pane, so the person sees where
     it is.

   A click switches the offset between zero and 8 px. The window's title
   says so. On other systems the example only prints that it needs Windows.
   Use one `cfg_select!` for that (root `AGENTS.md`).

## Out of scope
Fixing traps 1 and 2: their mistakes will show in the example until tasks
2.4 and 2.5. Blur, shapes, opacity, rounded corners. Counting copies (stage
5). Other renderers.

## For the person
Look at the new reference before you commit. Open the example, click, and
check that the shifted text inside the bar moves with the offset. Resize the
window and drag it to another screen if you have one. Expect a ghost of the
label and of the badge inside the bar while the offset is on. Tasks 2.4 and
2.5 remove them.

## Done when
- [x] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes.
- [x] "Result" shows that the debug-layer test ran **with** the debug layer on
      this PC.
- [x] Each test is seen failing once, then the change is undone:
      - clamping the copy area to the render target removed: the debug-layer
        test fails;
      - the unbind after drawing removed: the shader-input test fails.
- [x] The screenshot tests pass on GitHub. "Result" gives the WARP numbers for
      the new scene.
- [ ] `cargo run -p glass-screenshot-tests --example backdrop` opens.
- [x] `cargo fmt --all --check`, and clippy for `gpui_renderer_d3d11` and
      `glass-screenshot-tests`.
- [x] `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
      passes.
- [x] "Result" lists every changed line in GPUI's existing files.

---

## Plan

### Edge screenshot

Add `scenes::backdrop_at_window_edge` using `screenshot` at 1x. The only
capture contains a contrasting background, coloured rectangles touching the
top and left edges, then a rectangular pane at (0, 0) covering parts of
both. Give it 16 px reach and offset (12, 8) px. The shader subtracts the
offset, so the first 12 columns and 8 rows should repeat the edge colours.
Leave some of the pattern outside the pane to show the shift.

Compare only with `references/backdrop_at_window_edge.png`. The oracle
rejects these out-of-image reads. Run the new test first with no reference,
then with `GLASS_UPDATE_REFERENCES=1` for that exact test only. Inspect the
PNG and rerun with updates off. Leave approval to the person. Keep all
existing references, comparisons and limits unchanged.

### Trap 5

Add two independent tests in a test-only child of `glass_backdrop`. Each
will create its own `DirectXDevices` and `D3D11Renderer::new_offscreen`,
resize once to 64 × 48 and render the same finished `Scene` twice. Insert
a background quad, a 24 × 16 backdrop at (8, 8), then a 16 × 12 backdrop
at (48, 36), both with 4 px reach. The first allocation fits both copies.
The second read extends to (68, 52) before clipping. Removing the clamp
will exceed the source dimensions even after conversion to unsigned
coordinates. Leave the second pane last so no later draw clears its slots.

- **Shader inputs.** Immediately after each `render`, require a scratch
  texture. On the same immediate context, call `VSGetShaderResources` and
  `PSGetShaderResources` from slot 0, plus the GS, HS, DS and CS equivalents.
  Use a fresh array of `D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT` empty
  views per stage. Check that VS and PS slot 0 are empty where
  `draw_range_with_texture` bound the copy. For every occupied slot, call
  `GetResource` and compare its COM identity (`IUnknown`) with the scratch
  texture's. Fail with frame, stage and slot on a match. This allows the
  instance buffer at slot 1. Drop the returned references before the next
  frame. This test always runs, independently of the debug layer.
- **Debug messages.** Check the device's `GetCreationFlags` for
  `D3D11_CREATE_DEVICE_DEBUG`. If absent, print that the D3D11 debug layer
  is unavailable and fail unless `std::env::var_os("CI").is_some()`. Only
  the message check may be skipped. With the flag set, cast that device to
  `ID3D11InfoQueue` and print that the layer is active. Cast and read errors
  fail even on CI. Clear setup messages before drawing. After each frame,
  flush, check the device and enumerate
  `GetNumStoredMessagesAllowedByRetrievalFilter` with the default filter.
  Call `GetMessage` twice per index, first for the byte count, then with
  storage aligned for `D3D11_MESSAGE`. Read the description within its
  reported length while the buffer lives, checking for null. Report frame,
  severity, ID and text for every warning, error or corruption and fail on
  any of them. Clear the queue between frames. Document each unsafe call.

### Example window

Use one `cfg_select!` in `examples/backdrop.rs`. Put all GPUI imports,
view code and the real entry point in the Windows arm. The `_` arm defines
only a main that prints that the example needs Windows. Add
`gpui_platform.workspace = true` to the Windows dev-dependencies, retaining
the workspace's disabled defaults and the existing GPUI `test-support`
feature for `paint_backdrop_with_offset`.

Open a normal window with `gpui_platform::application()` and `cx.open_window`
as in `hello_world` to exercise swap-chain buffer 0. Show the ferry paragraph
and three coloured rectangles under a bar crossing both. Paint the bar,
its 1 px outline, a solid square-cornered label on it and a rounded badge
whose right edge is 2 px left of the bar. Keep the badge clear of the text
and leave space to the label's right so both ghosts can show. Paint the
smaller rectangular bubble over the bar, then its outline. Use a canvas
for each pane with 16 px reach and `window.paint_quad(outline(...))`
after the backdrop. Leave the drawing-order fixes to tasks 2.4 and 2.5.

On a full-window div with an ID, use `cx.listener` for `on_click` and
`on_mouse_move`. A click toggles a view boolean, switching both panes
between (0, 0) and (8, 0) logical px. Set the title at startup and on
each click with `window.set_window_title` to show the current offset and
how to switch it. Store `MouseMoveEvent.position` in the view. Both
handlers call `cx.notify()`. Start the bubble centred on the bar, then
centre it on the pointer, clamping its whole rectangle inside the bar
using the current bounds on each paint, including after resize.

### Expected diff and checks

| Existing file | Approximate change |
|---|---|
| `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs` | +3 lines for the test module declaration. Temporarily change about 8 lines to remove clipping |
| `crates/gpui_renderer_d3d11/src/directx_renderer.rs` | Temporarily remove 3 unbind lines. Zero final changes |
| `Cargo.lock` | +1 line for `gpui_platform` under `glass-screenshot-tests` |
| `glass/screenshot-tests/Cargo.toml` | +1 Windows dev-dependency line |
| `glass/screenshot-tests/src/scenes.rs` | +35–45 lines for the new scene and test |
| `glass/screenshot-tests/README.md` | +5–10 lines for the reference and example commands |
| `glass/stages/stage-2/task-2.3.md` | About 100 lines for the plan, then the results after implementation |

New files will be `crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop/safety.rs`,
`glass/screenshot-tests/examples/backdrop.rs` and the new PNG. No other
existing GPUI files need lasting changes.

After plan approval, run the tests with each temporary change in isolation.
Confirm that removing the target intersection triggers a debug message and
omitting the unbind leaves the copy in slot 0. Restore each change before
the next run and rerun both tests on the restored code. Run the checks under **Done when**,
including the real window, and record the active-layer output and the
exact GPUI diff. Record the new reference's three WARP measurements from
the GitHub run when available.

## Plan review
**GO**, with the six points below. They need no new plan.

I built a quick version of the plan in a temporary copy of the repository,
with switches for each deliberate mistake and for WARP. Nothing in this
repository changed except this section.

### The four questions

**1. Does the edge test read from beyond the edge? Yes.** The shader reads at
`position - offset - copy_origin`. For glass at (0, 0) with offset (12, 8),
the first 12 columns and 8 rows ask for negative pixels. With the shader's
`clamp` removed, a 72 × 56 pane changed in exactly 1,152 pixels, which is
72 × 56 − 60 × 48: that strip and nothing else. With the clamp, RTX 5090 and
WARP both gave 0, 0, 0.

This test does **not** notice a copy area that is not clipped (also 0, 0, 0):
`as u32` turns a negative left or top into 0. The debug-layer test covers
that, and the plan rightly puts its second pane at the right and bottom edges.

**2. Would the trap 5 tests fail? Yes, each for its own mistake.**

| Mistake | Shader-input test | Debug-layer test |
|---|---|---|
| None | Passes. Only slot 1 is in use | Passes, 0 messages in both frames |
| Copy left bound | **Fails:** frame 0, VS slot 0 | Passes, 0 messages |
| Copy area not clipped, RTX 5090 | Passes | **Fails:** error 280, source box right 68, bottom 52, target 64 × 48 |
| Copy area not clipped, WARP | Passes | **Fails**, but only with "device was lost" (point 2) |

Both tests are needed: the debug layer says nothing about a copy left bound.
The correct renderer gives no warnings, so the test needs no exceptions.

**3. Can a missing debug layer pass only on GitHub? Yes, as the task defines
it.** With the layer treated as missing, the test failed without `CI` and
passed with `CI=true`. With `CI=true` and the layer present, it still caught
the missing clip. Any shell that sets `CI` counts as GitHub. It is not set in
the shell I used on this PC. But GitHub would hide the message (point 3).

**4. Does the example stay short? It can, but the plan gives no number.** Mine
has everything the task asks for in about 140 formatted lines. It opened from
a real swap chain, switched on a click and closed with exit 0.

### While building

1. **Make the outlines slightly see-through,** such as
   `black().opacity(0.8)`. `Window::insert_quad` splits a plain outline into
   four solid rectangles, so an opaque outline is itself trap 1. With the
   offset on, I saw extra lines 8 px inside the bar and the bubble. The person
   is told to expect only the label's and the badge's ghost. With the
   see-through colour, only those two were left. Say why in a short comment.
2. **Read the debug messages before checking the device.** On WARP the missing
   clip also loses the device. In the plan's order (flush, check, read) the
   test then stops before it prints the message that explains why. Print the
   messages first, then check the device, and fail on either.
3. **Let GitHub show whether the layer was there.** `glass.yml` runs the
   renderer tests without `--no-capture`, so nextest hides the output of a
   test that passes. Give `gpui_renderer_d3d11` its own line with
   `--no-capture` and leave `gpui` on the existing line. This permits that
   change to `glass.yml`. Say in "Result" which case GitHub had.
4. **Keep the example under about 150 lines.** `cargo fmt` does not format
   code inside `cfg_select!`: it accepted my lines of over 100 characters.
   Format the Windows arm once in a separate file with `rustfmt` and paste it
   back, so the length is honest.
5. **See two more failures,** then undo them:
   - the edge test with the shader's `clamp` removed. A missing reference only
     shows that a file is missing. Give the number of changed pixels;
   - the debug-layer test with the layer treated as missing: once without
     `CI` (fails), once with it (passes).
6. **Edge colours.** Do not use black or near-black where the pane touches the
   window's edge. Without the clamp the shader reads zeros, and black would
   hide that.

### Checked in the source, no action

- One scratch texture serves both panes: the first needs 32 × 24, the second
  20 × 16 clipped and 24 × 20 unclipped. So the missing clip breaks only the
  source box, not the destination.
- Both panes land in one batch, drawn last, so nothing clears slot 0 before
  the test looks.
- A child module of `glass_backdrop` can read the private fields it needs, so
  no visibility changes. Every Direct3D call in the plan exists in the
  `windows` crate with the features already enabled.
- `Cargo.lock` gains exactly one line.
- No lasting change to a GPUI file: `directx_renderer.rs` returns to what it
  was. Show that with `git diff` in "Result".

Not checked: GitHub itself, a second screen, and scales other than 100%.

## Result

### What changed

Added the 96 × 80 reference for `backdrop_at_window_edge` and two offscreen
tests in `directx_renderer/glass_backdrop/safety.rs`. Both draw two panes
twice. The input test checks all six shader stages after each frame. The
debug test prints messages before checking for device loss. The workflow
now shows the layer status even when the renderer tests pass.

The Windows example uses the swap chain, toggles both offsets on click
and keeps the mouse-following bubble inside the bar. The outlines use 80%
black to avoid extra ghosts from opaque quads. The other platform arm
only prints that Windows is required. I updated the screenshot README.

### Reference and deliberate failures

I ran `cargo nextest run --locked -p glass-screenshot-tests --no-capture -- --exact scenes::backdrop_at_window_edge`.
The first run failed on the missing reference. Setting
`GLASS_UPDATE_REFERENCES=1` for that test alone wrote
`glass/screenshot-tests/references/backdrop_at_window_edge.png` and
failed as designed. I inspected the PNG and reran with updates off and
`RUST_LOG=gpui_renderer_d3d11::directx_devices=info`. The output identified
an NVIDIA GeForce RTX 5090 at feature level 11.1. The reference matched
exactly.

Both renderer tests first passed with `cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture -E "test(glass_backdrop::safety)"`.
For the individual runs I used the same command with the filter changed
to `test(backdrop_debug_layer)` or `test(backdrop_shader_inputs)`. The
shader check used the exact edge command above with updates off.

| Temporary change | Observed result |
|---|---|
| Remove the fragment shader's texel clamp | Edge test failed. Maximum channel difference **255**, **1,152** changed pixels, all 1,152 over two levels. The difference image marked exactly the first 12 columns and 8 rows of the 72 × 56 pane. |
| Remove the render-target intersection in `copy_backdrop` | Debug test failed on frame 0. D3D11 error **280** reported an invalid `CopySubresourceRegion` source box ending at (68, 52) on a 64 × 48 target. |
| Remove both unbinds in `draw_range_with_texture` | Shader-input test failed with `frame 0, VS slot 0 still holds the copy`. |
| Mask the debug flag returned to the test | Both runs printed `D3D11 debug layer unavailable, cannot check messages`. With `CI` unset the test failed with `D3D11 debug layer required outside CI`. With `CI=true` it passed. |

I restored each temporary edit and checked its file against the
pre-edit `git hash-object --no-filters` value. All four matched.

### Final Windows checks

| Command | Output summary |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | **21 passed, 0 skipped**. Every reference comparison and the shifted oracle reported 0 maximum channel difference, 0 changed pixels and 0 pixels over two levels. |
| `cargo build --locked -p glass-screenshot-tests --example backdrop` | Built successfully. The first draft called `expect` on a task. I switched to `detach_and_log_err(cx)` as in `hello_world`. |
| `rustfmt --edition 2024 --config max_width=92 target/glass-23-windows.rs` | Formatted the Windows arm separately. Its `--check` rerun passed and I verified the pasted arm matched. The whole example is 150 lines. |
| `cargo fmt --all --check` | Exit 0, no output. |
| `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` | Passed. |
| `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings` | Passed. |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | **807 passed, 3 skipped**. |
| `git diff --check` | Exit 0. |

The focused run on this PC printed the following with the real debug layer.

```text
D3D11 debug layer active
frame 0: 0 D3D11 messages
frame 1: 0 D3D11 messages
```

Cargo warned about the existing unused `workspace.package.publish` field.
I left opening the example to the person as requested. I did not test
other platforms, the live swap chain, resizing or moving between screens.

### GitHub WARP results

On 2026-12-23, GitHub ran
`cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast`
on Microsoft Basic Render Driver (WARP, Direct3D feature level 11.1).
Nextest run `94d87429-19e0-4dc8-a3bf-bb8358ce3130` reported **11 passed,
0 skipped**. The new edge scene matched its reference exactly.

| Comparison | Max channel difference | Changed pixels | Pixels over 2 |
|---|---:|---:|---:|
| `backdrop_at_window_edge` against its reference | 0 | 0 | 0 |
| `backdrop_shifted` against the oracle | 0 | 0 | 0 |
| `backdrop_shifted` against its reference | 1 | 306 | 0 |
| `paragraph` against `paragraph.png` | 1 | 6,318 | 0 |
| `paragraph_with_backdrop` against `paragraph.png` | 1 | 6,318 | 0 |
| `rectangles` against its reference | 1 | 100 | 0 |

The supplied screenshot log does not show whether GitHub had the D3D11
debug layer. That status comes from the separate `gpui_renderer_d3d11` run.

### Every change to existing GPUI files

`git diff -- crates/gpui_renderer_d3d11/src/directx_renderer.rs crates/gpui_renderer_d3d11/src/glass_backdrop.hlsl glass/screenshot-tests/references`
printed nothing. The original renderer, shader and tracked PNGs are unchanged.
The only addition under `crates/` in an existing file is the test module
declaration in the fork's `glass_backdrop.rs`. The complete
`git diff --unified=0 -- crates Cargo.lock .github/workflows/glass.yml`
also includes the workspace lockfile and workflow changes.

```diff
diff --git a/.github/workflows/glass.yml b/.github/workflows/glass.yml
index 85a2f8c1..7b065aac 100644
--- a/.github/workflows/glass.yml
+++ b/.github/workflows/glass.yml
@@ -28 +28,2 @@ jobs:
-      - run: cargo nextest run --locked -p gpui_renderer_d3d11 -p gpui
+      - run: cargo nextest run --locked -p gpui_renderer_d3d11 --no-capture
+      - run: cargo nextest run --locked -p gpui
diff --git a/Cargo.lock b/Cargo.lock
index d8118aed..431efd14 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -2096,0 +2097 @@ dependencies = [
+ "gpui_platform",
diff --git a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
index 079a9b8a..c209771b 100644
--- a/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
+++ b/crates/gpui_renderer_d3d11/src/directx_renderer/glass_backdrop.rs
@@ -223,0 +224,3 @@ impl D3D11Renderer {
+#[cfg(test)]
+mod safety;
+
```

## Review
**GO**

GitHub is the only open item. Its run must pass, and "Result" still needs the
WARP numbers and whether the debug layer was there.

**The debug-layer test really ran with the layer.** My run in this repository
printed `D3D11 debug layer active` and 0 messages in both frames. The test
reads the flag from the device it draws with, so it cannot claim this wrongly.

**Deliberate failures.** I made them in a temporary copy of the working tree,
with a switch for each and one for WARP, so nothing had to be undone here.
Checksums of all changed and new files were the same before and after my
checks.

| Mistake | RTX 5090 | WARP |
|---|---|---|
| None | Both pass | Both pass, layer active |
| Copy area not clipped | Debug-layer test fails: error 280, box to (68, 52) on 64 × 48 | The same message, then "device was lost". The shader-input test fails too |
| Copy left bound | Shader-input test fails: frame 0, VS slot 0 | The same |
| Layer missing, without `CI` | Debug-layer test fails | Not run |
| Layer missing, `CI=true` | Passes and says the layer is unavailable | Not run |
| Shader `clamp` removed | Edge test fails: 1,152 pixels | Not run |

These match "Result". On WARP the cause is now printed before the lost device.

**Checks in this repository**

| Check | Result |
|---|---|
| `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture` | 21 passed. The oracle and all five reference comparisons measure 0, 0, 0 |
| `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"` | 807 passed, 3 skipped |
| `cargo fmt --all --check` | Exit 0 |
| Clippy for `gpui_renderer_d3d11` and `glass-screenshot-tests` | Passed |
| The example | Builds. The person opened it. I opened it from the temporary copy |

On WARP all 11 screenshot tests passed. Expect these numbers on GitHub:
`backdrop_at_window_edge` 0, 0, 0; `backdrop_shifted` 1, 306, 0, and 0, 0, 0
for its oracle; `paragraph` and `paragraph_with_backdrop` 1, 6318, 0;
`rectangles` 1, 100, 0.

**Changed lines.** The diff in "Result" is identical to `git diff` for
`crates/`, `Cargo.lock` and `glass.yml`. In GPUI's own files, only
`Cargo.lock` changed, by one line. The three lines under `crates/` are in this
fork's own `glass_backdrop.rs`.

**Nothing extra.** The `glass.yml` change is the one the plan review allowed.
Existing references, tolerances and tests are unchanged, and in the task text
only boxes were ticked. All six points of the plan review are done. The
example is 150 lines.

**Found for task 2.4, not a fault here.** In the example the person saw trap 2
in the "before" direction: the bar's outline shows in the bubble only while
the two touch. While checking that, I found that GPUI also splits an opaque
**rounded** rectangle into a solid middle and strips. So part of the badge's
ghost is trap 1 and stays until task 2.5. Both are now in task 2.4.
