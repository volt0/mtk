use bytemuck::cast_slice;
use glyph_brush::ab_glyph::FontArc;
use glyph_brush::{BrushAction, BrushError, GlyphBrushBuilder, Section, Text};
use num_traits::ToPrimitive;
use wgpu::{Queue, RenderPass};

use crate::gui::layout::Rect;
use crate::gui::style::Color;

use super::renderer::Renderer;
use super::sprite::Sprite;

pub struct Canvas<'a> {
    sprites: Vec<Sprite>,
    renderer: &'a Renderer,
    queue: &'a Queue,
    render_pass: RenderPass<'a>,
    vbo_offset: u32,
}

impl<'a> Canvas<'a> {
    pub(super) fn new(
        renderer: &'a Renderer,
        queue: &'a Queue,
        render_pass: RenderPass<'a>,
    ) -> Self {
        Canvas {
            sprites: vec![],
            renderer,
            queue,
            render_pass,
            vbo_offset: 0,
        }
    }

    pub fn draw_rect(&mut self, rect: &Rect, color: Color) {
        self.sprites.push(Sprite::new_rect(rect, color));
        self.render();
    }

    pub fn draw_text(&mut self, rect: &Rect) {
        let font = FontArc::try_from_slice(include_bytes!("../../.tmp/Jost-Regular.ttf")).unwrap();
        let mut glyph_brush = GlyphBrushBuilder::using_font(font).build();
        glyph_brush
            .queue(Section::default().add_text(Text::new("ABCD Lorem ipsum").with_scale(25.0)));

        match glyph_brush.process_queued(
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
        ) {
            Ok(BrushAction::Draw(ref vertices)) => {
                self.sprites.extend(vertices.iter());
            }
            Ok(BrushAction::ReDraw) => {
                dbg!();
            }
            Err(BrushError::TextureTooSmall { suggested }) => {
                dbg!(suggested);
                // Enlarge texture + glyph_brush texture cache and retry.
            }
        }

        // let mut glyph_sprite = Sprite::new_rect(rect, Color::WHITE);
        // glyph_sprite.rect.width = 12.0;
        // glyph_sprite.rect.height = 14.0;
        // glyph_sprite.sprite_offset = [0.00390625, 0.00390625];
        // glyph_sprite.center_offset = [0.05078125, 0.05859375];
        // glyph_sprite.mode = 3;
        // self.sprites.push(glyph_sprite);
    }

    pub fn render(&mut self) {
        let num_sprites = self.sprites.len().to_u32().unwrap();
        self.queue
            .write_buffer(&self.renderer.vbo, 0, cast_slice(&self.sprites.as_slice()));

        {
            let render_pass = &mut self.render_pass;
            render_pass.set_pipeline(&self.renderer.pipeline);
            render_pass.set_bind_group(0, &self.renderer.viewport_bind_group, &[]);
            render_pass.set_bind_group(1, &self.renderer.buffers_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.renderer.vbo.slice(..));
            render_pass.draw(0..4, self.vbo_offset..num_sprites);
        }

        self.vbo_offset += num_sprites;

        // Sprite {
        //     position: [100, 100],
        //     size: [64, 64],
        //     sprite_offset: [0, 0],
        //     center_offset: [0, 0],
        //     color: [255, 127, 0, 255],
        //     mode: 0,
        // },
        // Sprite {
        //     position: [200, 100],
        //     size: [200, 200],
        //     sprite_offset: [0, 0],
        //     center_offset: [0, 0],
        //     color: [255, 127, 0, 255],
        //     mode: 1,
        // },
        // Sprite {
        //     position: [400, 100],
        //     size: [200, 200],
        //     sprite_offset: [0, 0],
        //     center_offset: [0, 0],
        //     color: [0, 127, 255, 255],
        //     mode: 3,
        // },
    }
}
