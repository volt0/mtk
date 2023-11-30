use wgpu::Surface;

use super::GraphicsContext;

pub struct WindowRenderer<'a> {
    surface: &'a Surface,
}

impl<'a> WindowRenderer<'a> {
    pub fn new(surface: &'a Surface) -> Self {
        WindowRenderer { surface }
    }

    pub fn render(&self, ctx: &GraphicsContext) {
        let frame = self.surface.get_current_texture().unwrap();

        let view_descriptor = wgpu::TextureViewDescriptor::default();
        let view = frame.texture.create_view(&view_descriptor);

        ctx.render(|encoder| {
            #[allow(unused)]
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.5,
                            g: 0.6,
                            b: 0.7,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        });

        frame.present();
    }
}
