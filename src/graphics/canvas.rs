use bytemuck::cast_slice;
use wgpu::{Buffer, Color, Queue};

use crate::graphics::sprite::Sprite;
use crate::gui::layout::Rect;

pub struct Canvas {
    sprites: Vec<Sprite>,
}

impl Canvas {
    pub fn new() -> Self {
        Canvas { sprites: vec![] }
    }

    pub fn draw_rect(&mut self, rect: &Rect, color: &Color) {
        self.sprites.push(Sprite::new_rect(rect, color))
    }

    pub fn deploy(&mut self, vbo: &Buffer, queue: &Queue) {
        queue.write_buffer(&vbo, 0, cast_slice(&self.sprites.drain(..).as_slice()));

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
