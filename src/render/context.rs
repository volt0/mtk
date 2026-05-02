use futures_lite::future::block_on;
use std::sync::Arc;
use winit::event_loop::OwnedDisplayHandle;

use crate::window::NativeWindow;

pub struct RenderContext {
    instance: wgpu::Instance,
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter: wgpu::Adapter,
}

impl RenderContext {
    pub fn new(display: OwnedDisplayHandle) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(display),
        ));

        block_on(async {
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions::default())
                .await
                .unwrap();

            let (device, queue) = adapter
                .request_device(&wgpu::DeviceDescriptor::default())
                .await
                .unwrap();

            Self {
                adapter,
                instance,
                device,
                queue,
            }
        })
    }

    pub fn create_surface(&self, native_window: Arc<NativeWindow>) -> wgpu::Surface<'static> {
        self.instance.create_surface(native_window).unwrap()
    }

    pub fn get_surface_format(&self, surface: &wgpu::Surface) -> wgpu::TextureFormat {
        surface.get_capabilities(&self.adapter).formats[0]
    }

    pub fn configure_surface(&self, surface: &wgpu::Surface, config: &wgpu::SurfaceConfiguration) {
        surface.configure(&self.device, config);
    }

    pub fn create_encoder(&self) -> wgpu::CommandEncoder {
        self.device.create_command_encoder(&Default::default())
    }

    pub fn submit_encoder(&self, encoder: wgpu::CommandEncoder) {
        self.queue.submit([encoder.finish()]);
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
}
