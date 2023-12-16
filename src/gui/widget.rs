use super::layout::{Size, SizeConstraint};

pub type WidgetRef = Box<dyn Widget>;

pub trait Widget {
    fn measure(&self, constraint: &SizeConstraint) -> SizeConstraint;
    fn layout(&self, constraint: &SizeConstraint) -> Size;
}
