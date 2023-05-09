use slotmap::DefaultKey;

use crate::gui::widget::{MountPoint, WidgetNode};
use crate::gui::WidgetId;

pub type WindowId = DefaultKey;

#[derive(Default)]
pub struct WindowConfig;

pub struct Window {}

impl Window {}

pub struct WindowBuilder {}

impl WindowBuilder {
    pub fn build(self) -> Window {
        Window {}
    }
}

pub struct WindowRootMount {}

impl MountPoint for WindowRootMount {
    fn mount(self, widget_node: WidgetNode) -> WidgetId {
        _ = widget_node;
        WidgetId::default()
    }
}
