use std::cell::OnceCell;

use futures_lite::future::block_on;
use wgpu::{Adapter, CommandEncoder, Device, Instance, Queue, Surface};
use winit::dpi::PhysicalSize;

use super::renderer::Renderer;
use super::{RendererContext, Viewport};

pub struct GraphicsContext {
    instance: Instance,
    inner: OnceCell<GraphicsContextInner>,
}

impl GraphicsContext {
    pub fn new() -> Self {
        let instance = Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        GraphicsContext {
            instance,
            inner: OnceCell::new(),
        }
    }

    pub fn create_surface(&self, native_window: &winit::window::Window) -> Surface {
        let surface = unsafe { self.instance.create_surface(native_window).unwrap() };

        self.inner
            .get_or_init(|| GraphicsContextInner::new(&self.instance, &surface));

        let size = native_window.inner_size();
        self.configure_surface(&surface, size);
        surface
    }

    pub fn create_renderer_context<'a>(
        &'a self,
        surface: &'a Surface,
        viewport: &'a Viewport,
    ) -> RendererContext<'a> {
        let inner = self.inner.get().unwrap();
        inner.renderer.create_renderer_context(surface, viewport)
    }

    pub fn render(&self, render_proc: impl FnOnce(&mut CommandEncoder, &Queue)) {
        let inner = self.inner.get().unwrap();
        let encoder_descriptor = wgpu::CommandEncoderDescriptor { label: None };
        let mut encoder = inner.device.create_command_encoder(&encoder_descriptor);
        render_proc(&mut encoder, &inner.queue);

        let command_buffer = encoder.finish();
        inner.queue.submit(std::iter::once(command_buffer));
    }

    pub fn configure_surface(&self, surface: &Surface, size: PhysicalSize<u32>) {
        let inner = self.inner.get().unwrap();

        let surface_caps = surface.get_capabilities(&inner.adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        surface.configure(
            &inner.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: surface_format,
                width: size.width,
                height: size.height,
                present_mode: wgpu::PresentMode::Mailbox,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
            },
        );
    }
}

pub struct GraphicsContextInner {
    device: Device,
    queue: Queue,
    adapter: Adapter,
    renderer: Renderer,
}

impl GraphicsContextInner {
    pub fn new(instance: &Instance, surface: &Surface) -> Self {
        let adapter_options = wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = block_on(instance.request_adapter(&adapter_options)).unwrap();

        let device_descriptor = wgpu::DeviceDescriptor::default();
        let (device, queue) = block_on(adapter.request_device(&device_descriptor, None)).unwrap();

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let renderer = Renderer::new(&device, &queue, surface_format);

        GraphicsContextInner {
            device,
            queue,
            adapter,
            renderer,
        }
    }
}
