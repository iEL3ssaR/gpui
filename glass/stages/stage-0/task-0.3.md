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
Added `.github/workflows/glass.yml`. Reused the checkout and install-action
pins from `native.yml`. Verified the rust-cache commit with
`git ls-remote https://github.com/Swatinem/rust-cache.git refs/tags/v2 'refs/tags/v2^{}'`.

Ran from the repository root on Windows:

- `cargo fmt --all --check` passed.
- `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings` passed.
  Cargo warned about the unused workspace dependency `gpui_platform`.
- `cargo nextest run --locked -p gpui_renderer_d3d11 -p gpui` passed
  with 545 passed and 2 skipped. No exclusions were added.

Repeated all three in Developer PowerShell with the same results, adding
`--status-level fail` to nextest to reduce output.

Both GitHub checks above remain unverified until the pull request runs.

## Review
GO.

- The diff adds one file, `.github/workflows/glass.yml`, and changes no other
  workflow. It follows instructions 1 to 5.
- `git ls-remote` confirms the pins: checkout `93cb6efe` is v5.0.1,
  install-action `a6b2e2dc` is v2.84.0, rust-cache `d1527c8f` is v2.
- `rust-toolchain.toml` installs rustfmt and clippy, so no setup step is
  missing. The renderer tests use a WARP device, so the runner needs no GPU.
- Ran on this PC in PowerShell:
  - `cargo fmt --all --check`: passed.
  - `cargo clippy --locked -p gpui_renderer_d3d11 --all-targets -- -D warnings`:
    passed, with only Cargo's manifest warnings.
  - `cargo nextest run --locked -p gpui_renderer_d3d11 -p gpui`: 545 passed,
    2 skipped.

Not blocking:
- GPUI's workflows set `persist-credentials: false` on checkout. This one does
  not. With read-only permissions this is minor, but worth matching later.
- A version comment after each pin (`# v5.0.1`, `# v2.84.0`) makes updates easier.
- Both "Done when" boxes need the pull request to run. The person checks them.
- Outside this task: `task-0.1.md` still says `Graphics card: YOUR CARD`.
  Fill it in before committing.
