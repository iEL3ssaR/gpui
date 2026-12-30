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

### Files and scope

These are all the existing files I would change for implementation.

| File | Change |
|---|---|
| `Cargo.toml` | Add one workspace member, `glass/wgsl`. |
| `Cargo.lock` | Resolve the new member against the locked versions. I expect only `glass-wgsl` to be new. Check the diff. |
| `.github/workflows/glass.yml` | Add the crate's locked nextest and Clippy commands to the Windows job and run its portable tests with Cargo in the existing macOS job. |

Only the first two are upstream GPUI files. The workflow belongs to this fork.
This task file gets the plan and, after implementation, the result. No changes
under `crates/`, including the renderer, its build script, shaders and scene.

Put the unpublished crate, its WGSL, tests and timing fixtures under
`glass/wgsl/`. Inherit the workspace edition and lints. Pin naga to
`=31.0.1` with `wgsl-in`. Enable `hlsl-out` and the workspace `windows` crate
with `Win32_Graphics_Direct3D_Fxc` only for Windows compilation. Keep that
backend behind a default feature so I can also run the checker alone on this
Windows host. No GPUI dependency, graphics device, build step or disk cache.

### What the app sees

Expose `check(name, source)`, `prepare(name, source)` and `compile(name, source)`
with identical signatures and types on every platform, including builds
without default features. Keep HLSL, Direct3D and `windows` out of public
names and types. The bytes represent the shader compiled for this platform.

`check` always validates WGSL and returns success or a diagnostic. When no
compiler is available, both `prepare` and `compile` immediately return
`Failed` with the shader name and “Custom shaders are not supported on this
platform yet.” They start no thread and never return `Busy`.

An app can call `prepare` at startup to give the compiler a head start.
The renderer in **4.2** will call it even if the app skipped preparation.

| Answer from 4.1 | Behaviour when 4.2 connects the renderer |
|---|---|
| `Busy` | Leave the page and label visible. Skip the copy, blur and glass draw entirely. Poll with `Window::on_next_frame` without redrawing while busy. |
| `Ready` with shared bytes | Notify the view on the transition so the glass appears even on an idle page. The renderer creates its device shader from the bytes. |
| `Failed` with a message | Stop polling, log once per shader and skip that backdrop. The rest of the page still draws. Correcting the source starts a new job. |

This task draws nothing. Checking for feature level 11_0 and handling 10_1
also belong to 4.2.

### Check the app's source

Keep the app's text byte for byte, add a newline to end any trailing line
comment, then append `src/glass.wgsl`. Split that file just before our
fragment entry point. First parse the app plus the declarations and helpers
with naga. Check the ordinary function named `glass` in the resulting module
for one argument of our `Pixel` type and a `vec4<f32>` result. Then parse and
validate the complete module, including the call from our entry point. This
keeps a missing function or wrong signature from producing an error at our
call site. Share this path between `check` and the compiler.

Reject app bindings, entry points, samplers and `textureSample` calls. Use
app token positions for targeted errors even when naga cannot lower the
source. Match whole tokens, skipping line and nested block comments. Check
the parsed resources and entry points too. Reserve `gpui_glass_` for internal
names. Keep the public names from the stage contract.

Return a single message with the caller's shader name, one-based line and
UTF-8 byte column, and the reason. For parse and validation errors, walk
naga's labels or spans in order. Skip any for which `Span::is_defined` is
false before computing a location. Use the first span inside the original
app text, skipping spans in the appended WGSL. This finds the argument in
a call to `value` with an `i32` instead of a `u32`, and the app's declaration
when it redefines `sharp` or `Pixel`.

If no span points into the app, report the end of its original text, before
the added newline, with “The shader ends too early. Is a closing brace or
semicolon missing?” Never show a later line or quote a token from our WGSL
as the unexpected input. Point a bad signature at its declaration and a
missing function at app end of file. For example, a bad signature could
give `pane.wgsl:3:1: expected fn glass(pixel: Pixel) -> vec4<f32>`.
Keep generated-code errors distinct, so an HLSL line never masquerades as an
app line. Return errors to the caller without panicking or logging per poll.

### Shader layout and Windows compilation

Use explicit naga bindings in space zero. GPUI occupies `b0`, `b1`, `t0` and
`t1`. Its path curves and paints also use `t2` and `t3` in `shaders.hlsl`.

| Register | Contents |
|---|---|
| `t4`, `t5` | Sharp and blurred textures. With zero blur the renderer can bind the sharp view to both. |
| `b2`, bytes 0–47 | Three 16-byte rows for drawn origin and size, copy origin and valid size, then scale, opacity and two explicit padding words. |
| `b2`, bytes 48–303 | `array<vec4<f32>, 16>` for 64 values. `value(i)` selects a row and component, returns zero outside the array and expects unused slots to be zero-filled. |

Subtract the drawn origin from the fragment position to get local device
pixels, preserving the first centre at 0.5. Pass position, size and scale to
`glass` and multiply its premultiplied result by opacity once. For both
read helpers, convert local position to copy coordinates, subtract 0.5,
then mix four `textureLoad` reads by the fractional part. Clamp each neighbour
to `0..copy_size - 1` because the scratch texture can be larger than the copy.
Use no samplers or storage buffers.

Emit HLSL with `ShaderModel::V5_0` and require the explicit binding map.
Pass naga's emitted entry name to `D3DCompile` for `ps_5_0`. Keep successful
output even with X4000 warnings. On failure retain the compiler diagnostic
or the Windows error if there is no message. Check blobs and pointers,
copy bytes while the blobs live and document each unsafe call.

### One background job per source

Start one crate-owned worker lazily. Share a process-wide map keyed by full
source text. Hold an ordinary mutex with `lock` only to look up or insert a
shared entry containing a `OnceLock` for the result. Release the map lock
before starting the worker, sending, compiling or waiting. Only the inserter
sends the owned source and entry to the worker through an unbounded channel.

`prepare` reads the result with `get` and never waits for a compile. Only an
empty result means `Busy`. Once a source returns `Ready` or `Failed`, every
later call for that source returns the same state even under map contention.
Document blocking `compile` for tests and benchmarks only. It shares the
same entries and waits for the result.

Run **all** checking, translation and compilation on the worker. Publish
shared owned bytes or a diagnostic without the caller's name. Attach the
current name when returning it, so two names for one broken source each get
the right message. Handle worker startup and send errors and catch panics
per job so nobody stays busy. Keep successes and failures for the process
lifetime. Device loss cannot discard them or interrupt a running job.

### Proof and measurements

- Compare complete messages for all six required cases, wrong result, app
  entry point and sampling. Add whole-message cases for a missing final `}`,
  a last `const` without `;`, an `i32` passed to `value` and an app-defined
  `sharp`. Include multiline inputs, `é` before an error, comments, a trailing
  line comment and valid helper use. With the compiler enabled, check that
  `check`, `compile` and a completed `prepare` agree on a broken shader.
- Count attempts by source in test state **outside the cache entry**.
  Increment before checking so a failed parse counts and removing the entry
  cannot reset the counter. Hold the worker there while repeated `prepare`
  calls return `Busy`. On a valid shader record the thread ID at the gate,
  release it and record the thread ID again immediately before calling
  `D3DCompile`. Verify both are the worker's and differ from the thread
  that called `prepare`. Race blocking callers on a cold source too.
  Require one attempt, shared bytes and repeated `Ready` after completion.
  Use barriers and channels, without sleeps or timing assertions.
- After a failed compile, call `prepare` again and require `Failed` on that
  very call. Retry with blocking `compile` under another name. Verify the
  diagnostic uses that name and the independent attempt count is still one.
- Compile a shader that uses both textures and the last value so optimization
  keeps them live. Read the bytecode with `D3DDisassemble` and check
  `ps_5_0`, `t4`, `t5`, no sampler and `b2` with 19 rows (304 bytes).
- Separately move our WGSL before the app and discard a cached failure.
  Record which test fails for each, undo each change and rerun.
- Time one cold `compile` per fresh process in ignored release tests for a
  minimal shader and an original roughly 100-line shader with a loop and
  about 30 reads. Report elapsed times without thresholds.
- Run `cargo test --locked -p glass-wgsl --no-default-features` and inspect
  its dependency tree for absence of Windows bindings. Exercise the same
  public signatures, verify `check` still accepts and rejects WGSL, and
  require immediate `Failed` from both `prepare` and `compile` on valid input
  with the unsupported-platform message and zero worker starts. Run
  `cargo nextest run --locked -p glass-wgsl`, `cargo fmt --all --check` and
  `cargo clippy --locked -p glass-wgsl --all-targets -- -D warnings`.
  In Result record commands, outcomes, untested targets, every new lockfile
  package and every changed line in existing GPUI files.

## Plan review
**GO**, with the points below and those under "While building" in the first review.
They are part of the plan now and need no new one.

All four changes are in the plan, and each is right:

| Point | Now in the plan |
|---|---|
| 1. Lines in the app's source | Labels without a position and labels in our WGSL are skipped. Whole-message tests for `}`, `;`, the `i32` and an own `sharp` |
| 2. Every platform | The same three functions and types everywhere. Without a compiler: `Failed` at once, no thread, and a test |
| 3. Never back to `Busy` | An ordinary lock, only for looking up and inserting. The queue is gone |
| 4. What the tests count | The count is outside the cache entry. `Failed` on the very next call. The thread is recorded at `D3DCompile` |

**One correction, and the mistake was in my rule.** "No label in the app's source" does
not always mean that the shader ends too early. An app may define a function with the
name of a built-in one, and our WGSL after it then uses the app's. I tried it with naga:

| The app defines | Result |
|---|---|
| `fn mix(a: f32, b: f32, t: f32) -> f32` | An error with a label **only in our WGSL**. The planned message would ask for a `}` that is not missing |
| `const fract = 2.0;` | The same |
| `mix` with the types that our WGSL uses | **No error.** `sharp` quietly uses the app's `mix` |

So:
- Let the message name both causes, for example: "The shader does not fit the code that
  is added after it. Is a closing brace or semicolon missing at the end, or does it
  define a name that WGSL already has, such as `mix`?" Test the whole message for an own
  `mix` as well.
- Say in the documentation that an app must not define names that WGSL already has. The
  third case needs no check.

**One small addition:** run Clippy with `--no-default-features` too. Code that only the
compiler uses can be unused there, and the planned commands would not fail on that.

I read the plan and ran naga outside the repository. There is no code yet, so I ran
no tests of this repository.

### First review: CHANGES

**CHANGES.** The plan is close: four points to change, all small. The layout, the
registers, the worker and the scope are right.

I ran naga 31.0.1 outside the repository, with a short version of our WGSL after
the app's. I also gave a hand-written shader with the planned registers to `fxc`. I
did not build the crate, and ran none of this repository's tests.

### The five questions

| Question | Answer |
|---|---|
| Compiling never on the UI thread | **Yes.** Checking, translating and compiling all run on the worker, also when an app never prepared. Point 3 is about the answer that `prepare` gives, point 4 about the proof |
| naga pinned | **Yes,** `=31.0.1`, the version in `Cargo.lock`. `hlsl-out` brings no new package. If naga stands in two tables of `Cargo.toml`, pin it in both |
| The app's line numbers survive | **Not always.** Point 1 |
| Nothing about a card or Windows in the public API | **Card: yes,** and nothing in `crates/` changes. **Windows: no.** Point 2 |
| Each deliberate mistake is caught | **Our WGSL first: yes. A failure not kept: only if the count is in the right place.** Point 4 |

### Change these

**1. Some errors get a wrong line, or none in the app's source.** The plan uses
"naga's relevant app label". I found two cases where that is not enough:

| Mistake in the app | What naga reports |
|---|---|
| Missing `}` at the end, or a last `const` without `;` | **Only one label, inside our WGSL:** line 5 of an app with 3 lines. The message names our code: `found "Pixel"` or `found "struct"` |
| `value(i)` with `i` an `i32`, if `value` takes a `u32` | Two labels. The first has **no position**, and `location()` turns that into **1:1**. The right one, 3:43, is second |

So write these rules in the plan:
- Skip labels without a position (`Span::is_defined`). Then take the first one inside
  the app's source. This also gives the right line when an app defines its own
  `sharp` or `Pixel`: there naga's first label is ours.
- If no label is inside the app's source, report the end of that source, with a
  message of our own, such as "the shader ends too early: is a `}` or `;` missing?".
  Never show a line past the app's last one, or a name from our WGSL as the thing found.

Add a test with the whole message for: a missing last `}`, the `i32`, and an app with
its own `sharp`.

**2. `prepare` must exist on every platform.** The plan says "On Windows an app can
call `prepare`". An app for more platforms would then need its own `#[cfg]`, and
decision 2 forbids that.
- `check`, `compile` and `prepare`, and their types, have the same signature
  everywhere, also without the default feature.
- Without a compiler, `prepare` and `compile` answer `Failed` at once: custom shaders
  do not work on this platform yet. They start no thread and never answer `Busy`, so
  nobody keeps polling.
- No public name or type mentions HLSL, Direct3D or `windows`. The bytes are "the
  shader compiled for this platform".
- Test this in the run with `--no-default-features`.

**3. `prepare` may never go back from `Ready` or `Failed` to `Busy`.** With `try_lock`
it does: if another thread holds the map at that moment, a shader that has been ready
for an hour answers `Busy`. Task 4.2 then skips the glass, so it could vanish for a
frame.

Use an ordinary `lock`, held only to look up or insert an entry. "It never waits" in
the task means: never for a compile. The plan already releases the lock before
sending, compiling and waiting, and that rule is what matters. The queue of lookups
and the test with the held map lock are then not needed. Remove them.

**4. Say where the tests count and look.**
- **Keep the count of attempts outside the cache entry.** If it lives in the entry,
  throwing away a failure also resets the count to 1. A retry with `compile` then gives
  the same message and the same count, and the deliberate mistake passes.
- After the failure, call `prepare` again and expect `Failed` at once, not `Busy`.
- Record the thread **at the call of `D3DCompile`** too, not only at the gate before
  checking. Otherwise the test does not prove where the slow part runs.

### While building

These need no new plan.

- **Reject every name that starts with `textureSample` or `textureGather`.** Matching
  only the whole word lets `textureSampleLevel` through, and naga then says
  "no definition in scope for identifier: `s`".
- **Say in the documentation which type `value` takes.** WGSL has one version of a
  function, so `for (var i = 0; ...)` does not work with a `u32`.
- **Validate with `Capabilities::empty()`,** so that `check` and `compile` accept the
  same shaders. naga's validator accepts `override`, but its HLSL writer does not: let
  `check` reject it, with its line.
- **Columns count bytes** (naga's `location`). Do the same for our own errors, say so
  in the documentation, and test one line with `é` before the mistake.
- **Set `fake_missing_bindings` to `false`.** It is `true` by default, and then a
  forgotten binding gets a made-up register.
- **Name the flags for `D3DCompile` in "Result",** next to the times. The times depend
  on them.

### Checked and right

- `b2`, `t4` and `t5` are free. GPUI uses `b0`, `b1` and `t0` to `t3`, as the plan says.
- With a binding map, naga writes `register(t4)` and `register(b2)` without a space, as
  `ps_5_0` needs. `fxc` shows `CB2[19]`, `t4` and `t5` for the planned layout.
- A signature error can point at `fn glass`: naga keeps the position of the function.
- A missing semicolon and a wrong type get the app's own line. An unclosed comment does too.
- With our WGSL first, those lines move, so the tests with whole messages fail.
- One worker compiles one shader at a time. That is fine here. If a page with several
  shaders appears too slowly in task 4.2, report it.

## Result

Implemented `glass-wgsl` under `glass/wgsl/`. The crate has no GPUI
dependency. It pins naga to `=31.0.1` with `wgsl-in` and uses naga's
`hlsl-out-if-target-windows` through the default `compiler` feature.
The three public functions and `Status` are available in both builds.
Nothing draws yet.

`prepare` starts one worker on demand. Checking, translation and
`D3DCompile` run there. Each source keeps its own result for the life of
the process. A failure keeps the diagnostic so the next caller gets its
own shader name. Without the compiler, the worker module is excluded and
both preparation and blocking compilation return `Failed` immediately.

The checker rejects module declarations that shadow names used by the
appended WGSL. Even a replacement with matching types gets
``pane:2:4: rename `mix`, the renderer uses this name``. A local variable
called `mix` is fine because it cannot replace the built-in inside the
renderer helper. Columns count UTF-8 bytes.

### Changes after review

I ran `cargo test --locked -p glass-wgsl --test check -- unpositioned_error_keeps_nagas_reason every_renderer_name_requires_renaming`
before and after changing `src/check.rs`. Both tests failed first with
the generic closing-brace message. Both then passed.

- If naga gives no defined position, keep its reason at the end of the app's
  source. The oversized array now reports `pane:2:42: type is too large`.
  The generic hint still applies when only the appended WGSL has a position.
- Reserved `uniform`, which the helper uses in `var<uniform>`. The new test
  checks the complete rename message at line 2, column 4 for each of the
  17 names. Its list is independent of `RESERVED` so removing a name in the
  checker cannot remove its test case.

### Checks on Windows x86-64 MSVC

Reran in Developer PowerShell from the workspace root with Cargo 1.100.0
and nextest 0.9.154.

| Command | Outcome |
|---|---|
| `cargo nextest run --locked -p glass-wgsl` | 15 passed. The two ignored measurements ran separately below. |
| `cargo test --locked -p glass-wgsl` | 15 passed, 2 ignored. Also exercises the worker tests together in one process. |
| `cargo test --locked -p glass-wgsl --no-default-features` | 12 passed, including the same 11 checker tests and `checker_without_compiler`. |
| `cargo tree --locked -p glass-wgsl --no-default-features` | Only naga and unicode-ident as direct dependencies. No Windows bindings anywhere in the tree. |
| `cargo fmt --all --check` | Passed. |
| `cargo clippy --locked -p glass-wgsl --all-targets -- -D warnings` | Passed. |
| `cargo clippy --locked -p glass-wgsl --all-targets --no-default-features -- -D warnings` | Passed. |
| `git diff --check` | Passed. |

`prepare_is_busy_until_worker_finishes` held the worker before checking,
observed repeated `Busy` and recorded the same worker thread at the gate and
at `D3DCompile`, distinct from the caller. Nine concurrent requests shared
one compile. `bytecode_uses_the_renderer_layout` disassembled the compiled
shader and found `ps_5_0`, `t4`, `t5`, no sampler and `CB2[19]`. The 19 rows
show that the shader uses 304 bytes. Task 4.2 still needs to check the
allocated buffer size.

Cargo warned about the existing unused `workspace.package.publish` field.
Git warned about LF to CRLF conversion of `Cargo.lock`. I left both settings
alone. I did not run GitHub Actions or test on a non-Windows host.

### GitHub

The Windows `glass` job on 30 December 2026 used **Microsoft Basic Render
Driver (WARP)** at Direct3D feature level 11.1. The D3D11 debug layer was
active. **648 tests passed, 0 failed and 2 were skipped.**

| Suite | Passed | Skipped |
|---|---:|---:|
| `gpui_renderer_d3d11` | 19 | 0 |
| `gpui` | 565 | 2 |
| `glass-screenshot-tests` | 64 | 0 |

Workspace formatting and Clippy for `gpui_renderer_d3d11` passed.
**The job did not run the required `glass-wgsl` tests or Clippy checks.**
The workflow additions listed below were still local when GitHub tested
commit `a1f373d6` in merge `88ad4e4`.

### Deliberate mistakes

I made each change separately, saw the named assertion fail, restored the
code and reran the passing suite. The attempt counter lives outside the cache.

| Mistake | Command and observed failure |
|---|---|
| Put our WGSL before the app in both parses | `cargo test --locked -p glass-wgsl --test check syntax_and_types_use_app_locations` gave the fallback at 4:2 instead of the semicolon error at 4:1. |
| Treat a cached failure as a miss | `cargo test --locked -p glass-wgsl --lib failures_are_cached_by_source` returned `Busy` on the next poll instead of `Failed`. |
| Remove `mix` from the reserved names | `cargo test --locked -p glass-wgsl --test check cannot_replace_mix_even_with_matching_types` accepted the app's replacement and returned success. |

### First compile in release mode

Each command started a fresh test process. Elapsed time covers one call to
`compile`, including worker startup, validation, translation and compilation.
`D3DCompile` used `ps_5_0`, `D3DCOMPILE_OPTIMIZATION_LEVEL3` and zero for
the second flags argument. Warnings are allowed.

| Command | First run | After review | Bytecode |
|---|---:|---:|---:|
| `cargo test --locked --release -p glass-wgsl --test timing cold_minimal -- --ignored --exact --nocapture` | 3.1633 ms | 2.4499 ms | 488 bytes |
| `cargo test --locked --release -p glass-wgsl --test timing cold_large -- --ignored --exact --nocapture` | 37.1865 ms | 37.0437 ms | 6,604 bytes |

The original 91-line fixture makes 31 reads (one centre read plus two
per iteration for 15 iterations). The stage README's roughly 320 ms
measurement used a different, full card shader. These are single samples.

### Every change to existing files

- `Cargo.toml` line 25 adds `"glass/wgsl",` to the workspace members.
- `Cargo.lock` lines 2113–2121 add the block below and its trailing blank
  line. **glass-wgsl 0.1.0 is the only new package.** No versions changed.

```toml
[[package]]
name = "glass-wgsl"
version = "0.1.0"
dependencies = [
 "naga",
 "unicode-ident",
 "windows 0.62.2",
]
```

Those are all existing upstream GPUI files touched. The fork workflow
`.github/workflows/glass.yml` adds these four lines, the first three to
Windows (28–30) and the last to macOS (54).

```yaml
      - run: cargo clippy --locked -p glass-wgsl --all-targets -- -D warnings
      - run: cargo clippy --locked -p glass-wgsl --all-targets --no-default-features -- -D warnings
      - run: cargo nextest run --locked -p glass-wgsl
      - run: cargo test --locked -p glass-wgsl
```

The only other existing file edited during implementation is this task's
Result. No changes under `crates/`.

## Review
**GO.** Both points are fixed. Since the first review only `src/check.rs`,
`tests/check.rs` and "Result" have changed.

| Point | Now |
|---|---|
| 1. An error without a position | Keeps naga's own reason, at the end of the app's source. The `f16` shader now says that `f16` needs a flag. If naga points only at our code, the message still names both causes |
| 2. `uniform` | Reserved, with the name and the line in the message. A test checks the whole message for all 17 names, and its list is separate from the one in the checker |

**What I ran again,** in temporary copies on this PC. All passed:

| Command | Result |
|---|---|
| `cargo fmt --all --check` | passed |
| Clippy for `glass-wgsl`, with and without the default feature | passed |
| `cargo nextest run --locked -p glass-wgsl` | 15 passed, 2 skipped |
| `cargo test --locked -p glass-wgsl` | 15 passed, 2 ignored |
| `cargo test --locked -p glass-wgsl --no-default-features` | 12 passed |
| The two measurements, in a release build | 2.6 ms and 36.5 ms |

My own trials from the first review again, with the cut-off shaders and the other
names: no message points past the app's source, and no name gives the general message
any more.

**Deliberate mistakes,** each caught:

| Mistake | Test that fails |
|---|---|
| Our WGSL before the app's | `syntax_and_types_use_app_locations` and 4 more |
| A failure is not kept | `failures_are_cached_by_source` |
| `mix` not reserved | `cannot_replace_mix_even_with_matching_types` and 2 more |
| `uniform`, `i32` or `textureLoad` not reserved, one at a time | `every_renderer_name_requires_renaming` |
| The reason is lost again | `unpositioned_error_keeps_nagas_reason` |
| naga's message about our code is shown | `incomplete_source_points_to_app_end` |

**For later tasks:** if `glass.wgsl` starts to use another built-in, such as `min` or
`pow`, add that name to `RESERVED` and to the list in the test. Nothing does that by
itself.

**Not run:** GitHub Actions, anything on macOS, and the tests of the other crates.

### First review: CHANGES

**CHANGES.** Two small points, both about error messages. The rest is right, and all
the checks pass. The first point comes from a rule in my plan review, not from the
implementer.

### Change these

**1. An error without any position loses its reason.** `diagnostic` in `check.rs` gives
the message about a closing brace or a built-in name whenever no label lies in the
app's source. That is right when a label lies in **our** code. But some of naga's errors
have **no position at all**, and those are the app's own mistakes:

| In the app | naga's reason, now thrown away |
|---|---|
| `enable f16;` and a function that returns `f16` | Using `f16` values requires the `FLOAT16` flag |
| `workgroupBarrier();` | Uses operations forbidden at this stage |
| `var<private> a: array<vec4f, 1000000000>;` | type is too large |

The app is told to look for a missing brace, and nothing mentions `f16`. So:
- a label in our code, and none in the app: the message with both causes, as now;
- no label with a position: the end of the app's source, with naga's own reason.

Test the whole message for one of these.

**2. `uniform` is missing from the reserved names.** `glass.wgsl` uses it in
`var<uniform>`. An app with `fn uniform(s: f32) -> f32` gets the general message at the
end of its source, without the name or the line. It is a likely name for a random
number function. I tried about 100 other names, each as `fn`, `const`, `alias`, `struct`
and `var`, and found no other gap.

Add it, and **test every name in `RESERVED`**, for example in a loop. Now 10 of the 16 can be
removed without a failing test: `blurred`, `value`, `textureLoad`, `array`,
`texture_2d`, `vec2`, `vec4`, `f32`, `i32` and `u32`.

### The points to check

| Point | Answer |
|---|---|
| Compiling never on the UI thread | **Yes.** `prepare` looks up, sends and returns. The first call took 0.06 ms in a release build, later ones under 0.001 ms. `compile` waits, and its documentation says never to call it on the UI thread |
| naga pinned at `=31.0.1` | **Yes,** in one place, and the workspace has one naga |
| The app's own line numbers | **Yes.** I cut the 91-line shader off at every byte, about 2,900 broken shaders. No message had a line past the end or a name from our code |
| Both causes named when the error is only in our code | **Yes,** and a test compares the message. It also appears where it should not: point 1 |
| Clippy without the default feature | **Yes.** It passes here, and `glass.yml` runs it |
| Nothing about a card or Windows in the public API | **Yes.** The API is `check`, `prepare`, `compile` and `Status`, the same with and without a compiler. Nothing in `crates/` changed |
| Existing GPUI files | **Only the two in the plan:** 1 line in `Cargo.toml` and 9 in `Cargo.lock`, for `glass-wgsl` alone |
| The name-clash check | **It works for `mix`,** also with the types that our code uses, and two tests catch its removal. One name is missing: point 2 |

`unicode-ident` is a direct dependency that the plan did not name. It was already in
`Cargo.lock`, and the search for names needs it. That is fine.

### What I ran

In a temporary copy, on this PC. All passed:

| Command | Result |
|---|---|
| `cargo fmt --all --check` | passed |
| `cargo clippy --locked -p glass-wgsl --all-targets -- -D warnings` | passed |
| The same with `--no-default-features` | passed |
| `cargo nextest run --locked -p glass-wgsl` | 13 passed, 2 skipped |
| `cargo test --locked -p glass-wgsl` | 13 passed, 2 ignored |
| `cargo test --locked -p glass-wgsl --no-default-features` | 10 passed, no `windows` in the tree |
| The two measurements, in a release build | 2.7 ms and 36.3 ms, close to "Result" |

### Deliberate mistakes

I made each one and undid it. The first three are in "Result", the rest are mine.

| Mistake | Test that fails |
|---|---|
| Our WGSL before the app's | `syntax_and_types_use_app_locations` and 3 more |
| A failure is not kept | `failures_are_cached_by_source` |
| `mix` not reserved | `cannot_replace_mix_even_with_matching_types` and 1 more |
| Compiling on the thread that calls `prepare` | `prepare_is_busy_until_worker_finishes`. It hangs, and nextest stops it after 60 s |
| Nothing is kept | 3 tests in `compiler` |
| A label without a position gives 1:1 | `undefined_label_is_skipped` |
| Only one cause in the message | `incomplete_source_points_to_app_end` |
| Registers one lower | `bytecode_uses_the_renderer_layout` |
| 17 rows of values instead of 16 | **None** |

The last one needs no change. `CB2[19]` counts the rows that the shader uses, not the
size that we declare, and `value` cannot reach the extra row. It does mean that this
test does not prove the 304 bytes. Task 4.2 must check the size of its own buffer.

### Good to know

- The large shader takes about 37 ms, not the 320 ms in the stage README. That was a
  different and larger shader, so measure again with the real card (task 4.5).
- `check` runs on the thread that calls it. That is what the plan says, and it does not
  compile.
- **Not run:** GitHub Actions, anything on macOS, and the tests of the other crates. No
  other crate uses this one yet.
