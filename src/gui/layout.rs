#[derive(Debug, Clone)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    #[inline]
    pub fn zero() -> Self {
        Size {
            width: 0.0,
            height: 0.0,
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

pub enum LayoutHint {
    Preferred,
    Expand,
    Shrink,
}
