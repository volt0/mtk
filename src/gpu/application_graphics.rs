use std::cell::RefCell;
use std::rc::Rc;
use wgpu::CompositeAlphaMode;

use winit::window::Window;

use super::window_graphics::WindowGraphics;

pub struct ApplicationGraphics {
    instance: wgpu::Instance,
    inner: RefCell<Option<Rc<ApplicationGraphicsInner>>>,
}

pub(super) struct ApplicationGraphicsInner {
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) adapter: wgpu::Adapter,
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
        window: &Window,
        //     window_size: &PhysicalSize<u32>,
        width: u32,
        height: u32,
    ) -> WindowGraphics {
        let surface = unsafe { self.instance.create_surface(window) };

        {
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
        }

        let inner_ref = self.inner.borrow();
        let inner = inner_ref.as_ref().unwrap().clone();

        let surface_format = surface.get_supported_formats(&inner.adapter)[0];
        surface.configure(
            &inner.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: surface_format,
                width,
                height,
                present_mode: wgpu::PresentMode::Mailbox,
                alpha_mode: CompositeAlphaMode::Auto
            },
        );

        //     let viewport = Viewport::create(&device, &window_size);

        // let color_targets = [wgpu::ColorTargetState {
        //     format: surface_format,
        //     blend: Some(wgpu::BlendState::ALPHA_BLENDING),
        //     write_mask: Default::default(),
        // }];
        // let text_drawer = TextDrawer::create(&device, &viewport, &color_targets);
        // text_drawer.flush(&queue);

        //     self.inner.replace(Some(RenderContext { device, queue }));
        //     WindowRenderer { surface, viewport }

        WindowGraphics::new(surface, inner)
    }

    // pub fn render_window(&self, window_renderer: &WindowRenderer) {
    //     let context_ref = self.inner.borrow();
    //     let context = context_ref.as_ref().unwrap();
    //     window_renderer.render(context);
    // }
}
