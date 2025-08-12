use gpui::{
    div, prelude::*, px, rgb, size, App, Application, Bounds, Context, SharedString, Window,
    WindowBounds, WindowOptions,
};

struct MessageEditorApp {
    text: SharedString,
}

impl Render for MessageEditorApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .bg(rgb(0x2d2d2d))
            .size_full()
            .child(
                div()
                    .text_xl()
                    .text_color(rgb(0xffffff))
                    .child("Message Editor"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .bg(rgb(0x3d3d3d))
                    .p_4()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0x4d4d4d))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xcccccc))
                            .child("Your message:"),
                    )
                    .child(
                        div()
                            .min_h_32()
                            .bg(rgb(0x1e1e1e))
                            .p_3()
                            .rounded_sm()
                            .border_1()
                            .border_color(rgb(0x555555))
                            .text_color(rgb(0xffffff))
                            .child(&self.text),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .justify_end()
                    .child(
                        div()
                            .px_4()
                            .py_2()
                            .bg(rgb(0x0066cc))
                            .text_color(rgb(0xffffff))
                            .rounded_md()
                            .child("Send"),
                    )
                    .child(
                        div()
                            .px_4()
                            .py_2()
                            .bg(rgb(0x555555))
                            .text_color(rgb(0xffffff))
                            .rounded_md()
                            .child("Cancel"),
                    ),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(800.), px(600.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                title_bar: Some(gpui::TitleBarOptions {
                    title: Some("Message Editor".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| MessageEditorApp {
                    text: "Type your message here...".into(),
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
