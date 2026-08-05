use std::sync::Arc;

use winit::dpi::PhysicalSize;
use winit::event_loop::ActiveEventLoop;

use crate::graphics::GraphicsContext;
use crate::renderer::Renderer;

pub type WindowInner = winit::window::Window;

pub struct Window {
    inner: Arc<WindowInner>,
    renderer: Renderer,
}

impl Window {
    pub fn new(event_loop: &ActiveEventLoop, graphics_context: &GraphicsContext) -> Window {
        let window = Arc::new(
            event_loop
                .create_window(WindowInner::default_attributes())
                .unwrap(),
        );
        window.request_redraw();

        let renderer = graphics_context.create_renderer(&window);

        Window {
            inner: window,
            renderer,
        }
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>, graphics_context: &GraphicsContext) {
        self.renderer.resize(&size, graphics_context);
        self.inner.request_redraw();
    }

    pub fn render(&mut self, graphics_context: &GraphicsContext) {
        let size = self.inner.inner_size();
        self.renderer.render(&self.inner, &size, graphics_context)
    }
}
