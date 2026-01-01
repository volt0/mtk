use std::cell::Cell;
use std::sync::Arc;

use wgpu::{Adapter, Instance};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window as NativeWindow;

use crate::renderer::Renderer;

pub type WindowSize = winit::dpi::PhysicalSize<u32>;

pub struct Window {
    native_window: Arc<NativeWindow>,
    size: Cell<WindowSize>,
    surface: wgpu::Surface<'static>,
    surface_format: wgpu::TextureFormat,
}

impl Window {
    pub(crate) fn new(
        event_loop: &ActiveEventLoop,
        instance: &Instance,
        adapter: &Adapter,
    ) -> Self {
        let native_window = Arc::new(
            event_loop
                .create_window(NativeWindow::default_attributes())
                .unwrap(),
        );

        let surface = instance.create_surface(native_window.clone()).unwrap();
        let surface_capabilities = surface.get_capabilities(&adapter);
        let surface_format = surface_capabilities.formats[0];
        native_window.request_redraw();

        let size = native_window.inner_size();
        Window {
            native_window,
            size: Cell::new(size),
            surface,
            surface_format,
        }
    }

    pub(crate) fn configure_surface(&self, renderer: &Renderer) {
        let size = self.size.get();
        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: self.surface_format,

            // Request compatibility with the sRGB-format texture view we‘re going to create later.
            view_formats: vec![self.surface_format.add_srgb_suffix()],
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            width: size.width,
            height: size.height,
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::AutoVsync,
        };
        self.surface.configure(renderer.device(), &surface_config);
    }

    pub(crate) fn request_redraw(&self) {
        self.native_window.request_redraw();
    }

    pub(crate) fn resize(&self, new_size: WindowSize) {
        self.size.set(new_size);
    }

    pub(crate) fn render(&self, renderer: &Renderer) {
        let surface_texture = self
            .surface
            .get_current_texture()
            .expect("failed to acquire next swapchain texture");

        let texture_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.surface_format.add_srgb_suffix()),
                ..Default::default()
            });

        renderer.render(&texture_view);

        self.native_window.pre_present_notify();
        surface_texture.present();
    }
}
