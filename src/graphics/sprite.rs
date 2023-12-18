use bytemuck::{Pod, Zeroable};
use num_traits::ToPrimitive;
use wgpu::Color;

use crate::gui::layout::Rect;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct Sprite {
    pub rect: Rect,
    pub sprite_offset: [f32; 2],
    pub center_offset: [f32; 2],
    pub color: [u8; 4],
    pub mode: u32,
}

impl Sprite {
    pub fn new_rect(rect: &Rect, color: &Color) -> Self {
        let color = [
            (color.r * 255.0).to_u8().unwrap(),
            (color.g * 255.0).to_u8().unwrap(),
            (color.b * 255.0).to_u8().unwrap(),
            (color.a * 255.0).to_u8().unwrap(),
        ];

        Sprite {
            rect: rect.clone(),
            sprite_offset: [0.0, 0.0],
            center_offset: [0.0, 0.0],
            color,
            mode: 0,
        }
    }
}
