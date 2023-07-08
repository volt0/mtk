use std::iter::empty;

use slotmap::DefaultKey;

use super::geometry::{Size, SizeConstraint};
use super::layout::LayoutContext;

pub type WidgetId = DefaultKey;

pub trait Widget {
    fn iter_children<'a>(&'a self) -> Box<dyn Iterator<Item = WidgetId> + 'a> {
        Box::new(empty::<WidgetId>())
    }

    fn layout(&self, context: &mut LayoutContext, constraint: SizeConstraint) -> Size;
}

pub struct WidgetNode {

}

impl WidgetNode {
    pub fn new(widget_impl: Box<dyn Widget>) -> Self {
        _ = widget_impl;
        WidgetNode {}
    }
}

// pub type MountCallback = FnOnce(WidgetNode) -> WidgetId;

pub trait MountPoint {
    fn mount(self, widget_node: WidgetNode) -> WidgetId;
}

pub trait WidgetAllocator {
    fn alloc(self, widget_node: WidgetNode) -> WidgetId;
}

// impl Component for WidgetComponent {
//     type Storage = VecStorage<Self>;
// }

// #[derive(Default, Debug)]
// pub struct RootWidget(pub Option<Entity>);

// pub trait Widget: Send + Sync {
//     fn iter_children<'a>(&'a self) -> Box<dyn Iterator<Item = Entity> + 'a> {
//         Box::new(empty::<Entity>())
//     }
//
//     fn layout(&self, context: &mut LayoutContext, constraint: SizeConstraint) -> Size;
// }
