use wgpu::{CompositeAlphaMode, Instance, Surface, SurfaceTexture};

use super::render_pipeline::RenderPipeline;
use super::renderer::Renderer;

pub struct GraphicsContext {
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter: wgpu::Adapter,
    pipeline: RenderPipeline,
}

impl GraphicsContext {
    pub async fn new(instance: &Instance, surface: &Surface) -> Self {
        let adapter_options = wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        };

        let adapter = instance.request_adapter(&adapter_options).await.unwrap();

        let device_descriptor = wgpu::DeviceDescriptor::default();
        let (device, queue) = adapter
            .request_device(&device_descriptor, None)
            .await
            .unwrap();

        let pipeline = RenderPipeline::new(
            &device,
            &queue,
            surface
                .get_supported_formats(&adapter)
                .first()
                .unwrap()
                .clone(),
        );

        GraphicsContext {
            device,
            queue,
            adapter,
            pipeline,
        }
    }

    pub fn redraw(&self, frame: &SurfaceTexture, renderer: &Renderer) {
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        self.pipeline.render(&mut encoder, &view, renderer.vbo());

        let command_buffer = encoder.finish();
        self.queue.submit(Some(command_buffer));
    }

    pub fn configure_surface(&self, surface: &Surface, width: u32, height: u32) {
        let surface_format = surface.get_supported_formats(&self.adapter)[0];
        surface.configure(
            &self.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: surface_format,
                width,
                height,
                present_mode: wgpu::PresentMode::Mailbox,
                alpha_mode: CompositeAlphaMode::Auto,
            },
        );
    }

    pub fn init_renderer(&self) -> Renderer {
        Renderer::new(&self.device, &self.queue)
    }
}
