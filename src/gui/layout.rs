use winit::dpi::LogicalSize;

#[derive(Debug, Clone)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl From<LogicalSize<f32>> for Size {
    fn from(value: LogicalSize<f32>) -> Self {
        Size {
            width: value.width,
            height: value.height,
        }
    }
}

impl Size {
    #[inline(always)]
    pub fn zero() -> Self {
        Size {
            width: 0.0,
            height: 0.0,
        }
    }

    #[inline(always)]
    pub fn to_rect(&self) -> Rect {
        Rect {
            x: 0.0,
            y: 0.0,
            width: self.width,
            height: self.height,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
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
    pub fn width_diff(&self) -> f32 {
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
