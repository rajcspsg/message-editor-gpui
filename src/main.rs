use crate::thread::Thread;
use gpui::*;
use message_editor::*;
use std::sync::Arc;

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

        // Create minimal fake filesystem
        let fs = Arc::new(fs::FakeFs::new(cx.background_executor().clone()));

        // Create a minimal test project

        cx.open_window(WindowOptions::default(), |window, cx| {
            // Create thread
            let thread = cx.new(|_cx| Thread::new("thread1"));

            // Create message editor
            cx.new(|cx| MessageEditor::new(thread, window, cx))
        })
        .unwrap();

        cx.activate(true);
    });
}

// Dummy workspace to satisfy MessageEditor requirements
struct DummyWorkspace;

impl DummyWorkspace {
    fn new(_cx: &mut Context<Self>) -> Self {
        Self
    }
}

impl EventEmitter<()> for DummyWorkspace {}
impl Render for DummyWorkspace {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
