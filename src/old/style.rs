use bytemuck::{Pod, Zeroable};

#[derive(Copy, Clone, Pod, Zeroable)]
#[repr(C)]
pub struct Color([u8; 4]);

impl Color {
    pub const BLACK: Color = Color([0, 0, 0, 255]);
    pub const RED: Color = Color([255, 0, 0, 255]);
    pub const GREEN: Color = Color([0, 255, 0, 255]);
    pub const BLUE: Color = Color([0, 0, 255, 255]);
    pub const YELLOW: Color = Color([255, 0, 255, 255]);
    pub const WHITE: Color = Color([255, 255, 255, 255]);

    #[inline(always)]
    pub fn from_hex_int(value: u32) -> Self {
        Color(value.to_be_bytes())
    }
}
