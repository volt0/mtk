use std::cell::Cell;
use std::sync::Arc;

use winit::event_loop::ActiveEventLoop;
use winit::window::Window as NativeWindow;

use crate::renderer::Renderer;

pub type WindowSize = winit::dpi::PhysicalSize<u32>;

pub struct Window {
    native_window: Arc<NativeWindow>,
    renderer: Renderer,
    size: Cell<WindowSize>,
}

impl Window {
    pub(crate) fn new(event_loop: &ActiveEventLoop) -> Self {
        let native_window = Arc::new(
            event_loop
                .create_window(NativeWindow::default_attributes())
                .unwrap(),
        );
        let renderer = Renderer::new(&native_window);

        let size = native_window.inner_size();
        renderer.configure_surface(&size);
        native_window.request_redraw();

        Window {
            native_window,
            renderer,
            size: Cell::new(size),
        }
    }

    pub(crate) fn resize(&self, new_size: WindowSize) {
        self.size.set(new_size);
        self.renderer.configure_surface(&new_size);
        self.native_window.request_redraw()
    }

    pub(crate) fn render(&self) {
        self.renderer.render();
    }
}
