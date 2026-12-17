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
- [ ] The check passes on the pull request.
- [ ] A test commit with a changed colour fails, and its images can be
      downloaded. Remove that commit afterwards.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer_

## Review
_Architect: GO or CHANGES_
