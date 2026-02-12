use std::cell::Cell;
use std::sync::Arc;

use crate::render::RenderContext;

pub type WindowSize = winit::dpi::PhysicalSize<u32>;
pub type NativeWindow = winit::window::Window;

pub struct Window {
    native_window: Arc<NativeWindow>,
    render_context: RenderContext,
    size: Cell<WindowSize>,
}

impl Window {
    pub fn new(native_window: NativeWindow) -> Self {
        let size = native_window.inner_size();
        let native_window = Arc::new(native_window);
        let render_context = RenderContext::new(&native_window);

        native_window.request_redraw();

        Window {
            native_window,
            render_context,
            size: Cell::new(size),
        }
    }

    pub fn resize(&self, new_size: WindowSize) {
        self.size.set(new_size);
        self.render_context.resize(new_size.width, new_size.height);
        self.native_window.request_redraw()
    }

    #[inline(always)]
    pub fn render(&self) {
        self.render_context.render();
    }
}
