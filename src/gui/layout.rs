use super::geometry::{Size, SizeConstraint};
use super::widget::WidgetId;

pub struct LayoutContext {}

impl LayoutContext {
    pub fn layout_widget(&mut self, widget_id: WidgetId, constraint: SizeConstraint) -> Size {
        _ = widget_id;
        _ = constraint;
        Size::zero()
    }
}

// pub struct LayoutSystem;
//
// impl Drop for LayoutSystem {
//     fn drop(&mut self) {
//         dbg!();
//     }
// }
//
// impl<'a> System<'a> for LayoutSystem {
//     type SystemData = (
//         Read<'a, RootWidget>,
//         ReadStorage<'a, WidgetComponent>,
//         WriteStorage<'a, Area>,
//     );
//
//     fn run(&mut self, (root_widget, widgets, mut areas): Self::SystemData) {
//         dbg!();
//         let root = root_widget.0.unwrap();
//         let mut layout_context = LayoutContext {
//             widgets: &widgets,
//             areas: &mut areas,
//         };
//
//         let constraint = SizeConstraint {
//             min: Size {
//                 width: 0.0,
//                 height: 0.0,
//             },
//             max: Size {
//                 width: 640.0,
//                 height: 480.0,
//             },
//         };
//
//         layout_context.layout_widget(root, constraint);
//
//         // if let Some((root_widget, root_area)) = (&widget, &area).join().get(root, &entities) {
//         //     // dbg!(root_area);
//         //     // dbg!(root_widget.0.iter_children().collect::<Vec<Entity>>());
//         // }
//     }
// }

// pub struct LayoutContext<'a, 'b> {
//     widgets: &'a ReadStorage<'b, WidgetComponent>,
//     areas: &'a mut WriteStorage<'b, Area>,
// }
//
// impl<'a, 'b> LayoutContext<'a, 'b> {
//     pub fn layout_widget(&mut self, widget_id: Entity, constraint: SizeConstraint) -> Size {
//         let widget = self.widgets.get(widget_id).unwrap();
//
//         widget.0.layout(self, constraint)
//     }
// }

// pub enum MeasureRule {
//     Passthrough,
//     Custom(Box<dyn FnOnce(SizeConstraint) -> SizeConstraint>)
// }
//
// pub enum ArrangeRule {
//     Fixed(f32),
//     Grow,
//     GrowTo(f32),
//     Shrink,
//     ShrinkTo(f32),
// }

// pub struct Area {
//     pub size: Size,
// }
//
// impl Default for Area {
//     fn default() -> Self {
//         Area { size: Size::zero() }
//     }
// }
//
// impl Component for Area {
//     type Storage = VecStorage<Self>;
// }
