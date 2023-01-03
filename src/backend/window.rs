use wgpu::Surface;
use winit::dpi::PhysicalSize;
use winit::window::WindowId;

use super::graphics_system::GraphicsSystem;
use super::renderer::Renderer;

pub struct Window {
    inner: winit::window::Window,
    surface: Surface,
    renderer: Renderer,
}

impl Window {
    pub async fn new(native_window: winit::window::Window, graphics: &GraphicsSystem) -> Self {
        let initial_size = PhysicalSize::new(640, 480);

        Window {
            surface: graphics
                .init_surface(&native_window, initial_size.width, initial_size.height)
                .await,
            renderer: graphics.init_renderer(),
            inner: native_window,
        }
    }

    pub fn id(&self) -> WindowId {
        self.inner.id()
    }

    pub fn redraw(&self, graphics: &GraphicsSystem) {
        graphics.redraw_all(&self.surface, &self.renderer);
    }
}
