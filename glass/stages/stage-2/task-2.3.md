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
- [ ] `cargo nextest run --locked -p gpui_renderer_d3d11 -p glass-screenshot-tests --no-capture`
      passes.
- [ ] "Result" shows that the debug-layer test ran **with** the debug layer on
      this PC.
- [ ] Each test is seen failing once, then the change is undone:
      - clamping the copy area to the render target removed: the debug-layer
        test fails;
      - the unbind after drawing removed: the shader-input test fails.
- [ ] The screenshot tests pass on GitHub. "Result" gives the WARP numbers for
      the new scene.
- [ ] `cargo run -p glass-screenshot-tests --example backdrop` opens.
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
