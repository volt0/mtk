use mtk::gui::run_app;

mod demo_widgets {
    use mtk::gui::Widget;

//     use mtk::gui::geometry::{Size, SizeConstraint};
//     use mtk::gui::widget::{MountPoint, WidgetNode};
//     use mtk::gui::{LayoutContext, Widget, WidgetId};
//
//     struct DemoContainer {
//         children: Vec<WidgetId>,
//     }
//
//     impl Widget for DemoContainer {
//         fn iter_children<'a>(&'a self) -> Box<dyn Iterator<Item = WidgetId> + 'a> {
//             Box::new(self.children.iter().cloned())
//         }
//
//         fn layout(&self, context: &mut LayoutContext, constraint: SizeConstraint) -> Size {
//             let item_constraint = SizeConstraint {
//                 min: Size {
//                     width: constraint.min.width / (self.children.len() as f32),
//                     height: constraint.min.height,
//                 },
//                 max: Size {
//                     width: constraint.max.width / (self.children.len() as f32),
//                     height: constraint.max.height,
//                 },
//             };
//
//             let mut size = Size {
//                 width: 0.0,
//                 height: constraint.max.height,
//             };
//             for child_widget_id in self.children.iter() {
//                 let item_size =
//                     context.layout_widget(child_widget_id.clone(), item_constraint.clone());
//                 size.width += item_size.width;
//             }
//
//             Size {
//                 width: size.width,
//                 height: size.height,
//             }
//         }
//     }
//
//     #[derive(Default)]
//     pub struct DemoContainerBuilder {
//         children: Vec<WidgetId>,
//     }
//
//     impl DemoContainerBuilder {
//         pub fn more(&mut self) -> DemoContainerMount {
//             DemoContainerMount { builder: self }
//         }
//
//         fn build(self) -> DemoContainer {
//             DemoContainer {
//                 children: self.children,
//             }
//         }
//     }
//
//     pub struct DemoContainerMount<'a> {
//         builder: &'a mut DemoContainerBuilder,
//     }
//
//     impl<'a> MountPoint for DemoContainerMount<'a> {
//         fn mount(self, widget_node: WidgetNode) -> WidgetId {
//             _ = widget_node;
//             let widget_id = WidgetId::default();
//             self.builder.children.push(widget_id);
//             widget_id
//         }
//     }
//
//     pub fn create_demo_container(
//         mount_point: impl MountPoint,
//         ctor: impl FnOnce(&mut DemoContainerBuilder),
//     ) -> WidgetId {
//         let mut builder = DemoContainerBuilder::default();
//         ctor(&mut builder);
//         let container = builder.build();
//         let node = WidgetNode::new(Box::new(container));
//         mount_point.mount(node)
//     }
//
    pub struct DemoWidget;

    impl Widget for DemoWidget {}
//         fn layout(&self, _: &mut LayoutContext, constraint: SizeConstraint) -> Size {
//             Size {
//                 width: constraint.max.width,
//                 height: constraint.max.height,
//             }
//         }
//     }
//
//     pub fn create_demo_widget(mount_point: impl MountPoint) -> WidgetId {
//         let node = WidgetNode::new(Box::new(DemoWidget));
//         mount_point.mount(node)
//     }
}

fn main() {
    use demo_widgets::*;

    run_app(&Default::default(), |ctx| {
        ctx.create_window(Box::new(DemoWidget));
        // context.add_window(|root_mount| {
        //     create_demo_container(root_mount, |builder| {
        //         create_demo_widget(builder.more());
        //         create_demo_container(builder.more(), |builder| {
        //             create_demo_widget(builder.more());
        //             create_demo_widget(builder.more());
        //         });
        //     });
        // });
    });
}
