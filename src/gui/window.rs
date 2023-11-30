use std::default::Default;

use wgpu::Surface;
use winit::event::WindowEvent;

use crate::graphics::{GraphicsContext, WindowRenderer};

use super::Widget;

#[derive(Default)]
pub struct WindowConfig {}

pub struct Window {
    surface: Surface,
    inner: winit::window::Window,
}

impl Window {
    pub(super) fn new(
        config: WindowConfig,
        root: Box<dyn Widget>,
        surface: Surface,
        inner: winit::window::Window,
    ) -> Self {
        _ = config;
        _ = root;
        Window { surface, inner }
    }

    pub(super) fn inner(&self) -> &winit::window::Window {
        &self.inner
    }

    pub(super) fn handle_event(&self, event: &WindowEvent) {
        match event {
            WindowEvent::Resized(size) => {
                _ = size;
                // surface_config.width = size.width;
                // surface_config.height = size.height;
                // surface.configure(&device, &surface_config);
            }

            _ => {}
        }
    }

    pub(crate) fn redraw(&self, ctx: &GraphicsContext) {
        let renderer = WindowRenderer::new(&self.surface);
        renderer.render(ctx);
    }
}
