use std::default::Default;
use std::marker::PhantomData;

use slotmap::DefaultKey;
use winit::event_loop::EventLoop;

use crate::gui::widget::{MountPoint, WidgetNode};
use crate::gui::WidgetId;

pub type WindowId = DefaultKey;

#[derive(Default)]
pub struct WindowConfig;

pub struct WindowBuilder {}

impl WindowBuilder {
    pub fn root_mount(&self) -> WindowRootMount {
        WindowRootMount {
            // app_context: self.app_context,
            _tmp: PhantomData
        }
    }

    pub(super) fn new() -> Self {
        WindowBuilder {}
    }

    pub(super) fn build(self, event_loop: &EventLoop<()>) -> Window {
        let inner = winit::window::WindowBuilder::new()
            .build(event_loop)
            .unwrap();
        Window { inner }
    }
}

#[repr(transparent)]
pub struct WindowRootMount<'a> {
    // app_context: &'a ApplicationContext,
    _tmp: PhantomData<&'a ()>
}

impl<'a> MountPoint for WindowRootMount<'a> {
    fn mount(self, widget_node: WidgetNode) -> WidgetId {
        // _ = widget_node;
        WidgetId::default()
    }
}

pub struct Window {
    inner: winit::window::Window,
}
