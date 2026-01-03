use std::cell::Cell;
use std::sync::Arc;

use winit::event_loop::ActiveEventLoop;
use winit::window::Window as NativeWindow;

use crate::display::DisplayContext;

pub type WindowSize = winit::dpi::PhysicalSize<u32>;

pub struct Window {
    native_window: Arc<NativeWindow>,
    display_context: DisplayContext,
    size: Cell<WindowSize>,
}

impl Window {
    pub(crate) fn new(event_loop: &ActiveEventLoop) -> Self {
        let native_window = Arc::new(
            event_loop
                .create_window(NativeWindow::default_attributes())
                .unwrap(),
        );

        let size = native_window.inner_size();
        let display_context = DisplayContext::new(&native_window);
        display_context.resize(&size);
        native_window.request_redraw();

        Window {
            native_window,
            display_context,
            size: Cell::new(size),
        }
    }

    pub(crate) fn resize(&self, new_size: WindowSize) {
        self.size.set(new_size);
        self.display_context.resize(&new_size);
        self.native_window.request_redraw()
    }

    pub(crate) fn render(&self) {
        self.display_context.render();
    }
}
