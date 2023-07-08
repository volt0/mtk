use std::iter::empty;

use specs::{Component, Entity, VecStorage};

use super::geometry::{Size, SizeConstraint};
use super::layout::LayoutContext;

pub trait Widget: Send + Sync {
    fn iter_children<'a>(&'a self) -> Box<dyn Iterator<Item = Entity> + 'a> {
        Box::new(empty::<Entity>())
    }

    fn layout(&self, context: &mut LayoutContext, constraint: SizeConstraint) -> Size;
}

pub struct WidgetComponent(pub Box<dyn Widget>);

impl Component for WidgetComponent {
    type Storage = VecStorage<Self>;
}

#[derive(Default, Debug)]
pub struct RootWidget(pub Option<Entity>);
