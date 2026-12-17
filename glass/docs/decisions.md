# Decisions

Short notes on choices that would be costly to reverse. Add new ones at the
bottom. Do not rewrite old ones: add a new entry that replaces them.

### 1. Start from the 0.3.0 release, not GPUI's main branch
GPUI changes daily. A release is a fixed point, and updates happen on purpose.

### 2. Windows first
The only machine to test on runs Windows 11. The public API must not contain
anything specific to Windows or Direct3D.

### 3. Shader values belong to the element
See "Values per element" in `architecture.md`. Global settings would make it
impossible to give one button a different look.

### 4. Glass does not refract other glass in version 0.1
It complicates drawing order and caching. Overlapping glass must still draw
without errors.

### 5. We build our own version, step by step
Liquid Glass UI decides how it looks (see `visual-target.md`). vetro is only an
example of connecting glass to GPUI. Neither is a dependency. Copied code keeps
its notice.

### 6. Everything of ours lives in `glass/`
GPUI has no folder with that name, so it never conflicts when GPUI updates.
