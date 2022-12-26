use super::graphics_system::GraphicsSystem;
use wgpu::Surface;

pub struct Window {
    pub inner: winit::window::Window,
    pub surface: Surface,
}

impl Window {
    pub fn redraw(&self, grapics: &GraphicsSystem) {
        grapics.redraw_all(&self.surface);
    }
}
