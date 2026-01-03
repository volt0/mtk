use std::sync::Arc;

use futures_lite::future::block_on;
use winit::window::Window as NativeWindow;

use super::pipeline::Pipeline;
use crate::window::WindowSize;

pub struct Context {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_format: wgpu::TextureFormat,
    pipeline: Pipeline,
}

impl Context {
    pub(crate) fn new(native_window: &Arc<NativeWindow>) -> Self {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = block_on(async {
            instance
                .request_adapter(&wgpu::RequestAdapterOptions::default())
                .await
                .unwrap()
        });

        let surface = instance.create_surface(native_window.clone()).unwrap();
        let surface_capabilities = surface.get_capabilities(&adapter);
        let surface_format = surface_capabilities.formats[0];

        let (device, queue) = block_on(async {
            adapter
                .request_device(&wgpu::DeviceDescriptor::default())
                .await
                .unwrap()
        });

        let size = native_window.inner_size().to_logical(1.0);
        let pipeline = Pipeline::new(size, &surface_format, &device);

        Context {
            surface,
            surface_format,
            device,
            queue,
            pipeline,
        }
    }

    pub fn render(&self) {
        let surface_texture = self
            .surface
            .get_current_texture()
            .expect("failed to acquire next swapchain texture");

        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.surface_format.add_srgb_suffix()),
                ..Default::default()
            });

        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.pipeline.render(&view, &mut encoder);
        self.queue.submit([encoder.finish()]);
        surface_texture.present();
    }

    pub fn resize(&self, size: &WindowSize) {
        self.surface.configure(
            &self.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: self.surface_format,
                view_formats: vec![self.surface_format.add_srgb_suffix()],
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                width: size.width,
                height: size.height,
                desired_maximum_frame_latency: 2,
                present_mode: wgpu::PresentMode::AutoVsync,
            },
        );
    }
}
