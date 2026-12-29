# Task 4.1: Check and translate a WGSL shader

**Plan review needed:** yes

## Goal
A new crate turns an app's WGSL function into a pixel shader for Direct3D 11.
A mistake in the WGSL gives a clear message with the right line number. Nothing is
drawn yet.

## Context
Read the stage `README.md`, "The contract between the app and the fork", and trap 6
in `glass/docs/architecture.md`.

- The large shader took about 320 ms in `D3DCompile`. **So compiling never happens on
  the UI thread**, also not when an app forgets to prepare.
- naga 31.0.1 is already in `Cargo.lock`: `gpui_renderer_wgpu` uses it as a
  dev-dependency with `wgsl-in`. We also need `hlsl-out`.
- naga's lowest HLSL version is shader model 5.0 (`ShaderModel::V5_0`), so custom
  shaders need Direct3D feature level 11_0. GPUI also accepts 10_1.
- Windows has the compiler built in (`d3dcompiler_47.dll`). In the `windows` crate
  it needs the feature `Win32_Graphics_Direct3D_Fxc`.
- The compiled shader does not belong to a graphics device. It can be made on any
  thread, and is still good after the device was lost.

## Instructions
1. **Create `glass/wgsl`** (package `glass-wgsl`), not published. It must not depend
   on `gpui`, because the renderer will depend on it.
   **Pin naga: `=31.0.1`.** Its HLSL and its messages can change in any release, and our
   tests compare both. `glass/docs/updating-gpui.md` says what to do when GPUI moves to
   another naga.

2. **Our own WGSL**, in its own file, with everything in the contract: `Pixel`,
   `sharp`, `blurred`, `value`, the bindings and the entry point.
   - Add it **after** the app's source, so that line numbers stay right.
   - Reads are clamped to the copy: from 0 to `copy_size - 1`.
   - The values go in a uniform buffer as `array<vec4<f32>, 16>`. Do not use a
     storage buffer: naga turns it into a type that GPUI does not use.
   - Choose registers that GPUI's own shaders leave free. Its instances use `t1`,
     and its constants use `b0` and `b1`.
   - Give our internal names a clear prefix, so that an app does not collide with
     them by accident.

3. **`check(name, source)`** parses and validates, on every platform. It reports:
   - a syntax error or a wrong type, with the shader's name, line and column;
   - a missing `glass` function, or one with the wrong parameters or result. Say
     what it should be;
   - bindings or an entry point in the app's source. Those are ours;
   - `textureSample` and samplers, if the app tries them.

4. **`compile(name, source)`** also translates, and compiles for `ps_5_0` on Windows.
   - It waits until the shader is ready. Only tests and benchmarks may call it. Say so in
     its documentation.
   - It keeps the compiled bytes for the whole process, apart from any graphics device.
     A lost device then never compiles again (task 4.2). The same source compiles once,
     also when two threads ask at the same time: the second waits for the first.
   - A failure is kept as well, so that a broken shader does not cost 0.3 s in
     every frame.
   - The compiler gives harmless warnings about naga's code (X4000). Do not treat
     warnings as errors.

5. **`prepare(name, source)`**, for the renderer and for apps. It never waits.
   - It answers at once: ready with the bytes, busy, or failed with the message.
   - The first call starts the work on a background thread: checking, translating and
     compiling. This crate does not know GPUI, so it uses a thread of its own.
   - An app calls it when it starts, so that its glass is there from the first frame.
     Without that call the glass appears a moment later (task 4.2).

6. **Measure** how long the first compile takes, in a release build, for the
   simplest shader and for a large one. Write a large one of about 100 lines, with
   a loop and some 30 reads.

## Out of scope
The renderer and the scene (task 4.2). A cache on disk. Compiling at build time.
Other platforms than Windows, beyond `check`.

## Done when
- [ ] Tests compare the whole message for: a missing semicolon, a wrong type, a
      missing `glass`, wrong parameters, an own binding, and a sampler. The line
      and column are those in the app's own source.
- [ ] A test compiles the same source from several threads and counts one compile.
- [ ] A test shows that a failure is also compiled once.
- [ ] A test holds the compiler back, and shows that `prepare` returns "busy" meanwhile, and
      starts the work once however often it is called. Use no clock time.
- [ ] A test shows that no compile runs on the thread that called `prepare`.
- [ ] `Cargo.toml` pins naga with `=`.
- [ ] A test reads the compiled shader back (`D3DReflect` or the text from
      `D3DDisassemble`) and checks the registers and the size of the constants.
- [ ] Each of these mistakes makes a test fail. "Result" names it.
  - our WGSL goes before the app's source;
  - a failure is not kept.
- [ ] `check` builds and passes without Windows code. Say how you checked it.
- [ ] The compile times are in "Result".
- [ ] `cargo nextest run --locked -p glass-wgsl` passes.
- [ ] `.github/workflows/glass.yml` runs the tests and Clippy of `glass-wgsl` too.
- [ ] `cargo fmt --all --check`, and Clippy for `glass-wgsl`, pass.
- [ ] "Result" lists every new package in `Cargo.lock`, and every line changed in
      GPUI's existing files.

---

## Plan
_Implementer_

## Plan review
_Architect: GO or CHANGES_

## Result
_Implementer: what changed, commands run and their output, anything unexpected_

## Review
_Architect: GO or CHANGES_
