use std::cell::RefCell;
use std::rc::Rc;
use wgpu::CompositeAlphaMode;

use winit::window::Window;

use super::window_graphics::WindowGraphics;

pub struct ApplicationGraphics {
    instance: wgpu::Instance,
    inner: RefCell<Option<Rc<ApplicationGraphicsInner>>>,
}

pub struct ApplicationGraphicsInner {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: wgpu::Adapter,
}

impl ApplicationGraphics {
    pub fn new() -> Self {
        let instance = wgpu::Instance::new(wgpu::Backends::all());
        ApplicationGraphics {
            instance,
            inner: RefCell::new(None),
        }
    }

    pub async fn init_window(
        &self,
        native_window: &Window,
        width: u32,
        height: u32,
    ) -> WindowGraphics {
        let surface = unsafe { self.instance.create_surface(native_window) };

        let inner = {
            let mut inner_ref = self.inner.borrow_mut();
            if inner_ref.is_none() {
                let adapter_options = wgpu::RequestAdapterOptions {
                    compatible_surface: Some(&surface),
                    ..Default::default()
                };

                let adapter = self
                    .instance
                    .request_adapter(&adapter_options)
                    .await
                    .unwrap();

                let device_descriptor = wgpu::DeviceDescriptor::default();
                let (device, queue) = adapter
                    .request_device(&device_descriptor, None)
                    .await
                    .unwrap();

                inner_ref.replace(Rc::new(ApplicationGraphicsInner {
                    device,
                    queue,
                    adapter,
                }));
            }

            inner_ref.as_ref().unwrap().clone()
        };

        let surface_format = surface.get_supported_formats(&inner.adapter)[0];
        surface.configure(
            &inner.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: surface_format,
                width,
                height,
                present_mode: wgpu::PresentMode::Mailbox,
                alpha_mode: CompositeAlphaMode::Auto,
            },
        );

        WindowGraphics::new(surface, inner)
    }
}
