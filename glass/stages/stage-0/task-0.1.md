# Task 0.1: Build and test GPUI

**For:** the person. No agents needed.

## Goal
GPUI 0.3.0 builds, opens a window and passes its tests on this PC.

## Install
1. [Rust](https://rustup.rs). This repository picks the right version (1.100.0)
   by itself.
2. [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
   with **Desktop development with C++**.
3. The test runner that GPUI uses:
   ```powershell
   cargo install cargo-nextest --locked
   ```

## Steps
Open **Developer PowerShell** from the Start menu.

```powershell
cd C:\dev\personal\gpui
cargo run -p gpui --example hello_world
cargo nextest run --locked --workspace
```

The first build is slow. If Cargo cannot find `link.exe`, the C++ workload is
missing, or this is not Developer PowerShell.

## Done when
- [ ] The `hello_world` window opens.
- [ ] The test totals are under "Result", with the name of any failing test. A
      failure here is useful to know and does not block you.

## Result
- Graphics card: NVIDEA RTX 5090
- Passed / failed / skipped: 783 / 1 / 2
- Failing tests: `keyboard::tests::test_keyboard_mapper` in
  `gpui_platform_windows`. It expects a QWERTY keyboard and this PC uses AZERTY.
  Not a bug in our work: do not change it. To run all other tests:
  `cargo nextest run --locked --workspace -E "not test(test_keyboard_mapper)"`
