use std::rc::Rc;

use super::application_graphics::ApplicationGraphicsInner;

pub struct WindowGraphics {
    surface: wgpu::Surface,
    app_graphics: Rc<ApplicationGraphicsInner>,
}

impl WindowGraphics {
    pub(super) fn new(surface: wgpu::Surface, app_graphics: Rc<ApplicationGraphicsInner>) -> Self {
        WindowGraphics {
            surface,
            app_graphics,
        }
    }

    pub fn render(&self) {
        let frame = self.surface.get_current_texture().unwrap();
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .app_graphics
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        {
            let mut _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.5,
                            g: 0.5,
                            b: 0.5,
                            a: 1.0,
                        }),
                        store: true,
                    },
                })],
                depth_stencil_attachment: None,
            });

            // let num_instances = self.text_drawer.vbo_used.get();
            // render_pass.set_pipeline(&self.text_drawer.pipeline);
            // render_pass.set_bind_group(0, self.viewport.ubo_bind_group(), &[]);
            // render_pass.set_bind_group(1, &self.text_drawer.diffuse_bind_group, &[]);
            // render_pass.set_vertex_buffer(0, self.text_drawer.vertex_buffer.slice(..));
            // render_pass.draw(0..4, 0..num_instances);

            // f(&text_brush, &mut render_pass, &viewport);
            // self.text_drawer.graphics(&mut render_pass, &self.viewport);
            // render_pass.set_pipeline(&text_brush.pipeline);
            // render_pass.set_bind_group(0, self.viewport.ubo_bind_group(), &[]);
            // render_pass.set_bind_group(1, &text_brush.diffuse_bind_group, &[]);
            // render_pass.set_vertex_buffer(0, text_brush.vertex_buffer.slice(..));
            // let n = 4;
            // render_pass.draw(0..4, 0..n);
        }

        let command_buffer = encoder.finish();
        self.app_graphics.queue.submit(Some(command_buffer));
        frame.present();
    }
}
