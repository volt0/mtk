use crate::graphics::Canvas;

use super::layout::{LayoutHint, Rect, Size, SizeConstraint};

pub type WidgetRef = Box<dyn Widget>;

pub trait Widget {
    fn measure(
        &self,
        constraint: &SizeConstraint,
        width_hint: LayoutHint,
        height_hint: LayoutHint,
    ) -> Size;
    fn layout(&self, rect: &Rect) -> Size;
    fn paint(&self, canvas: &mut Canvas, rect: &Rect);
}
