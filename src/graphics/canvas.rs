use std::cell::Cell;
use std::mem::size_of;

use bytemuck::cast_slice;
use glyph_brush::ab_glyph::FontArc;
use glyph_brush::{BrushAction, GlyphBrushBuilder, Section, Text};
use num_traits::ToPrimitive;
use wgpu::{Device, Queue, RenderPass};

use crate::gui::layout::Rect;
use crate::gui::style::Color;

use super::renderer::Renderer;
use super::sprite::Sprite;

pub struct Canvas<'a> {
    renderer: &'a Renderer,
    queue: &'a Queue,
    render_pass: RenderPass<'a>,
    vbo_offset: Cell<u64>,
}

impl<'a> Canvas<'a> {
    pub(super) fn new(
        renderer: &'a Renderer,
        device: &Device,
        queue: &'a Queue,
        render_pass: RenderPass<'a>,
    ) -> Self {
        let vbo = device.create_buffer(&wgpu::BufferDescriptor {
            size: 0xffff,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
            label: None,
        });

        Canvas {
            renderer,
            queue,
            render_pass,
            vbo_offset: Cell::new(0),
        }
    }

    pub fn draw_rect(&mut self, rect: &Rect, color: Color) {
        let sprites = [Sprite::new_rect(rect, color)];
        self.flush(&sprites);
    }

    pub fn draw_text(&mut self, rect: &Rect) {
        let font = FontArc::try_from_slice(include_bytes!("../../.tmp/Jost-Regular.ttf")).unwrap();
        let mut brush = GlyphBrushBuilder::using_font(font).build();
        brush.queue(Section::default().add_text(Text::new("ABCD Lorem ipsum").with_scale(25.0)));

        let result = brush
            .process_queued(
                |rect, tex_data| {
                    self.renderer.update_font(
                        rect.min[0]..rect.max[0],
                        rect.min[1]..rect.max[1],
                        tex_data,
                        &self.queue,
                    )
                },
                |vertex_data| Sprite {
                    rect: Rect {
                        x: rect.x + vertex_data.pixel_coords.min.x,
                        y: rect.y + vertex_data.pixel_coords.min.y,
                        width: vertex_data.pixel_coords.width(),
                        height: vertex_data.pixel_coords.height(),
                    },
                    sprite_offset: [vertex_data.tex_coords.min.x, vertex_data.tex_coords.min.y],
                    center_offset: [vertex_data.tex_coords.max.x, vertex_data.tex_coords.max.y],
                    color: Color::WHITE,
                    mode: 3,
                },
            )
            .unwrap();

        if let BrushAction::Draw(ref vertices) = result {
            self.flush(vertices);
        }
    }

    pub fn flush(&mut self, sprites: &[Sprite]) {
        const SIZEOF_SPRITE: u64 = size_of::<Sprite>() as u64;

        let range = {
            let vbo_offset = self.vbo_offset.get();
            let vbo_len = vbo_offset + sprites.len().to_u64().unwrap();
            self.queue.write_buffer(
                &self.renderer.vbo,
                vbo_offset * SIZEOF_SPRITE,
                cast_slice(&sprites),
            );
            self.vbo_offset.set(vbo_len);
            (vbo_offset as u32)..(vbo_len as u32)
        };

        {
            let render_pass = &mut self.render_pass;
            render_pass.set_pipeline(&self.renderer.pipeline);
            render_pass.set_bind_group(0, &self.renderer.viewport_bind_group, &[]);
            render_pass.set_bind_group(1, &self.renderer.buffers_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.renderer.vbo.slice(..));
            render_pass.draw(0..4, range);
        }
    }
}
