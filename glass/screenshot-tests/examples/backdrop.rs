cfg_select! {
    target_os = "windows" => {
        use gpui::{
            BorderStyle, Bounds, Context, MouseMoveEvent, Pixels, Point, Window, WindowBounds,
            WindowOptions, black, canvas, div, outline, point, prelude::*, px, rgb, size,
        };

        const TEXT: &str = "At dawn the ferry slipped away from the quay. Across the water, \
            the first light caught the windows of the old station. A bright line ran \
            from each window to the edge of the boat, breaking into a thousand small \
            pieces as the bow turned towards the open sea and the town faded from view.";

        #[derive(Default)]
        struct Example {
            shifted: bool,
            mouse: Option<Point<Pixels>>,
        }

        impl Example {
            fn update_title(&self, window: &mut Window) {
                let value = if self.shifted { 8 } else { 0 };
                window.set_window_title(&format!("Backdrop {value} px - click for 0 or 8 px"));
            }
        }

        fn pane(
            offset: Point<Pixels>,
            region: impl FnOnce(Bounds<Pixels>) -> Bounds<Pixels> + 'static,
        ) -> impl IntoElement {
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let bounds = region(bounds);
                    window.paint_backdrop_with_offset(bounds, px(16.), offset);
                    // Opaque outlines split into solid quads and leave their own ghosts (trap 1).
                    window.paint_quad(outline(bounds, black().opacity(0.8), BorderStyle::Solid));
                },
            )
            .absolute()
            .inset_0()
        }

        impl Render for Example {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let offset = point(px(if self.shifted { 8. } else { 0. }), px(0.));
                let mouse = self.mouse;
                let paragraph = div()
                    .absolute()
                    .left(px(72.))
                    .top(px(12.))
                    .w(px(480.))
                    .text_size(px(20.))
                    .line_height(px(30.))
                    .child(TEXT);
                let rectangles = div()
                    .absolute()
                    .left(px(576.))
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
                    .child(pane(offset, |bar| bar))
                    .child(label)
                    .child(badge)
                    .child(pane(offset, move |bar| {
                        let area = bar.inset(px(24.));
                        let center = mouse
                            .unwrap_or_else(|| bar.center())
                            .clamp(&area.origin, &area.bottom_right());
                        Bounds::centered_at(center, size(px(48.), px(48.)))
                    }));
                div()
                    .id("backdrop")
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(0xfaf8f2))
                    .text_color(rgb(0x182338))
                    .on_click(cx.listener(|this, _, window, cx| {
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
                        let view = Example::default();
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
