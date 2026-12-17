# Roadmap

This is the **only** place that records status. Task files never do.

Status: `TODO`, `IN PROGRESS`, `DONE`, `BLOCKED` (say why).

## Stages

| Stage | Result | Status |
|---|---|---|
| 0. Setup | GPUI builds on the PC, and checks run on GitHub | TODO |
| 1. Screenshot tests | A test can draw a window to an image and compare it | TODO |
| 2. Backdrop | GPUI can copy what is behind an element | TODO |
| 3. Blur | That copy can be blurred quickly | TODO |
| 4. Custom shader | A glass rectangle bends the text behind it | TODO |
| 5. Caching | Unchanged backgrounds are not blurred again | TODO |
| 6. Version 0.1 | Clean API, docs, and a trial update to a newer GPUI | TODO |

Meniscus starts once stage 6 is done. Work found later, while building
Meniscus, becomes a new stage here.

## Tasks

| Task | Status |
|---|---|
| [0.1 Build and test GPUI](stages/stage-0/task-0.1.md) | TODO |
| [0.2 Study the visual target](stages/stage-0/task-0.2.md) | TODO |
| [0.3 Checks on GitHub](stages/stage-0/task-0.3.md) | TODO |
| [1.1 Windows screenshot renderer](stages/stage-1/task-1.1.md) | TODO |
| [1.2 Real text in tests](stages/stage-1/task-1.2.md) | TODO |
| [1.3 Compare screenshots](stages/stage-1/task-1.3.md) | TODO |
| [1.4 Screenshots on GitHub](stages/stage-1/task-1.4.md) | TODO |

Tasks for a stage are written when the stage before it is nearly done, so they
can use what we learned.

## Notes for later stages

Not decisions yet. The architect uses these when writing the tasks.

- **Stage 2:** solve both drawing-order traps in `docs/architecture.md` first.
  They decide the shape of the new primitive.
- **Stage 3:** compare GPU-generated mip levels with a separate downsample and
  upsample blur. Judge quality while the background moves, not only in stills.
- **Stage 4:** the target is the light card in `docs/visual-target.md`. Shader values are passed per element. Two glass elements with
  different strengths on one screen is an acceptance test.
- **Stage 5:** measure by counting copies, blurs and copied pixels. Create
  `docs/performance.md` here.
- **Stage 6:** GPUI's renderer crates were split and renamed right after 0.3.0,
  so expect conflicts. Consider proposing the primitive to GPUI.
