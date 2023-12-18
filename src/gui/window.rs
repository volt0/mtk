use std::default::Default;
use std::rc::Rc;

use wgpu::Surface;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::EventLoopWindowTarget;
use winit::window::{WindowBuilder, WindowId};

use crate::graphics::{GraphicsContext, ViewportParams};
use crate::gui::layout::{Size, SizeConstraint};

use super::application::ApplicationContext;
use super::widget::WidgetRef;

#[derive(Default)]
pub struct WindowConfig {}

pub struct Window {
    surface: Surface,
    root: WidgetRef,
    inner: winit::window::Window,
}

impl Window {
    pub(super) fn new(
        config: WindowConfig,
        root: WidgetRef,
        event_loop: &EventLoopWindowTarget<()>,
        graphics_ctx: &GraphicsContext,
    ) -> Rc<Self> {
        _ = config;

        let inner = WindowBuilder::new()
            .with_title("!!force_floating;")
            .with_inner_size(PhysicalSize::new(800, 600))
            .build(event_loop)
            .unwrap();

        let surface = graphics_ctx.create_surface(&inner);

        Rc::new(Window {
            surface,
            root,
            inner,
        })
    }

    pub(super) fn id(&self) -> WindowId {
        self.inner.id()
    }

    pub(super) fn redraw(&self, ctx: &GraphicsContext) {
        let scale_factor = self.inner.scale_factor();
        let size = self.inner.inner_size().to_logical(scale_factor);
        let rect = {
            let size: Size = size.clone().into();
            size.to_rect()
        };
        let viewport = ViewportParams::new(size);
        ctx.render(
            |canvas| self.root.paint(canvas, &rect),
            &self.surface,
            &viewport,
        );
    }

    pub(super) fn resize(&self, size: PhysicalSize<u32>, ctx: &ApplicationContext) {
        {
            let scale_factor = self.inner.scale_factor();
            let size = self.inner.inner_size().to_logical(scale_factor);
            let rect = {
                let size: Size = size.clone().into();
                size.to_rect()
            };
            let size_constraint = SizeConstraint {
                min: Size::zero(),
                max: rect.size(),
            };

            let root = &self.root;
            let _ = root.measure(&size_constraint, Default::default(), Default::default());
            let _ = root.layout(&rect);
        }

        let graphics_ctx = ctx.graphics();
        graphics_ctx.configure_surface(&self.surface, size);
    }

    pub(super) fn handle_event(&self, event: &WindowEvent, ctx: &ApplicationContext) {
        _ = ctx;
        match event {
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
}
