# Task 1.2: Real text in tests

**Plan review needed:** yes

## Goal
A test on Windows can draw real text, and gets the same picture on every PC.

## Context
Glass is judged by how it bends text, so test scenes need text.

- `HeadlessAppContext::with_platform` in
  `crates/gpui/src/app/headless_app_context.rs` takes a text system, assets and a
  renderer, and can capture a screenshot.
- On Windows the real text system is `DirectWriteTextSystem` in
  `crates/gpui_platform_windows/src/direct_write.rs`. It is `pub(crate)`, so
  tests outside that crate cannot use it.
- `current_platform(true).text_system()` is no solution: a headless Windows
  platform draws no text at all.
- `App::set_text_rendering_mode` in `crates/gpui/src/app.rs` controls how text
  edges are smoothed. It may be enough to keep ClearType out of the tests.
- GPUI's main branch solved this with a small public function,
  `gpui_platform_windows::text_system()`. See it with:
  ```powershell
  git show upstream/main:crates/gpui_platform_windows/src/gpui_platform_windows.rs
  ```

## Instructions
1. Add the same small function to our copy of `gpui_platform_windows`. Keep
   GPUI's name and signature, so that our version disappears when we update.
2. Find out what makes text differ between PCs, and fix it for tests only. Look
   at `get_system_subpixel_rendering` (ClearType) and at the installed fonts.
   Use the fonts in `assets/fonts/` instead of installed ones.
3. Add a test that draws a line of text to an image and checks that some pixels
   are not the background colour.

## Out of scope
Comparing with saved images (task 1.3). Changing how text looks in real windows.

## Done when
- [ ] The new test passes, and fails if the text is removed.
- [ ] "Result" explains how ClearType and installed fonts are kept out.
- [ ] `cargo nextest run --locked -p gpui_platform_windows` passes.

---

## Plan
1. In `crates/gpui_platform_windows/src/gpui_platform_windows.rs`, bring over
   only upstream's documented, public `text_system()` function. Keep its return
   type `anyhow::Result<std::sync::Arc<dyn gpui::PlatformTextSystem>>` and wrap
   a fresh `DirectWriteTextSystem::new()`. Leave `WindowsPlatform::new` alone.
2. Add a Windows integration test in
   `crates/gpui_platform_windows/tests/headless_text.rs` gated on `d3d11`.
   Enable `test-support` on `gpui` and `gpui_renderer_d3d11`
   as Windows dev-dependencies in that crate's `Cargo.toml`. Use the renderer
   crate's `D3D11HeadlessRenderer::new` directly. The Windows crate's re-export
   is unavailable with default features.
3. Before any font lookup, use `include_bytes!` and `add_fonts` on the new text
   system to load `assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf`. Select
   `IBM Plex Sans` at regular weight explicitly. DirectWrite searches the custom
   collection first and uses the selected collection for layout. Use a short
   ASCII line and check that each character has a nonzero glyph in that face
   so missing characters cannot silently draw with an installed fallback.
4. Pass that text system, empty assets and the renderer factory to
   `HeadlessAppContext::with_platform`. Set `TextRenderingMode::Grayscale` on
   the test app with `App::set_text_rendering_mode` before opening the window.
   `TestWindow` already reports no
   subpixel support, and only `PlatformDefault` consults the recommendation
   from `get_system_subpixel_rendering`. Headless D3D11 already fixes gamma
   and contrast. No changes to DirectWrite, shaders or real windows are needed.
5. Draw only the white line at a fixed pixel size on a full black background
   in a fixed-size window at the test window's default 2x scale. Capture the
   first frame with `capture_screenshot`. Check for a black corner, at least
   one nonblack pixel and equal RGB channels throughout. Leave saved images
   and comparisons to task 1.3.
6. Run the new test with just the text child omitted and confirm the nonblack
   pixel assertion fails. Restore the child and confirm it passes. Run
   `cargo nextest run --locked -p gpui_platform_windows -E "not test(test_keyboard_mapper)"`
   for the crate (AZERTY, task 0.1). Record the checks and the ClearType and
   font selection findings under "Result".

## Plan review
**GO**

Checked against the source by reading it. I did not build or run anything.

- Step 1: the name, signature and body match `upstream/main`.
- Step 2: `HeadlessAppContext` needs `gpui/test-support`, and the Windows
  crate's re-export of `D3D11HeadlessRenderer` needs that crate's own feature, so
  the two dev-dependencies are right. Both packages are already in this crate's
  `Cargo.lock` entry, so `Cargo.lock` should not change.
- Step 3: `select_and_cache_font` tries the custom collection first, and
  `layout_line_without_separators` lays out with the collection it found. The
  font file's family name is `IBM Plex Sans`, and it has a glyph for every
  printable ASCII character.
- Step 4: `should_use_subpixel_rendering` returns false for a `TestWindow` before
  it looks at the mode. Setting `Grayscale` is a second safeguard. Gamma and
  contrast are fixed in `headless_font_rendering_params`.
- Step 5: the default scale is 2.0, `open_window` draws once before it returns,
  and the grayscale shader uses one alpha for all three channels, so equal RGB
  is a valid check that ClearType is off.
- Step 6: leaving out `test_keyboard_mapper` is fine (task 0.1).

While building (no new plan needed):

1. Instruction 2 asks what makes text differ between PCs. Also name these in
   "Result":
   - The Windows language. `DirectWriteTextSystem::new` passes the user's locale
     to DirectWrite. This font only has language-specific glyphs (`locl`) for
     Bulgarian, Moldavian and Romanian, and none replace an ASCII character, so
     ASCII text is safe.
   - What this task does not fix: the DirectWrite version that comes with
     Windows, and the graphics card or WARP. Tasks 1.3 and 1.4 handle those with
     a tolerance. Do not claim identical pixels on every PC.
2. Also run `cargo fmt --all --check`, which GitHub requires, and
   `cargo clippy --locked -p gpui_platform_windows --all-targets -- -D warnings`.
   If Clippy reports code you did not touch, write it down and leave it.

For later tasks:

- `glass.yml` only tests `gpui_renderer_d3d11` and `gpui`, so GitHub will not run
  this test. Decide in task 1.4 whether to add it.
- Task 1.3 should keep its paragraph ASCII and without emoji. `rasterize_color`
  uses the PC's own gamma and contrast for colour glyphs.

## Result
Added `gpui_platform_windows::text_system()` from GPUI's `upstream/main`
(`0905f884`). The function and its documentation match upstream and share the
crate's existing Apache-2.0 licence (`LICENSE-APACHE`). The new Windows
integration test uses DirectWrite and the headless D3D11 renderer. The new
dev-dependencies enable test support. `Cargo.lock` is unchanged.

- `TestWindow` reports no subpixel support, so GPUI skips the **ClearType**
  recommendation based on `get_system_subpixel_rendering`. The test also sets
  `Grayscale` before opening the window. Headless D3D11 fixes gamma and
  contrast. The test checks that every pixel has equal RGB channels.
- The test loads the **bundled font** `IBMPlexSans-Regular.ttf` before
  looking up IBM Plex Sans at normal weight. DirectWrite searches the custom
  collection first and uses it for layout. The test checks every character in
  `Hello, GPUI!` for a nonzero glyph so none needs an installed fallback.
- DirectWrite receives the user's **Windows locale**. This font's
  Bulgarian, Moldavian and Romanian substitutions leave the ASCII line unchanged.

I tested on this Windows PC only. Windows versions can ship different versions
of DirectWrite, and GPUs and WARP can produce different pixels. Tasks 1.3 and
1.4 cover comparison tolerance. Real windows are unchanged.

Checks in Developer PowerShell

- `cargo nextest run --locked -p gpui_platform_windows --test headless_text -E "not test(test_keyboard_mapper)"`
  failed as expected with `.child(TEXT)` omitted (`no text on black background`).
  With the child restored, the same command passed (1 test).
- `cargo nextest run --locked -p gpui_platform_windows -E "not test(test_keyboard_mapper)"`
  passed 26 tests, including the new test. Only the known AZERTY case from
  task 0.1 was skipped.
- `cargo fmt --all --check` passed.
- `cargo clippy --locked -p gpui_platform_windows --all-targets -- -D warnings`
  passed. Cargo still warns about the unused `gpui_platform` workspace
  dependency and `workspace.package.publish` field.
- `git diff --check` passed.

## Review
**GO**

The changes follow the approved plan and stay inside the task. `text_system()`
and its documentation are identical to `upstream/main`. `Cargo.lock` is
unchanged, and so is every path that real windows use. "Result" explains
ClearType, fonts, the locale and what can still differ.

Checks I ran on Windows:

- `cargo nextest run --locked -p gpui_platform_windows`: 26 passed, 1 failed.
  The failure is `test_keyboard_mapper`, the known AZERTY case from task 0.1.
- `cargo nextest run --locked --workspace --no-fail-fast -E "not test(test_keyboard_mapper)"`:
  788 passed, 3 skipped (one is `test_keyboard_mapper`).
- `cargo fmt --all --check` and
  `cargo clippy --locked -p gpui_platform_windows --all-targets -- -D warnings`
  passed. Cargo's two manifest warnings were there before (task 1.1).

In a temporary copy, so nothing here was touched:

- Without `.child(TEXT)` the new test fails with `no text on black background`.
- Without `add_fonts` it fails with `Failed to select font`, so on this PC the
  text really comes from the bundled font.
- I saved the captured image and looked at it: 480 x 128 pixels, a readable
  `Hello, GPUI!` in white on black, without coloured edges.
- `cargo check --locked -p gpui_platform_windows --no-default-features --all-targets`
  passed, so the `d3d11` gate on the test works.

I did not test another PC, WARP, or a different ClearType setting or language.
The notes for tasks 1.3 and 1.4 under "Plan review" still apply.
