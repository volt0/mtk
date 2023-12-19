use bytemuck::{Pod, Zeroable};

use crate::gui::layout::Rect;
use crate::gui::style::Color;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct Sprite {
    pub rect: Rect,
    pub sprite_offset: [f32; 2],
    pub center_offset: [f32; 2],
    pub color: Color,
    pub mode: u32,
}

impl Sprite {
    pub fn new_rect(rect: &Rect, color: Color) -> Self {
        Sprite {
            rect: rect.clone(),
            sprite_offset: [0.0, 0.0],
            center_offset: [0.0, 0.0],
            color,
            mode: 0,
        }
    }
}
