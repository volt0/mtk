use slotmap::{DefaultKey, SlotMap};

use crate::gui::widget::{MountPoint, WidgetNode};
use crate::gui::WidgetId;

pub type WindowId = DefaultKey;

#[derive(Default)]
pub struct WindowConfig;

#[derive(Default)]
pub struct WindowBuilder {
    nodes_pool: SlotMap<WidgetId, WidgetNode>,
    root: WidgetId,
}

impl WindowBuilder {
    pub fn build(self) -> Window {
        Window {
            nodes_pool: self.nodes_pool,
            root: self.root,
        }
    }
}

pub struct RootMount<'a> {
    pub builder: &'a mut WindowBuilder,
}

impl<'a> MountPoint for RootMount<'a> {
    fn mount(self, widget_node: WidgetNode) -> WidgetId {
        self.builder.root = self.builder.nodes_pool.insert(widget_node);
        self.builder.root
    }
}

pub struct Window {
    nodes_pool: SlotMap<WidgetId, WidgetNode>,
    root: WidgetId,
}

impl Window {}
