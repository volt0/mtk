use mtk::gui::run_app;

mod demo_widgets {
    use std::rc::Rc;
    use mtk::gui::geometry::{Size, SizeConstraint};
    use mtk::gui::Widget;

    pub struct DemoContainer {
        children: Vec<Rc<dyn Widget>>,
    }

    impl Widget for DemoContainer {
        fn measure(&self, constraint: &SizeConstraint) -> SizeConstraint {
            // let mut min_height = constraint.min.height;
            // let mut max_height = constraint.max.height;
            // for child in self.children.iter().map(Rc::as_ref) {
            //     let child_constraint = child.measure(constraint);
            //     min_height = min_height.min(child_constraint.min.height);
            //     max_height = max_height.max(child_constraint.max.height);
            // }
            todo!()
        }

        fn layout(&self, constraint: SizeConstraint) -> Size {
            todo!()
        }
    }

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

    pub struct DemoWidget;

    impl Widget for DemoWidget {
        fn measure(&self, constraint: &SizeConstraint) -> SizeConstraint {
            constraint.clone()
        }

        fn layout(&self, constraint: SizeConstraint) -> Size {
            constraint.max.clone()
        }
    }

    pub fn create_demo_container(children: Vec<Rc<dyn Widget>>) -> Rc<DemoContainer> {
        Rc::new(DemoContainer { children })
    }

    pub fn create_demo_widget() -> Rc<DemoWidget> {
        Rc::new(DemoWidget)
    }
}

fn main() {
    use demo_widgets::*;

    run_app(&Default::default(), |ctx| {
        ctx.create_window(create_demo_container(vec![
            create_demo_widget(),
            create_demo_container(vec![
                create_demo_widget(),
                create_demo_widget(),
            ])
        ]));
    });
}
