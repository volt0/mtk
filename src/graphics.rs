use crate::renderer::Renderer;
use std::sync::Arc;
use winit::event_loop::OwnedDisplayHandle;

pub struct GraphicsContext {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl GraphicsContext {
    pub fn new(display_handle: OwnedDisplayHandle) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(display_handle),
        ));

        let adapter = pollster::block_on(async {
            instance
                .request_adapter(&wgpu::RequestAdapterOptions::default())
                .await
                .unwrap()
        });

        let (device, queue) = pollster::block_on(async {
            adapter
                .request_device(&wgpu::DeviceDescriptor::default())
                .await
                .unwrap()
        });

        GraphicsContext {
            instance,
            adapter,
            device,
            queue,
        }
    }

    pub fn create_renderer(&self, window: &Arc<winit::window::Window>) -> Renderer {
        let surface = self.instance.create_surface(window.clone()).unwrap();
        let surface_caps = surface.get_capabilities(&self.adapter);
        let surface_format = surface_caps.formats[0];

        let renderer = Renderer::new(surface, surface_format, &self.device);
        renderer.update_buffer(&self.queue);
        renderer.configure_surface(&window.inner_size(), self);
        renderer
    }
}
