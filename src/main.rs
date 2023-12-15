use mtk::gui::run_app;

mod demo_widgets {
    use std::cell::Cell;
    use std::rc::Rc;

    use num_traits::cast;

    use mtk::gui::geometry::{Size, SizeConstraint};
    use mtk::gui::Widget;

    pub struct DemoContainer {
        slots: Vec<DemoContainerSlot>,
    }

    struct DemoContainerSlot {
        widget: Rc<dyn Widget>,
        size: Cell<Size>,
    }

    impl Widget for DemoContainer {
        fn measure(&self, constraint: &SizeConstraint) -> SizeConstraint {
            constraint.clone()
        }

        fn layout(&self, constraint: &SizeConstraint) -> Size {
            let slot_width_frac: f32 = cast(self.slots.len()).unwrap();
            let min_slot_width = constraint.min.width / slot_width_frac;
            let max_slot_width = constraint.max.width / slot_width_frac;
            for slot in self.slots.iter() {
                let slot_constraint = SizeConstraint {
                    min: Size {
                        width: min_slot_width,
                        height: constraint.min.height,
                    },
                    max: Size {
                        width: max_slot_width,
                        height: constraint.max.height,
                    },
                };
                let slot_size = slot.widget.layout(&slot_constraint);
                slot.size.set(slot_size);
            }
            constraint.max.clone()
        }
    }

    pub struct DemoWidget;

    impl Widget for DemoWidget {
        fn measure(&self, constraint: &SizeConstraint) -> SizeConstraint {
            constraint.clone()
        }

        fn layout(&self, constraint: &SizeConstraint) -> Size {
            constraint.max.clone()
        }
    }

    pub fn create_demo_container(
        children: impl IntoIterator<Item = Rc<dyn Widget>>,
    ) -> Rc<dyn Widget> {
        let mut slots = vec![];
        for item in children {
            slots.push(DemoContainerSlot {
                widget: item,
                size: Cell::new(Size::zero()),
            })
        }
        Rc::new(DemoContainer { slots })
    }

    pub fn create_demo_widget() -> Rc<dyn Widget> {
        Rc::new(DemoWidget)
    }
}

fn main() {
    use demo_widgets::*;

    run_app(&Default::default(), |ctx| {
        ctx.create_window(create_demo_container(vec![
            create_demo_widget(),
            create_demo_container(vec![create_demo_widget(), create_demo_widget()]),
        ]));
    });
}
