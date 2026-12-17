# Visual target

Our glass should look like **Liquid Glass UI** by Bilal Abdullah Gürşen:

- Demo: <https://liquidglass.onemorethink.dev>
- Source: <https://github.com/bilalgursen/liquid-glass> (MIT)
- Read at commit `eb79ea7` (16 December 2026)
- On the person's PC, next to this repository: `../liquid-glass`

When a look is in doubt, the demo decides. Other projects do not.

## Which source for which question

| Question | Look in |
|---|---|
| How should the glass look and move? | Liquid Glass UI |
| How can GPUI draw it on Windows? | GPUI's own source, then vetro |

## Where the look is in the source

All paths are in `src/components/liquid-glass/`.

| File | What it holds |
|---|---|
| `engine.ts` | The main shader, and `GlassLens`: every setting with a comment |
| `glass-layer.tsx` | Glass behind a component's content |
| `glass-card.tsx` | The calmest example. `CARD_OPTICS` lists its values |
| `glass-button.tsx`, `glass-lens.tsx` | A button, and the lens that slides between options |
| `dom-snapshot.ts` | Repaints the web page for the shader. **We do not need this** |

## The parts of the effect

| Part | What it does |
|---|---|
| Frost | Blurs what is behind. It may be stronger at the rim |
| Bend | Shifts what is behind, mostly near the rim |
| Dispersion | Splits colours slightly along the bend |
| Saturation | Makes what shows through more or less vivid |
| Tint | Covers the result with a colour |
| Rim light and fresnel | Light along the edge and on the lit side |
| Mirror | The rim picks up colours from around the glass |
| Shadow | Falls outside the glass |

The engine has three kinds of bend:

- **Band**, the default: magnifies the middle and bends inwards at the rim.
- **Radial**, used by the card: pulls towards the centre, close to the edge only.
- **Bezel**, from Glisse: acts like a bevelled edge with a chosen width. At a
  share `x` of that width from the edge, it looks `bend * (1 - sqrt((2 - x) * x))`
  further in.

## First target: the card

Stage 4 draws one rectangle that resembles the demo's light card. It has no
dispersion, rim light or mirror, so it is the simplest honest comparison.

| Value | Light card |
|---|---|
| Bend | Radial, 6.5% of the viewport at the rim |
| Bend depth and curve | 0.7 and 12 |
| Frost | 3 px |
| Saturation | 1.5 |
| Tint | White, 85% |
| Corner radius | 28 px |

With an 85% tint the bend is hard to see. Use a low tint as well when testing it.

## Who builds what

- **This fork** provides the copy, the blur, and a way to run a shader with
  values for each element. Its test shader covers the card only.
- **Meniscus** gets the full look, the springs and the components.

## Licences

Code or shaders ported from Liquid Glass UI keep its MIT notice. Parts of it come
from others, such as Glisse (bezel bend, MIT) and Jakub Antalik
(`glass-wave-renderer.ts`, MIT). Keep those notices too. Comments in the source
say where each part came from.
