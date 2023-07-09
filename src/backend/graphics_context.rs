use wgpu::{
    CompositeAlphaMode, Instance, PipelineLayoutDescriptor, RenderPipelineDescriptor, Surface,
    SurfaceTexture,
};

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

        let render_pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let pipeline = RenderPipeline::new(&device, &queue, surface_format);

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
        let surface_caps = surface.get_capabilities(&self.adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);
        surface.configure(
            &self.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: surface_format,
                width,
                height,
                present_mode: wgpu::PresentMode::Mailbox,
                alpha_mode: CompositeAlphaMode::Auto,
                view_formats: vec![],
            },
        );
    }

    pub fn init_renderer(&self) -> Renderer {
        Renderer::new(&self.device, &self.queue)
    }
}
