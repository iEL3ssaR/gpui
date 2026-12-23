# Architecture

## The whole project

| Project | Owns | Depends on |
|---|---|---|
| 1. This fork | Copying, blurring and caching the background; running a shader on it | GPUI |
| 2. Meniscus | The glass look, shapes, springs, themes, components, the adapter | This fork |
| 3. The app | Screens and features | Meniscus |

**Where does code go?** If it needs GPUI's renderer, it goes in this fork.
Everything else goes in Meniscus.

Meniscus talks to this fork in one crate only, the adapter. When GPUI or this
fork changes, the adapter changes and the components do not.

## What happens when glass is drawn

GPUI builds a `Scene`: a list of shapes, text and images with a drawing order.
The renderer then draws that list. A glass element adds one new kind of item, a
**backdrop**. When the renderer reaches it:

1. Everything behind the glass has been drawn already.
2. Copy the area behind it to a second texture. A shader cannot read the
   texture that it is drawing to.
3. Blur the copy.
4. Draw the glass shape with a shader that reads the copy.
5. Continue with whatever is on top, such as a label.

The area to copy is larger than the glass, because blur and refraction read
pixels outside its edge. That extra distance is called **reach**.

## Values per element

Every glass element passes its own values: blur, refraction, edge highlight,
tint and so on. Nothing about the look is global in this fork, and this fork
does not know what the values mean. It passes a list of numbers to the shader.

Meniscus gives them names and decides them in this order, the last one winning:

1. Theme defaults
2. Preset, such as `clear` or `frosted`
3. Values set on one component

So one button can refract more strongly than the next, and a button on a dark
page can have a stronger edge highlight.

Two consequences for this fork:

- Elements with different blur strengths should share one copy where possible.
- A changed shader value must not force a new copy or a new blur. Only a larger
  reach may.

## How speed is checked

| What | How | Can fail a test? |
|---|---|---|
| Work per frame: copies, blurs, copied pixels, shader runs | Counters | Yes. The numbers are the same on every run |
| Time on the graphics card | GPUI's `GpuStats` (feature `bench-support`) | No. Compared by hand in `performance.md` |
| Feel | The person | |

GPUI 0.3.0 defines `GpuStats`, and task 1.1 makes it work on Windows.

## Traps in GPUI 0.3.0

Found by reading the source. Check them again after each GPUI update.

1. **Solid rectangles are drawn first.** `D3D11Renderer::render` calls
   `draw_opaque_quads` for the whole scene before anything else. A solid
   rectangle painted *on top of* the glass is therefore already in the picture
   when the glass copies it, and would show up inside the glass.
2. **Drawing order only looks at overlap.** `BoundsTree` gives a higher order
   only to items that overlap earlier ones. Glass also reads pixels outside its
   own bounds, so the order must take the reach into account.
3. **Cached views are replayed.** `Scene::replay` copies items from the previous
   frame. A new kind of item must survive that.
4. **The graphics device can disappear,** for example after a driver update.
   Every texture and shader must be rebuilt by `handle_device_lost`.
5. **Direct3D unbinds conflicts silently.** Release the render target before
   reading it, and release the copy before drawing to it again.
6. **Generated shaders may not fit Direct3D 11.** naga's HLSL output binds
   samplers the Direct3D 12 way. vetro avoids this by filtering with texture
   loads.
7. **Text can use ClearType.** Coloured edges on text look wrong once bent.
8. **Layers draw items of one order by kind.** A backdrop sorts last and
   can copy items painted after it. Split the layer at each backdrop as
   GPUI does for native views. Nested layers still draw above their parent.
   Inside one outer `Window::paint_layer`, text painted before the glass
   has its own layer, so it appears on top of the glass and is missing
   from the copy.

## Where to look for examples

- **The look:** `visual-target.md`. It names the project we are recreating.
- **The GPUI side:** [vetro](https://github.com/tuttarealstep/vetro) (MIT) also
  draws glass in GPUI 0.3.0. Use it only when stuck on how to connect something
  to GPUI. On Windows it copies the whole window and rebuilds every blur level
  for each glass element. Avoiding that is the point of stage 5.
