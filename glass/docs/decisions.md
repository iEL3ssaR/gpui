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

### 4. Glass does not refract other glass in version 0.1 (replaced by 7)
It complicates drawing order and caching. Overlapping glass must still draw
without errors.

### 5. We build our own version, step by step
Liquid Glass UI decides how it looks (see `visual-target.md`). vetro is only an
example of connecting glass to GPUI. Neither is a dependency. Copied code keeps
its notice.

### 6. Everything of ours lives in `glass/`
GPUI has no folder with that name, so it never conflicts when GPUI updates.

### 7. Glass can lie on glass (replaces decision 4)
A glass bubble on a glass bar is a main use of Meniscus. A later backdrop
therefore sees everything drawn before it, including other glass. Each layer
needs its own copy, so this costs more, and a change under the lowest layer
refreshes all layers above it. Two layers must be fast. Deeper stacks must only
be correct.

### 8. The fork knows no components
It offers "run this shader here with these values". Bars, buttons, shapes and
springs belong to Meniscus. That keeps the fork small and lets anyone build
their own component.
