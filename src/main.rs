use editor::{Editor, MultiBuffer};
use gpui::*;
use language::Buffer;

mod message_editor;
mod thread;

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
    editor: Entity<Editor>,
}

impl MessageEditorApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Create editor similar to MessageEditor's create_editor function
        let editor = cx.new(|cx| {
            let buffer = cx.new(|cx| Buffer::local("", cx));
            let buffer = cx.new(|cx| MultiBuffer::singleton(buffer, cx));
            let mut editor = Editor::new(
                editor::EditorMode::AutoHeight {
                    min_lines: 4,
                    max_lines: Some(8),
                },
                buffer,
                None,
                window,
                cx,
            );
            editor.set_placeholder_text("Message the agent – @ to include context", cx);
            editor.set_show_indent_guides(false, cx);
            editor.set_soft_wrap();
            editor.set_use_modal_editing(true);
            editor.set_context_menu_options(editor::ContextMenuOptions {
                min_entries_visible: 12,
                max_entries_visible: 12,
                placement: Some(editor::ContextMenuPlacement::Above),
            });
            editor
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
