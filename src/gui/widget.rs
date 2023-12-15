use crate::gui::geometry::{Size, SizeConstraint};

pub trait Widget {
    fn measure(&self, constraint: &SizeConstraint) -> SizeConstraint;
    fn layout(&self, constraint: &SizeConstraint) -> Size;
}
