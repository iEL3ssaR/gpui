# Task 0.3: Checks on GitHub

**Plan review needed:** no

## Goal
Every pull request into `glass/0.3` is built and tested on Windows by GitHub.

## Context
GPUI's own workflows in `.github/workflows/` use paid runners that this fork
does not have, so their jobs would wait without ever starting. We leave those
files alone, because changing them causes conflicts. The person disables them on
the website instead.

## Instructions
1. Add one new file, `.github/workflows/glass.yml`. Do not edit the others.
2. Run it on pull requests into `glass/**` and on pushes to `glass/**`.
3. Use one `windows-latest` job. It must:
   - check formatting;
   - lint `gpui_renderer_d3d11` with warnings as errors;
   - run the tests of `gpui_renderer_d3d11` and `gpui` with nextest.
4. Give the job read-only permissions, a timeout, and cancellation of older runs
   on the same branch.
5. Cache Cargo builds. Pin third-party actions to a full commit hash, as GPUI's
   workflows do.

Tests that already fail in task 0.1 may be skipped by name, with a comment.

## Out of scope
Screenshot tests (task 1.4), other platforms, and publishing.

## Steps for the person
1. On `github.com/iEL3ssaR/gpui`, open **Actions** and enable workflows if asked.
2. In the list on the left, open each workflow except `glass` and choose
   **Disable workflow** in the `...` menu.
3. In **Settings > General**, set the default branch to `glass/0.3`. Pull
   requests and the front page then use it.

## Done when
- [ ] A pull request for this task shows the `glass` check, and it passes.
- [ ] No other workflow starts.

---

## Result
_Implementer_

## Review
_Architect: GO or CHANGES_
