# Task 1.4: Screenshots on GitHub

**Plan review needed:** yes

## Goal
The screenshot tests also run on every pull request.

## Context
GitHub's Windows machines have no graphics card. Windows then uses WARP, which
draws in software, and its result can differ slightly from your graphics card.
`get_adapter` in `crates/gpui_renderer_d3d11/src/directx_devices.rs` picks the
first adapter that works.

The GPUI commit from task 1.1 was not tested with WARP, according to its author.

## Instructions
1. Add the screenshot tests to `.github/workflows/glass.yml`.
2. When they fail, upload `target/glass-screenshots/` so it can be downloaded
   from the pull request.
3. First find out how large the differences are. Write the numbers in "Result".
4. Only if they exceed the tolerance, propose one of these in the plan, and wait
   for the review:
   - always use WARP for screenshot tests, on every machine;
   - keep separate reference images for WARP.

   Do not simply raise the tolerance. It would hide real changes.

## Out of scope
Measuring speed. WARP says nothing about the speed of a real graphics card.

## Done when
- [x] The check passes on the pull request.
- [x] A test commit with a changed colour fails, and its images can be
      downloaded. Remove that commit afterwards.

---

## Plan

### Phase 1 — Measure on GitHub

1. After plan approval, change only `.github/workflows/glass.yml`. Keep the
   existing triggers and checks. Add a separate step with ID `screenshots`
   to the Windows job. Run
   `cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast`
   so both scenes run even if one fails and the log shows the comparison
   numbers for passing and failing scenes. A test failure fails the job.
2. Immediately afterwards, upload `target/glass-screenshots/` as
   `glass-screenshots` when `failure() && steps.screenshots.outcome == 'failure'`.
   Use the same `actions/upload-artifact` commit as `platform.yml`. Leave the
   scenes, references, tolerances and adapter selection unchanged.
3. Check the command locally. The person pushes to a pull request targeting
   `glass/0.3` and pastes the GitHub log lines for `rectangles` and `paragraph`
   back here. Record each scene's maximum channel difference, changed pixel
   count and count of pixels over 2 in "Result". If a comparison could not
   run, record the error and investigate before drawing conclusions.

### Phase 2 — Decide from the GitHub numbers

**No changes needed.** On GitHub, both scenes had zero pixels above the
2-level channel limit. The current tolerance allows up to 4 such pixels per
scene. Keep the existing adapter selection, shared references and tolerances.

Once the unchanged scenes pass on the pull request, the person pushes a
temporary commit changing one rectangle's colour, confirms the check fails
and downloads the artifact to verify `rectangles-actual.png` and
`rectangles-diff.png`. The person removes that commit and reports the final
passing run and artifact check for "Result".

## Plan review
**GO**

I read the source the plan relies on. I did not run the command or push
anything, and I have not measured WARP.

- Step 1: the current `glass` job runs only `-p gpui_renderer_d3d11 -p gpui`, so
  the screenshot crate is not tested on GitHub yet. A separate step with
  `--no-fail-fast --no-capture` is right. `screenshot.rs` prints its numbers for
  passing scenes too, so a green run still gives the measurements.
- Step 2: `screenshot.rs` always writes to `<workspace>/target/glass-screenshots/`
  and ignores `CARGO_TARGET_DIR`, so that upload path is correct. It removes
  old output before each scene, so the artifact cannot contain stale images.
  `failure() && steps.screenshots.outcome == 'failure'` uploads only when this
  step failed. Pin `actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a`
  as `platform.yml` does.
- Phase 2: the limit you keep is the one from task 1.3, 2 levels and 4 pixels.
  You do not raise it, and you propose one of the two WARP options only after
  the numbers are in. That is what the task asks.

While building (no new plan needed):

1. Set `RUST_LOG: gpui_renderer_d3d11::directx_devices=info` in the `env` of
   the screenshot step. `get_adapter` logs `Using GPU: ...` only at info
   level, and `env_logger` hides that by default. Without it, the log does
   not show whether GitHub really used WARP ("Microsoft Basic Render Driver").
2. In "Result", next to the numbers, record the adapter name, the Direct3D
   feature level, and the runner image and version from the "Set up job" log.
   `windows-latest` changes over time, and WARP changes with it.
3. Add `retention-days: 7` to the upload, as `platform.yml` does.
4. If the step fails before any comparison, for example because no adapter
   could create a device, the folder may be missing. Record that error and do
   not treat it as a measurement.
5. Do not add other crates to clippy or to the tests in this task.

## Result

### Phase 1

Added a separate screenshot step to the Windows job in
`.github/workflows/glass.yml`. It runs all scenes and prints comparisons
even on success. If that step fails, the next step uploads
`target/glass-screenshots/` as `glass-screenshots` for 7 days using the same
action commit as `platform.yml`. The existing checks, scenes, references,
tolerances and adapter selection are unchanged.

On this Windows PC, I set the same
`RUST_LOG=gpui_renderer_d3d11::directx_devices=info` as the workflow and ran
`cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast`.
All 6 tests passed. Both scenes logged NVIDIA GeForce RTX 5090 and Direct3D
feature level 11.1.

| Local scene | Max channel difference | Changed pixels | Pixels over 2 |
|---|---:|---:|---:|
| rectangles | 0 | 0 | 0 |
| paragraph | 0 | 0 | 0 |

Other local checks passed.

- `cargo fmt --all --check`
- `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings`
- `cargo nextest run --locked -p gpui_renderer_d3d11 -p gpui --status-level fail`
  ran 549 tests, all passed, with 2 skipped.
- Parsed `glass.yml` with SnakeYAML Engine and checked the triggers and both
  new steps. `git diff --check` passed with a line-ending warning for this file.

Cargo reported the existing unused `gpui_platform` workspace dependency and
unused `workspace.package.publish` field.

### GitHub measurements

The GitHub log supplied by the person showed runner image
`windows-2025-vs2026`, version `20261213.340.1`, using Microsoft Basic
Render Driver (WARP) with Direct3D feature level 11.1.

| GitHub scene | Max channel difference | Changed pixels | Pixels over 2 |
|---|---:|---:|---:|
| rectangles | 1 | 100 | 0 |
| paragraph | 1 | 6318 | 0 |

Both scenes passed within the existing tolerance. The deliberate colour
change and artifact download check work.

## Review
**GO**

`git diff glass/0.3...HEAD` changes only `.github/workflows/glass.yml` and this
file. The temporary colour commit (`0x36c5ac` to `0x3665ac` in the first
rectangle) and its revert cancel out: `glass/screenshot-tests` is identical to
`glass/0.3`, so the scenes, references and tolerances are unchanged.

The workflow follows the approved plan and its five notes. There is a separate
`screenshots` step with `RUST_LOG` set for the adapter log, `--no-capture
--no-fail-fast`, and an upload only when that step failed. The upload uses the
same pinned action commit as `platform.yml` and keeps files for 7 days.
Existing triggers and checks are untouched.

Checks I ran on this PC (RTX 5090, Direct3D 11.1, the card that made the
references):

- `cargo nextest run --locked -p glass-screenshot-tests --no-capture --no-fail-fast`
  with the workflow's `RUST_LOG`: 6 passed. Both scenes measured 0, 0 and 0.
- `cargo fmt --all --check`: passed.
- `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings`:
  passed, with the two manifest warnings from before.
- `cargo nextest run --locked -p gpui_renderer_d3d11 -p gpui`: 549 passed,
  2 skipped.
- `git diff --check glass/0.3...HEAD`: clean.

WARP numbers: on GitHub both scenes stay at a maximum difference of 1 level,
with 0 pixels over the limit. No WARP option and no change to the tolerance
are needed. The paragraph differs by 1 level in 6318 pixels, so a future
change that pushes text by one more level would fail on GitHub only. That is
a good reason to keep the limit as it is.

I could not see the GitHub runs myself: `gh` is not installed here. The
person reports that the check failed with the wrong colour and passes again
after the revert.

Before you commit:

1. Confirm that the failed run's `glass-screenshots` artifact downloads and
   contains `rectangles-actual.png` and `rectangles-diff.png`. "Done when"
   asks for that, and nobody has reported it yet.
2. Replace "The deliberate colour change and artifact download check are
   still pending" in "Result" with what happened, and tick both boxes under
   "Done when".

"Squash and merge" drops the temporary commit and its revert, as the task
asks.

