# Task 1.3: Compare screenshots

**Plan review needed:** yes

## Goal
A test can say "this scene must look like this saved image", and shows what
changed when it does not.

## Instructions
1. Create a crate in `glass/screenshot-tests`, with `publish = false`. Add it to
   `members` in the root `Cargo.toml`. That should be the only change outside
   `glass/`, besides `Cargo.lock`.
2. Write a helper that draws a GPUI view at a given size and scale, and compares
   the result with `glass/screenshot-tests/references/NAME.png`.
3. Compare with a small tolerance per colour channel, plus a limit on how many
   pixels may exceed it. Explain the chosen values in a comment.
4. When it fails, save the actual image and a difference image in
   `target/glass-screenshots/`, and print both paths.
5. A missing reference image is a failure. References are only written when the
   environment variable `GLASS_UPDATE_REFERENCES=1` is set.
6. Add two scenes: coloured and rounded rectangles, and a paragraph of text. The
   text scene is what stage 4 will put glass on.
7. Describe how to use it in `glass/screenshot-tests/README.md`, in under 40
   lines.

## Out of scope
Anything with glass. Platforms other than Windows may skip these tests.

## For the person
Look at the reference images before you commit them. From then on, only you
approve changes to them.

## Done when
- [ ] Both scenes pass twice in a row.
- [ ] Changing one colour in a scene makes its test fail and writes both images.
      Undo that change afterwards.
- [ ] Deleting a reference image makes its test fail.
- [ ] Tests for the comparison itself cover: equal images, a difference within
      the tolerance, a difference above it, and different sizes.

---

## Plan
1. Add the unpublished `glass-screenshot-tests` crate at
   `glass/screenshot-tests`. Only add its workspace member and update
   `Cargo.lock` outside `glass/`. Use test modules with workspace
   dev-dependencies. Keep the `image` comparison tests portable. Gate the
   scenes and capture helper on Windows, with `anyhow`, `gpui` and
   `gpui_platform_windows` there. Enable `test-support` on both GPUI crates
   and use the Windows crate's default `d3d11` feature and its
   `D3D11HeadlessRenderer` re-export.
2. Give the helper a scene name, logical `Size<Pixels>`, scale and a
   `Render` view. Follow `headless_text.rs` to create a fresh
   `gpui_platform_windows::text_system()`, load the bundled
   `IBMPlexSans-Regular.ttf` before font lookup, and pass the text system,
   empty assets and D3D11 factory to `HeadlessAppContext::with_platform`.
   Set `TextRenderingMode::Grayscale` before `open_window`. The first draw
   uses the test window's default 2x scale. Call
   `simulate_window_scale_factor_change`, then redraw in `update_window`
   with `window.draw(cx).clear(cx)` as in GPUI's scale tests.
   `capture_screenshot` reads the last scene. Check its dimensions against
   `size.to_device_pixels(scale)` before accepting a reference.
3. Add two independent tests on opaque backgrounds. Draw coloured rectangles
   with square and rounded corners at 1x. At 2x, draw a reusable paragraph
   of printable ASCII across the centre of the view for stage 4. Set a fixed
   width, text size and line height, select IBM Plex Sans at normal weight
   and check every character for a nonzero glyph as in task 1.2.
4. Compare decoded RGBA8 images in memory. Different dimensions always fail.
   Define two constants shared by all scenes. Count a pixel once if any
   absolute channel difference exceeds 2 out of 255. Allow at most 4 such
   pixels per image. The helper takes no tolerance arguments.
   Explain both limits and their blind spots in a comment. Rounding to 8 bits
   can shift a whole rectangle by one level. Contrast correction after glyph
   texture sampling can amplify that difference, so allow two levels.
   GPUI's D3D11 `assert_pixel` allows three. A fixed allowance of four
   isolated edge pixels keeps larger images from allowing more errors.
   This can miss a shift of one or two levels across the entire image and
   up to four completely wrong pixels.
   For every equal-size comparison, including passes, print the scene name,
   largest absolute channel difference, number of pixels differing at all
   and number over the channel limit. For the two local runs in step 7, add
   `--no-capture` and record all three measurements per scene and run under
   "Result". Expect all zeros. Stop and report any nonzero measurement.
   Test equality, differences of 2 and 3, exactly 4 and 5 offending pixels,
   alpha, multiple channels in one pixel, and unequal sizes.
5. Resolve paths from `CARGO_MANIFEST_DIR`. At the start of each scene test
   remove only its old `NAME-actual.png` and `NAME-diff.png` from the
   workspace's `target/glass-screenshots/`. Ignore only missing files.
   Read `references/NAME.png` at runtime and compare first, even during
   updates. A match within both limits passes and leaves the file untouched.
   For a missing, unreadable or mismatched reference, save both outputs and
   print their paths and the failure reason. Highlight over-limit pixels
   against a dark background. Mark unmatched areas across both images' full
   extents, including the entire capture when there is no usable reference.
   Only then, if `GLASS_UPDATE_REFERENCES` is exactly `1`, write the capture
   as the reference. Fail in all these cases. After a successful write,
   tell the person to inspect it and rerun without `GLASS_UPDATE_REFERENCES`.
6. In fewer than 40 lines, document running tests, reading failures and
   updating references in the crate README. Show a PowerShell command that
   sets `GLASS_UPDATE_REFERENCES=1` inside `try`, selects one scene by its
   full test name with nextest's `-- --exact` and clears the variable in
   `finally`. Explain the expected failure after a write and the rerun with
   updates off. To save an intended change within tolerance, first delete
   that scene's old reference. Use `--no-fail-fast` for any multi-scene
   update, including initial generation of both PNGs. Confirm both tests
   write their references and fail. Leave the images for visual review.
   With updates off, temporarily change one rectangle colour, confirm failure
   and inspect both outputs. Undo the change. Temporarily move one reference
   aside, confirm failure without regeneration, then restore the original.
7. Run `cargo nextest run --locked -p glass-screenshot-tests` twice in a row
   with updates off. Run `cargo fmt --all --check`,
   `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings`,
   `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
   (AZERTY, task 0.1) and `git diff --check`. Record results under "Result".

## Plan review
**GO**

Second round. The first round asked for five changes to steps 4, 5 and 6. All
five are in the plan. I read the source and checked the nextest filter below.
I did not build the new crate or measure any image differences.

- Step 4, limits: 2 levels and 4 pixels per image are good starting values. The
  comment names what they miss, and no scene can loosen them. Passing tests
  print their numbers too, which task 1.4 needs to measure WARP.
- Step 5, references: every run compares first, and every write ends in a
  failure. A pass therefore always means that the image matched a saved
  reference, even if `GLASS_UPDATE_REFERENCES` is still set. Old output is
  removed first, so task 1.4 cannot upload images from an earlier failure.
- Step 6, updating: `cargo nextest run ... -- --exact NAME` works with the
  installed nextest 0.9.154. It needs the full name, including modules. With
  only a part of the name it selects nothing. `finally` clears the variable
  after the expected failure.
- Steps 1, 2 and 3: `gpui_platform_windows/test-support` exports
  `D3D11HeadlessRenderer`. A scale change keeps the logical size and clears
  cached glyphs. `render_to_image` uses the same `to_device_pixels` as the size
  check. Opaque backgrounds and the glyph check keep the black clear colour and
  installed fonts out of the picture.

While building (no new plan needed):

1. Write the graphics card and Windows version that made the references in
   "Result". Task 1.4 needs them to explain differences.
2. Place rectangles on whole pixels. Only the rounded corners then have soft
   edges.
3. Do the colour change and the missing reference in step 6 with updates off,
   and the two runs in step 7 after them. The final references must be the two
   PNGs from the first generation, unchanged.
4. If a limit turns out too tight, stop and report the numbers. Do not change
   the limit.

## Result
Added the unpublished `glass-screenshot-tests` crate, four comparison tests,
two Windows scenes and the first [rectangles](../../screenshot-tests/references/rectangles.png)
and [paragraph](../../screenshot-tests/references/paragraph.png) references.
Only the workspace member and lockfile changed outside `glass/`. The README
is 36 lines. The shared limits are 2 levels per RGBA channel and 4 pixels
over that limit per image.

I ran the checks in Developer PowerShell on Windows 11 Pro 26H2, build
26300.10251. With `RUST_LOG=gpui_renderer_d3d11::directx_devices=info`,
both captures logged `Using GPU: NVIDIA GeForce RTX 5090` and
`Created device with Direct3D 11.1 feature level.` The driver version was
32.0.16.2114. I did not test WARP, another PC or other platforms.

### First capture

An early `cargo build --offline -p glass-screenshot-tests --tests` updated
the lockfile and failed while the three module files were still missing.
After adding them I ran `cargo fmt -p glass-screenshot-tests` and
`cargo nextest run --locked -p glass-screenshot-tests --no-fail-fast --no-capture`
with updates off. Both missing references failed as expected.

```text
Summary [   1.568s] 6 tests run: 4 passed, 2 failed, 0 skipped
```

I adjusted the paragraph to avoid a single word on the last line before
creating either reference. I repeated the same command with
`GLASS_UPDATE_REFERENCES=1` and cleared the variable in `finally`. Both
scenes saved their actual and diff images, wrote their references and
failed as required. I inspected both PNGs. The rectangles are 384 x 192
at 1x and the paragraph is 1120 x 576 at 2x.

```text
Summary [   0.954s] 6 tests run: 4 passed, 2 failed, 0 skipped
   FAIL [   0.564s] (5/6) glass-screenshot-tests scenes::paragraph
   FAIL [   0.342s] (6/6) glass-screenshot-tests scenes::rectangles
```

I also ran the README's single-scene update command,
`cargo nextest run --locked -p glass-screenshot-tests -- --exact scenes::rectangles`.
The match left both PNGs and their modification times unchanged and removed
only the rectangles output. I cleared the variable again in `finally`.

```text
Summary [   0.328s] 1 test run: 1 passed, 5 skipped
```

### Deliberate failures with updates off

I changed the first rectangle from `0x36c5ac` to `0x3665ac` and ran
`cargo nextest run --locked -p glass-screenshot-tests --no-capture -- --exact scenes::rectangles`.

```text
rectangles: max channel difference 96, changed pixels 12288, pixels over 2: 12288
actual: C:\dev\personal\gpui\target\glass-screenshots\rectangles-actual.png
diff: C:\dev\personal\gpui\target\glass-screenshots\rectangles-diff.png
Error: rectangles: 12288 pixels over the channel limit, allowed 4
Summary [   0.432s] 1 test run: 0 passed, 1 failed, 5 skipped
```

I inspected both outputs. The diff highlighted exactly the 96 x 128
rectangle. I restored the colour, backed up and deleted `paragraph.png`,
then ran `cargo nextest run --locked -p glass-screenshot-tests --no-capture -- --exact scenes::paragraph`.

```text
actual: C:\dev\personal\gpui\target\glass-screenshots\paragraph-actual.png
diff: C:\dev\personal\gpui\target\glass-screenshots\paragraph-diff.png
Error: paragraph: could not read C:\dev\personal\gpui\glass\screenshot-tests\references\paragraph.png: Het systeem kan het opgegeven bestand niet vinden. (os error 2)
Summary [   0.527s] 1 test run: 0 passed, 1 failed, 5 skipped
```

The whole diff was yellow. The reference was still absent after the test.
I restored the backup in `finally` and verified with `git hash-object --no-filters`
that both original PNGs and `scenes.rs` matched their pre-check contents.

### Final checks with updates off

I ran `cargo nextest run --locked -p glass-screenshot-tests --no-capture`
twice in a row. The four comparison tests covered equality, the channel
and pixel boundaries, alpha, multiple channels per pixel and different
dimensions. The scene tests cleared all four old output files.

```text
paragraph: max channel difference 0, changed pixels 0, pixels over 2: 0
rectangles: max channel difference 0, changed pixels 0, pixels over 2: 0
Summary [   0.756s] 6 tests run: 6 passed, 0 skipped

paragraph: max channel difference 0, changed pixels 0, pixels over 2: 0
rectangles: max channel difference 0, changed pixels 0, pixels over 2: 0
Summary [   0.795s] 6 tests run: 6 passed, 0 skipped
```

`cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
excluded the known AZERTY case from task 0.1.

```text
Summary [  18.614s] 794 tests run: 794 passed, 3 skipped
```

`cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings`
passed. Cargo still reported the existing unused `gpui_platform` workspace
dependency and unused `workspace.package.publish` field.

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 32.92s
```

`cargo fmt --all --check` exited 0 with no output. `git diff --check`
exited 0 with LF-to-CRLF warnings for `Cargo.lock` and this task file.

## Review
**GO**

The crate follows the approved plan and the four notes in the plan review.

What changed outside `glass/`:

- `Cargo.toml`: one added line, the new workspace member.
- `Cargo.lock`: 11 added lines, only the `glass-screenshot-tests` package. No
  other package or version changed, so the early build did no harm.

Checks I ran on this PC (RTX 5090, the same card that made the references):

- `cargo nextest run --locked -p glass-screenshot-tests --no-capture`, twice in a
  row: 6 passed each time. Both scenes measured 0, 0 and 0.
- `cargo nextest run --locked --workspace --no-fail-fast -E "not test(test_keyboard_mapper)"`:
  794 passed, 3 skipped.
- `cargo fmt --all --check`, `git diff --check` and
  `cargo clippy --locked -p glass-screenshot-tests --all-targets -- -D warnings`
  passed. Cargo's two manifest warnings were there before (task 1.1).

Deliberate failures, each on one scene:

| Change | Result |
|---|---|
| Second rectangle `0xffbf55` to `0xffbf95` | Fails, 12196 pixels over the limit. Both images written, and the diff marks only that rectangle |
| Same rectangle, 3 levels in one channel | Fails, 12144 pixels over the limit |
| Colour restored | Passes, and the old output is removed |
| `paragraph.png` deleted | Fails, writes both images, does not create the reference |
| Deleted, `GLASS_UPDATE_REFERENCES=true` | Fails, does not create the reference |
| Deleted, `GLASS_UPDATE_REFERENCES=1` | Writes the reference and still fails. The new file is identical to the original |
| Both references match, updates on | Passes, both files untouched |
| `paragraph.png` is not a PNG | Fails, writes both images |

All of this is undone. SHA-256 checksums of all 11 changed or new files matched
the ones I took before starting, and the scenes passed again afterwards. The
implementer's own colour change is gone too: the first rectangle is `0x36c5ac`.

Not blocking:

- `env_logger` is an extra test dependency that the plan did not name. It shows
  which graphics card was used, which task 1.4 needs. It was already in
  `Cargo.lock`.

I did not test WARP, another PC or another platform.

For the person: look at both images in `glass/screenshot-tests/references/`
before you commit. From then on, only you approve changes to them.
