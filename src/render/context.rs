use std::sync::Arc;

use futures_lite::future::block_on;
use winit::window::Window as NativeWindow;

use super::pipeline::{InstanceRaw, Pipeline};

pub struct Context {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_format: wgpu::TextureFormat,
    pipeline: Pipeline,
    instance_buffer: wgpu::Buffer,
}

impl Context {
    pub fn new(native_window: &Arc<NativeWindow>) -> Self {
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

        let physical_size = native_window.inner_size();
        let logical_size = physical_size.to_logical(1.0);
        let pipeline = Pipeline::new(logical_size, &surface_format, &device);

        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("1"),
            size: size_of::<InstanceRaw>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let render_context = Context {
            surface,
            surface_format,
            device,
            queue,
            pipeline,
            instance_buffer,
        };
        render_context.resize(physical_size.width, physical_size.height);
        render_context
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

        let instance_data = [InstanceRaw {
            position: [100.0, 100.0],
        }];

        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.queue.write_buffer(
            &self.instance_buffer,
            0,
            bytemuck::cast_slice(&instance_data),
        );
        self.pipeline
            .render(&view, &mut encoder, &self.instance_buffer);
        self.queue.submit([encoder.finish()]);
        surface_texture.present();
    }

    pub fn resize(&self, width: u32, height: u32) {
        self.surface.configure(
            &self.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: self.surface_format,
                view_formats: vec![self.surface_format.add_srgb_suffix()],
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                width,
                height,
                desired_maximum_frame_latency: 2,
                present_mode: wgpu::PresentMode::AutoVsync,
            },
        );
    }
}
