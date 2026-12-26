cfg_select! {
    target_os = "windows" => {
        use gpui::{
            BorderStyle, Bounds, ClickEvent, Context, FocusHandle, KeyDownEvent, MouseMoveEvent,
            Pixels, Point, ScrollDelta, ScrollEvent, Window, WindowBounds, WindowOptions,
            black, canvas, div, outline, point, prelude::*, px, rgb, size,
        };

        const TEXT: &str = "At dawn the ferry slipped away from the quay. Across the water, \
            the first light caught the windows of the old station. A bright line ran \
            from each window to the edge of the boat, breaking into a thousand small \
            pieces as the bow turned towards the open sea and the town faded from view.";

        struct Example {
            focus: FocusHandle,
            shifted: bool,
            mouse: Option<Point<Pixels>>,
            blur: bool,
            half_steps: i32,
            scroll_remainder: f32,
            moving: bool,
            frame_pending: bool,
            page_x: i32,
            direction: i32,
        }

        impl Example {
            fn strength(&self) -> f32 {
                self.half_steps as f32 * 0.5
            }

            fn update_title(&self, window: &mut Window) {
                let value = if self.shifted { 8 } else { 0 };
                let (state, offset) = if self.blur { ("on", " (inactive)") } else { ("off", "") };
                let bar = self.strength();
                window.set_window_title(&format!(
                    "Blur {state} | Bar {bar} px | Bubble {} px | Offset {value} px{offset}",
                    bar * 0.5
                ));
            }

            fn adjust(&mut self, steps: i32, window: &mut Window, cx: &mut Context<Self>) {
                let next = self.half_steps.saturating_add(steps).clamp(0, 40);
                if self.half_steps != next {
                    self.half_steps = next;
                    self.update_title(window);
                    cx.notify();
                }
            }

            fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
                match event.keystroke.key.as_str() {
                    "space" if !event.is_held => {
                        self.blur = !self.blur;
                        self.update_title(window);
                        cx.notify();
                    }
                    "up" => self.adjust(1, window, cx),
                    "down" => self.adjust(-1, window, cx),
                    "m" | "M" if !event.is_held => {
                        self.moving = !self.moving;
                        self.schedule_slide(window, cx);
                    }
                    _ => {}
                }
            }

            fn scroll(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
                let steps = match event.delta {
                    // Windows reports several lines for a single wheel notch.
                    ScrollDelta::Lines(delta) if delta.y != 0. => delta.y.signum() as i32,
                    ScrollDelta::Lines(_) => return,
                    ScrollDelta::Pixels(delta) => {
                        self.scroll_remainder += delta.y / window.line_height();
                        let steps = self.scroll_remainder.trunc();
                        self.scroll_remainder -= steps;
                        steps as i32
                    }
                };
                self.adjust(steps, window, cx);
            }

            fn schedule_slide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
                if !self.moving || self.frame_pending {
                    return;
                }
                self.frame_pending = true;
                let view = cx.weak_entity();
                window.on_next_frame(move |window, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.frame_pending = false;
                        if this.moving {
                            this.page_x += this.direction;
                            if this.page_x.abs() == 48 {
                                this.direction = -this.direction;
                            }
                            cx.notify();
                            this.schedule_slide(window, cx);
                        }
                    });
                });
            }
        }

        fn pane(
            blur: Option<f32>,
            offset: Point<Pixels>,
            region: impl FnOnce(Bounds<Pixels>) -> Bounds<Pixels> + 'static,
        ) -> impl IntoElement {
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let bounds = region(bounds);
                    if let Some(sigma) = blur {
                        window.paint_blurred_backdrop(bounds, px(0.), px(sigma));
                    } else {
                        window.paint_backdrop_with_offset(bounds, px(16.), offset);
                    }
                    // Opaque outlines split into solid quads and leave their own ghosts (trap 1).
                    window.paint_quad(outline(bounds, black().opacity(0.8), BorderStyle::Solid));
                },
            )
            .absolute()
            .inset_0()
        }

        impl Render for Example {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let blur = self.blur.then(|| self.strength());
                let slide = px(self.page_x as f32 / window.scale_factor());
                let offset = point(px(if self.shifted { 8. } else { 0. }), px(0.));
                let mouse = self.mouse;
                let paragraph = div()
                    .absolute()
                    .left(px(72.) + slide)
                    .top(px(12.))
                    .w(px(480.))
                    .text_size(px(20.))
                    .line_height(px(30.))
                    .child(TEXT);
                let rectangles = div()
                    .absolute()
                    .left(px(576.) + slide)
                    .top(px(24.))
                    .flex()
                    .gap(px(8.))
                    .children(
                        [0x36c5ac, 0xffbf55, 0xec6681]
                            .map(|color| div().w(px(48.)).h(px(192.)).bg(rgb(color))),
                    );
                let label = div()
                    .absolute()
                    .right(px(24.))
                    .top(px(32.))
                    .px_3()
                    .py_1()
                    .bg(rgb(0x182338))
                    .text_color(gpui::white())
                    .child("Glass");
                let badge = div()
                    .absolute()
                    .left(px(-30.))
                    .top(px(36.))
                    .size(px(28.))
                    .rounded(px(9.))
                    .bg(rgb(0xec6681));
                let bar = div()
                    .absolute()
                    .left(px(48.))
                    .top(px(70.))
                    .w(px(688.))
                    .h(px(100.))
                    .child(pane(blur, offset, |bar| bar))
                    .child(label)
                    .child(badge)
                    .child(pane(blur.map(|s| s * 0.5), offset, move |bar| {
                        let area = bar.inset(px(24.));
                        let center = mouse
                            .unwrap_or_else(|| bar.center())
                            .clamp(&area.origin, &area.bottom_right());
                        Bounds::centered_at(center, size(px(48.), px(48.)))
                    }));
                div()
                    .id("backdrop")
                    .track_focus(&self.focus)
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(0xfaf8f2))
                    .text_color(rgb(0x182338))
                    .on_key_down(cx.listener(Self::key_down))
                    .on_scroll(cx.listener(Self::scroll))
                    .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                        // Space and Enter also synthesize clicks on focused elements.
                        if event.is_keyboard() {
                            return;
                        }
                        this.shifted = !this.shifted;
                        this.update_title(window);
                        cx.notify();
                    }))
                    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                        this.mouse = Some(event.position);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .relative()
                            .w(px(768.))
                            .h(px(240.))
                            .child(paragraph)
                            .child(rectangles)
                            .child(bar),
                    )
            }
        }

        fn main() {
            gpui_platform::application().run(|cx| {
                let bounds = Bounds::centered(None, size(px(840.), px(320.)), cx);
                cx.open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        ..Default::default()
                    },
                    |window, cx| {
                        let focus = cx.focus_handle();
                        focus.focus(window, cx);
                        let view = Example {
                            focus,
                            shifted: false,
                            mouse: None,
                            blur: true,
                            half_steps: 20,
                            scroll_remainder: 0.,
                            moving: false,
                            frame_pending: false,
                            page_x: 0,
                            direction: 1,
                        };
                        view.update_title(window);
                        cx.new(|_| view)
                    },
                )
                .detach_and_log_err(cx);
                cx.activate(true);
            });
        }
    }
    _ => {
        fn main() {
            println!("The backdrop example needs Windows.");
        }
    }
}
