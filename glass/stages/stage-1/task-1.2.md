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
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer_

## Review
_Architect: GO or CHANGES_
