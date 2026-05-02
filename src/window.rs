use std::rc::Rc;
use std::sync::{Arc, Weak};

use crate::application::Application;
use crate::render::context::RenderContext;
use crate::render::pipeline::{InstanceRaw, Pipeline};

pub type WindowSize = winit::dpi::PhysicalSize<u32>;
pub type NativeWindow = winit::window::Window;

pub struct Window {
    app: Rc<Application>,
    native_window: Weak<NativeWindow>,
}

impl Window {
    pub(crate) fn new(app: Rc<Application>, native_window: &Arc<NativeWindow>) -> Rc<Self> {
        let native_window = Arc::downgrade(native_window);
        Rc::new(Self { app, native_window })
    }

    pub fn set_title(&self, title: &str) {
        self.native_window().set_title(title);
    }

    #[inline]
    pub fn application(&self) -> &Rc<Application> {
        &self.app
    }

    #[inline]
    fn native_window(&self) -> Arc<NativeWindow> {
        self.native_window.upgrade().expect("Window was dropped")
    }
}

pub struct WindowBackend {
    native_window: Arc<NativeWindow>,
    size: WindowSize,
    surface: wgpu::Surface<'static>,
    surface_format: wgpu::TextureFormat,
    pipeline: Pipeline,
    instance_buffer: wgpu::Buffer,
}

impl WindowBackend {
    pub fn new(native_window: Arc<NativeWindow>, context: &RenderContext) -> Self {
        let size = native_window.inner_size();
        let logical_size = size.to_logical(1.0);

        let instance_buffer = context.device().create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: size_of::<InstanceRaw>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let surface = context.create_surface(native_window.clone());
        let surface_format = context.get_surface_format(&surface);

        let pipeline = Pipeline::new(logical_size, &surface_format, context.device());
        let window = Self {
            native_window,
            size,
            surface,
            surface_format,
            pipeline,
            instance_buffer,
        };
        window.configure_surface(context);
        window
    }

    pub fn resize(&mut self, context: &RenderContext, new_size: WindowSize) {
        self.size = new_size;
        self.configure_surface(context);
    }

    pub fn render(&mut self, context: &RenderContext) {
        let surface_texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Timeout => {
                return;
            }
            wgpu::CurrentSurfaceTexture::Suboptimal(_) | wgpu::CurrentSurfaceTexture::Outdated => {
                self.configure_surface(context);
                return;
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.surface = context.create_surface(self.native_window.clone());
                self.configure_surface(context);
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

        {
            let mut encoder = context.create_encoder();

            let instance_data = [InstanceRaw {
                position: [100.0, 100.0],
            }];

            context.queue().write_buffer(
                &self.instance_buffer,
                0,
                bytemuck::cast_slice(&instance_data),
            );

            self.pipeline
                .render(&texture_view, &mut encoder, &self.instance_buffer);

            context.submit_encoder(encoder);
        }

        self.native_window.pre_present_notify();
        surface_texture.present();
    }

    fn configure_surface(&self, context: &RenderContext) {
        context.configure_surface(
            &self.surface,
            &wgpu::SurfaceConfiguration {
                format: self.surface_format,
                width: self.size.width,
                height: self.size.height,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                desired_maximum_frame_latency: 2,
                present_mode: wgpu::PresentMode::AutoVsync,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: vec![],
            },
        );
    }
}
