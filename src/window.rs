use std::sync::Arc;

use winit::dpi::PhysicalSize;
use winit::event_loop::OwnedDisplayHandle;

use crate::renderer::Renderer;

pub type NativeWindow = winit::window::Window;

pub struct Window {
    instance: wgpu::Instance,
    native_window: Arc<NativeWindow>,
    size: PhysicalSize<u32>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_format: wgpu::TextureFormat,
    renderer: Renderer,
}

impl Window {
    pub async fn new(display: OwnedDisplayHandle, native_window: Arc<NativeWindow>) -> Window {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(display),
        ));

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .unwrap();

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .unwrap();

        let surface = instance.create_surface(native_window.clone()).unwrap();
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps.formats[0];

        let renderer = Renderer::new(&device, surface_format.clone());
        renderer.update_buffer(&queue);

        let window = Window {
            size: native_window.inner_size(),
            instance,
            native_window,
            device,
            queue,
            surface,
            surface_format,
            renderer,
        };
        window.configure_surface();
        window
    }

    pub fn request_redraw(&self) {
        self.native_window.request_redraw();
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        self.size = size;
        self.renderer.resize(&self.size, &self.queue);
        self.configure_surface();
    }

    pub fn render(&mut self) {
        let surface_texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Timeout => return,
            wgpu::CurrentSurfaceTexture::Suboptimal(_) | wgpu::CurrentSurfaceTexture::Outdated => {
                self.configure_surface();
                return;
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.surface = self
                    .instance
                    .create_surface(self.native_window.clone())
                    .unwrap();
                self.configure_surface();
                return;
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                unreachable!("No error scope registered, so validation errors will panic")
            }
        };

        let texture_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor {
                ..Default::default()
            });

        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.renderer.render(&mut encoder, &texture_view);
        self.queue.submit([encoder.finish()]);
        self.native_window.pre_present_notify();
        surface_texture.present();
    }

    fn configure_surface(&self) {
        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: self.surface_format,
            view_formats: vec![],
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            width: self.size.width,
            height: self.size.height,
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::AutoVsync,
        };
        self.surface.configure(&self.device, &surface_config);
    }
}
