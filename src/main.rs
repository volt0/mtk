use mtk::gui::run_app;

// mod demo_widgets {
//     use std::cell::RefCell;
//
//     use num_traits::ToPrimitive;
//
//     use mtk::graphics::Canvas;
//     use mtk::gui::layout::{LayoutHint, Rect, Size, SizeConstraint};
//     use mtk::gui::style::Color;
//     use mtk::gui::widget::WidgetRef;
//     use mtk::gui::Widget;
//
//     pub struct DemoContainer {
//         slots: Vec<DemoContainerSlot>,
//     }
//
//     struct DemoContainerSlot {
//         widget: WidgetRef,
//         inner: RefCell<DemoContainerSlotInner>,
//     }
//
//     struct DemoContainerSlotInner {
//         rect: Rect,
//     }
//
//     impl Widget for DemoContainer {
//         fn measure(&self, constraint: &SizeConstraint, _: LayoutHint, _: LayoutHint) -> Size {
//             constraint.max.clone()
//         }
//
//         fn layout(&self, rect: &Rect) -> Size {
//             let num_slots = self.slots.len().to_f32().unwrap();
//             let stride = rect.width / num_slots;
//
//             let mut x = rect.x;
//             for slot in self.slots.iter() {
//                 let slot_rect = Rect {
//                     x,
//                     y: rect.y,
//                     width: stride,
//                     height: rect.height,
//                 };
//
//                 let _ = slot.widget.layout(&slot_rect);
//                 {
//                     let mut inner = slot.inner.borrow_mut();
//                     inner.rect = slot_rect;
//                 }
//
//                 x += stride;
//             }
//
//             rect.size()
//         }
//
//         fn paint(&self, canvas: &mut Canvas, _: &Rect) {
//             for slot in self.slots.iter() {
//                 let inner = slot.inner.borrow();
//                 slot.widget.paint(canvas, &inner.rect);
//             }
//         }
//     }
//
//     pub struct DemoWidget(Color);
//
//     impl Widget for DemoWidget {
//         fn measure(&self, constraint: &SizeConstraint, _: LayoutHint, _: LayoutHint) -> Size {
//             constraint.max.clone()
//         }
//
//         fn layout(&self, rect: &Rect) -> Size {
//             rect.size()
//         }
//
//         fn paint(&self, canvas: &mut Canvas, rect: &Rect) {
//             canvas.draw_rect(rect, self.0);
//             canvas.draw_text(rect);
//         }
//     }
//
//     pub fn create_demo_container(children: impl IntoIterator<Item = WidgetRef>) -> WidgetRef {
//         let mut slots = vec![];
//         for item in children {
//             slots.push(DemoContainerSlot {
//                 widget: item,
//                 inner: RefCell::new(DemoContainerSlotInner {
//                     rect: Size::zero().to_rect(),
//                 }),
//             })
//         }
//         Box::new(DemoContainer { slots })
//     }
//
//     pub fn create_demo_widget(color: Color) -> WidgetRef {
//         Box::new(DemoWidget(color))
//     }
// }

fn main() {
    // use demo_widgets::*;
    // use mtk::gui::style::Color;

    run_app(&Default::default(), None, |ctx| {
        // ctx.create_window(create_demo_container(vec![
        //     create_demo_widget(Color::RED),
        //     // create_demo_widget(Color::YELLOW),
        //     create_demo_container(vec![
        //         create_demo_widget(Color::GREEN),
        //         create_demo_widget(Color::BLUE),
        //     ]),
        // ]));
    });
}
