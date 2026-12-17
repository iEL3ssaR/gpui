# Stage 1: Screenshot tests

**Goal:** a test can draw a GPUI window to an image, without opening a window,
and fail when the image changes.

**Why first:** agents cannot see whether glass looks right, but they can see that
a picture changed. Every later stage relies on this.

**Done when:** changing a colour in a test scene makes a test fail, on your PC
and on GitHub, and leaves an image that shows the difference.

GPUI 0.3.0 can already do this on macOS and Linux. Windows support was added just
after the release, so task 1.1 brings in that one commit.

Do the tasks in order.
