use std::cell::OnceCell;

use wgpu::{Instance, Surface};
use winit::window::Window;

use super::graphics_context::GraphicsContext;
use super::renderer::Renderer;

pub struct GraphicsSystem {
    instance: Instance,
    context: OnceCell<GraphicsContext>,
}

impl GraphicsSystem {
    pub fn new() -> Self {
        let instance = Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            flags: Default::default(),
            dx12_shader_compiler: Default::default(),
            gles_minor_version: Default::default(),
        });
        GraphicsSystem {
            instance,
            context: OnceCell::default(),
        }
    }

    pub async fn init_surface(&self, native_window: &Window, width: u32, height: u32) -> Surface {
        let surface = unsafe { self.instance.create_surface(native_window).unwrap() };
        let context = self.get_or_init_context(&surface).await;
        context.configure_surface(&surface, width, height);
        surface
    }

    pub fn init_renderer(&self) -> Renderer {
        self.get_context().init_renderer()
    }

    pub fn redraw_all(&self, surface: &Surface, renderer: &Renderer) {
        let context = self.get_context();
        let frame = surface.get_current_texture().unwrap();
        context.redraw(&frame, &renderer);
        frame.present();
    }

    async fn get_or_init_context(&self, surface: &Surface) -> &GraphicsContext {
        if self.context.get().is_none() {
            self.context
                .set(GraphicsContext::new(&self.instance, &surface).await)
                .ok()
                .expect("graphics context initialized twice");
        }

        self.get_context()
    }

    fn get_context(&self) -> &GraphicsContext {
        self.context
            .get()
            .expect("graphics context was not initialized")
    }
}
