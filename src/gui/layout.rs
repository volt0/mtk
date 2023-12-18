use bytemuck::{Pod, Zeroable};
use num_traits::ToPrimitive;
use winit::dpi::LogicalSize;

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct Position {
    pub x: u32,
    pub y: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl From<LogicalSize<f32>> for Size {
    fn from(value: LogicalSize<f32>) -> Self {
        Size {
            width: value.width.to_u32().unwrap(),
            height: value.height.to_u32().unwrap(),
        }
    }
}

impl Size {
    #[inline(always)]
    pub fn zero() -> Self {
        Size {
            width: 0,
            height: 0,
        }
    }

    #[inline(always)]
    pub fn to_rect(&self) -> Rect {
        Rect {
            x: 0,
            y: 0,
            width: self.width,
            height: self.height,
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    #[inline(always)]
    pub fn size(&self) -> Size {
        Size {
            width: self.width,
            height: self.height,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SizeConstraint {
    pub min: Size,
    pub max: Size,
}

impl SizeConstraint {
    #[inline(always)]
    pub fn width_diff(&self) -> u32 {
        self.max.width - self.min.width
    }
}

#[derive(Debug, Copy, Clone, Default)]
pub enum LayoutHint {
    #[default]
    Preferred,
    Expand,
    Shrink,
}
