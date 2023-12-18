use wgpu::Color;

use mtk::gui::run_app;

mod demo_widgets {
    use std::cell::RefCell;

    use num_traits::cast;
    use wgpu::Color;

    use mtk::graphics::Canvas;
    use mtk::gui::layout::{LayoutHint, Rect, Size, SizeConstraint};
    use mtk::gui::widget::WidgetRef;
    use mtk::gui::Widget;

    pub struct DemoContainer {
        slots: Vec<DemoContainerSlot>,
    }

    struct DemoContainerSlot {
        widget: WidgetRef,
        inner: RefCell<DemoContainerSlotInner>,
    }

    struct DemoContainerSlotInner {
        rect: Rect,
    }

    impl Widget for DemoContainer {
        fn measure(&self, constraint: &SizeConstraint, _: LayoutHint, _: LayoutHint) -> Size {
            constraint.max.clone()
        }

        fn layout(&self, rect: &Rect) -> Size {
            let slot_width = rect.width / cast::<usize, f32>(self.slots.len()).unwrap();
            for (i, slot) in self.slots.iter().enumerate() {
                let slot_rect = Rect {
                    x: rect.x + cast::<usize, f32>(i).unwrap() * slot_width,
                    y: rect.y,
                    width: slot_width,
                    height: rect.height,
                };

                let _ = slot.widget.layout(&slot_rect);
                let mut inner = slot.inner.borrow_mut();
                inner.rect = slot_rect;
            }
            rect.size()
        }

        fn paint(&self, canvas: &mut Canvas, _: &Rect) {
            for slot in self.slots.iter() {
                let inner = slot.inner.borrow();
                slot.widget.paint(canvas, &inner.rect);
            }
        }
    }

    pub struct DemoWidget(Color);

    impl Widget for DemoWidget {
        fn measure(&self, constraint: &SizeConstraint, _: LayoutHint, _: LayoutHint) -> Size {
            constraint.max.clone()
        }

        fn layout(&self, rect: &Rect) -> Size {
            rect.size()
        }

        fn paint(&self, canvas: &mut Canvas, rect: &Rect) {
            canvas.draw_rect(rect, &self.0)
        }
    }

    pub fn create_demo_container(children: impl IntoIterator<Item = WidgetRef>) -> WidgetRef {
        let mut slots = vec![];
        for item in children {
            slots.push(DemoContainerSlot {
                widget: item,
                inner: RefCell::new(DemoContainerSlotInner {
                    rect: Size::zero().to_rect(),
                }),
            })
        }
        Box::new(DemoContainer { slots })
    }

    pub fn create_demo_widget(color: Color) -> WidgetRef {
        Box::new(DemoWidget(color))
    }
}

fn main() {
    use demo_widgets::*;

    run_app(&Default::default(), |ctx| {
        ctx.create_window(create_demo_container(vec![
            create_demo_widget(Color::RED),
            create_demo_container(vec![
                create_demo_widget(Color::GREEN),
                create_demo_widget(Color::BLUE),
            ]),
        ]));
    });
}
