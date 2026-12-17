# How GPUI draws, and what we change

Written for the person, not for agents. No graphics knowledge needed.

## One frame in GPUI today

1. **Something changes.** A click, a timer or new data marks the window as
   "dirty". If nothing is dirty, GPUI draws no new frame.
2. **Layout.** GPUI works out the size and position of every element.
3. **Paint.** Each element adds simple items to a list: rectangles, shadows,
   letters, icons, images. The list is called the **scene**. Nothing is on
   screen yet.
4. **Order.** Items that overlap get an order, so the top one is drawn last.
   Items of the same kind are grouped, because groups are fast to draw.
5. **Draw.** The **renderer** sends the list to the graphics card, which draws it
   into one picture. On Windows this is `D3D11Renderer`.
6. **Show.** The picture goes to the screen.

Steps 1 to 4 are the same on every platform. Step 5 is different on each one.

## Why GPUI cannot do glass today

Items only ever *add* to the picture. No item can ask "what has been drawn here
so far?", and glass needs exactly that answer.

## What we add

One new kind of item in the scene: a **backdrop**. When the renderer reaches it:

| Step | What happens | Stage |
|---|---|---|
| Copy | Copy the part of the picture behind the glass | 2 |
| Blur | Make smaller copies, which are cheap to blur | 3 |
| Shade | Run a small program, the shader, for each pixel of the glass. It decides which pixel of the copy to show. Looking slightly to the side is what makes it bend | 4 |
| Reuse | If nothing behind the glass changed, keep the previous blur | 5 |

## Example: a glass bar with a glass bubble on it

1. The page is drawn.
2. **Bar:** copy the page, blur it, draw the bar.
3. The labels are drawn on the bar.
4. **Bubble:** copy again. This copy now contains the page, the bar and the
   labels, so the bubble bends all three.

Nothing in the fork knows what a bar or a bubble is. It only knows "draw this
shader here, with these values". That is why custom components are possible.

## What it costs

| Cost | Depends on | How we keep it low |
|---|---|---|
| Copy | The number of pixels copied | Copy only the part that is needed |
| Blur | The number of pixels and steps | Work on smaller copies; reuse the result |
| Shade | The size of the glass | Keep shaders simple; skip parts with no effect |

For scale: a full 4K window is about 33 MB for each copy. A 400 x 300 pixel glass
card that looks 60 pixels past its edges needs about 0.9 MB, or 38 times less.

A window without glass should cost the same as in normal GPUI.

The hardest case is glass over something that always moves, such as a video or
fast scrolling. Nothing can be reused then, so the plain path must be fast too.
