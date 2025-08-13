use editor::{Editor, MultiBuffer};
use gpui::*;
use language::Buffer;

fn main() {
    Application::new().run(|cx| {
        settings::init(cx);
        theme::init(theme::LoadThemes::JustBase, cx);
        language::init(cx);
        project::Project::init_settings(cx);
        workspace::init_settings(cx);
        editor::init(cx);

        cx.open_window(WindowOptions::default(), |window, cx| {
            cx.new(|cx| MessageEditorApp::new(window, cx))
        })
        .unwrap();

        cx.activate(true);
    });
}

struct MessageEditorApp {
    editor: Entity<editor::Editor>,
}

impl MessageEditorApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let buffer = cx.new(|cx| Buffer::local("Type your message here...", cx));
        let multibuffer = cx.new(|cx| MultiBuffer::singleton(buffer, cx));

        let editor = cx.new(|cx| {
            Editor::new(
                editor::EditorMode::Full {
                    scale_ui_elements_with_buffer_font_size: false,
                    show_active_line_background: true,
                    sized_by_content: false,
                },
                multibuffer,
                None,
                window,
                cx,
            )
        });

        Self { editor }
    }
}

impl Render for MessageEditorApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x2d2d2d))
            .p_4()
            .child(
                div()
                    .text_xl()
                    .text_color(rgb(0xffffff))
                    .mb_4()
                    .child("Message Editor"),
            )
            .child(
                div()
                    .flex_1()
                    .bg(rgb(0x1e1e1e))
                    .border_1()
                    .border_color(rgb(0x555555))
                    .rounded_md()
                    .child(self.editor.clone()),
            )
    }
}
