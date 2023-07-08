use std::default::Default;
use std::marker::PhantomData;

use winit::event::WindowEvent;
use winit::window::{Window as WindowInner, WindowId};

use crate::gui::widget::{MountPoint, WidgetNode};
use crate::gui::WidgetId;

#[derive(Default)]
pub struct WindowConfig;

pub struct Window {
    inner: WindowInner,
}

impl Window {
    pub(crate) fn new(inner: WindowInner) -> Self {
        Window { inner }
    }

    pub(crate) fn id(&self) -> WindowId {
        self.inner.id()
    }

    pub(crate) fn handle_event(&self, event: &WindowEvent) {
        dbg!(event);

        // self.inner.req
        // match event {
        //     WindowEvent::CloseRequested => {
        //         control_flow.set_exit();
        //     }
        //
        //     WindowEvent::Resized(size) => {
        //         // surface_config.width = size.width;
        //         // surface_config.height = size.height;
        //         // surface.configure(&device, &surface_config);
        //     }
        //
        //     _ => {}
        // }
    }

    pub(crate) fn redraw(&self) {
        // let surface = unsafe { instance.create_surface(&window) }.unwrap();
        // =====
        // let output = surface.get_current_texture().unwrap();
        // let mut encoder = device
        //     .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        //
        // let view = output
        //     .texture
        //     .create_view(&wgpu::TextureViewDescriptor::default());
        //
        // {
        //     let _ = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        //         label: None,
        //         color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        //             view: &view,
        //             resolve_target: None,
        //             ops: wgpu::Operations {
        //                 load: wgpu::LoadOp::Clear(wgpu::Color {
        //                     r: 0.1,
        //                     g: 0.2,
        //                     b: 0.3,
        //                     a: 1.0,
        //                 }),
        //                 store: true,
        //             },
        //         })],
        //         depth_stencil_attachment: None,
        //     });
        // }
        //
        // queue.submit(std::iter::once(encoder.finish()));
        // output.present();
    }
}

#[derive(Default)]
pub struct WindowRootMount<'a> {
    _tmp: PhantomData<&'a ()>,
}

impl<'a> MountPoint for WindowRootMount<'a> {
    fn mount(self, widget_node: WidgetNode) -> WidgetId {
        _ = widget_node;
        WidgetId::default()
    }
}
