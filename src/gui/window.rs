use std::default::Default;

use wgpu::Surface;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;

use crate::graphics::{GraphicsContext, Viewport};
use crate::gui::application::ApplicationContext;

use super::Widget;

#[derive(Default)]
pub struct WindowConfig {}

pub struct Window {
    surface: Surface,
    viewport: Viewport,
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

        let size = inner.inner_size().to_logical(1.0);
        let viewport = Viewport::new(size);
        Window {
            surface,
            viewport,
            inner,
        }
    }

    pub(super) fn handle_event(&self, event: &WindowEvent, ctx: &ApplicationContext) {
        match event {
            WindowEvent::Resized(size) => self.resize(size.clone(), ctx),
            // WindowEvent::Moved(_) => {}
            // WindowEvent::CloseRequested => {}
            // WindowEvent::Destroyed => {}
            // WindowEvent::DroppedFile(_) => {}
            // WindowEvent::HoveredFile(_) => {}
            // WindowEvent::HoveredFileCancelled => {}
            // WindowEvent::ReceivedCharacter(_) => {}
            // WindowEvent::Focused(_) => {}
            // WindowEvent::KeyboardInput { .. } => {}
            // WindowEvent::ModifiersChanged(_) => {}
            // WindowEvent::Ime(_) => {}
            // WindowEvent::CursorMoved { .. } => {}
            // WindowEvent::CursorEntered { .. } => {}
            // WindowEvent::CursorLeft { .. } => {}
            // WindowEvent::MouseWheel { .. } => {}
            // WindowEvent::MouseInput { .. } => {}
            // WindowEvent::TouchpadMagnify { .. } => {}
            // WindowEvent::SmartMagnify { .. } => {}
            // WindowEvent::TouchpadRotate { .. } => {}
            // WindowEvent::TouchpadPressure { .. } => {}
            // WindowEvent::AxisMotion { .. } => {}
            // WindowEvent::Touch(_) => {}
            // WindowEvent::ScaleFactorChanged { .. } => {}
            // WindowEvent::ThemeChanged(_) => {}
            // WindowEvent::Occluded(_) => {}
            _ => {}
        }
    }

    pub(crate) fn redraw(&self, ctx: &GraphicsContext) {
        let renderer_ctx = ctx.create_renderer_context(&self.surface, &self.viewport);
        renderer_ctx.render(ctx);
    }

    fn resize(&self, size: PhysicalSize<u32>, ctx: &ApplicationContext) {
        let graphics_ctx = ctx.graphics();
        graphics_ctx.configure_surface(&self.surface, size);
    }
}
