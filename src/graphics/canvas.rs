use std::ops::Range;

use bytemuck::cast_slice;
use glyph_brush::ab_glyph::FontArc;
use glyph_brush::{BrushAction, BrushError, GlyphBrushBuilder, Section, Text};
use num_traits::ToPrimitive;
use wgpu::{Buffer, Color, Queue};

use crate::gui::layout::Rect;

use super::renderer::Renderer;
use super::sprite::Sprite;

pub struct Canvas<'a> {
    sprites: Vec<Sprite>,
    renderer: &'a Renderer,
    queue: &'a Queue,
}

impl<'a> Canvas<'a> {
    pub(super) fn new(renderer: &'a Renderer, queue: &'a Queue) -> Self {
        Canvas {
            sprites: vec![],
            renderer,
            queue,
        }
    }

    pub fn draw_rect(&mut self, rect: &Rect, color: &Color) {
        self.sprites.push(Sprite::new_rect(rect, color));

        let font = FontArc::try_from_slice(include_bytes!("../../.tmp/Jost-Regular.ttf")).unwrap();
        let mut glyph_brush = GlyphBrushBuilder::using_font(font).build();
        glyph_brush.queue(Section::default().add_text(Text::new("ABCDEF")));

        match glyph_brush.process_queued(
            |rect, tex_data| {
                self.renderer.update_font(
                    Rect {
                        x: rect.min[0].to_i32().unwrap(),
                        y: rect.min[1].to_i32().unwrap(),
                        width: rect.max[0],
                        height: rect.max[1],
                    },
                    tex_data,
                    &self.queue,
                )
            },
            |vertex_data| Sprite {
                rect: Rect {
                    x: vertex_data.pixel_coords.min.x.to_i32().unwrap(),
                    y: vertex_data.pixel_coords.min.y.to_i32().unwrap(),
                    width: vertex_data.pixel_coords.max.x.to_u32().unwrap(),
                    height: vertex_data.pixel_coords.max.y.to_u32().unwrap(),
                },
                sprite_offset: [vertex_data.tex_coords.min.x, vertex_data.tex_coords.min.y],
                center_offset: [vertex_data.tex_coords.max.x, vertex_data.tex_coords.max.y],
                color: [255, 255, 255, 255],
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
    }

    pub fn deploy(&mut self, vbo: &Buffer, queue: &Queue) -> Range<u32> {
        let num_sprites = self.sprites.len();
        queue.write_buffer(&vbo, 0, cast_slice(&self.sprites.drain(..).as_slice()));
        0..num_sprites.to_u32().unwrap()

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
