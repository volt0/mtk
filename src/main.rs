use specs::{Builder, Entity, RunNow, World, WorldExt};

use gui::geometry::{Size, SizeConstraint};
use gui::layout::{Area, LayoutContext, LayoutSystem};
use gui::widget::{RootWidget, Widget, WidgetComponent};

mod gui;

struct DemoContainer {
    children: Vec<Entity>,
}

impl Widget for DemoContainer {
    fn iter_children<'a>(&'a self) -> Box<dyn Iterator<Item = Entity> + 'a> {
        Box::new(self.children.iter().cloned())
    }

    fn layout(&self, context: &mut LayoutContext, constraint: SizeConstraint) -> Size {
        let item_constraint = SizeConstraint {
            min: Size {
                width: constraint.min.width / (self.children.len() as f32),
                height: constraint.min.height,
            },
            max: Size {
                width: constraint.max.width / (self.children.len() as f32),
                height: constraint.max.height,
            },
        };

        let mut size = Size {
            width: 0.0,
            height: constraint.max.height,
        };
        for child_widget_id in self.children.iter() {
            let item_size = context.layout_widget(child_widget_id.clone(), item_constraint.clone());
            size.width += item_size.width;
        }

        Size {
            width: size.width,
            height: size.height,
        }
    }
}

struct DemoWidget;

impl Widget for DemoWidget {
    fn layout(&self, _: &mut LayoutContext, constraint: SizeConstraint) -> Size {
        Size {
            width: constraint.max.width,
            height: constraint.max.height,
        }
    }
}

fn main() {
    let mut world = World::new();
    world.register::<WidgetComponent>();
    world.register::<Area>();

    let w_1 = world
        .create_entity()
        .with(WidgetComponent(Box::new(DemoWidget)))
        .with(Area::default())
        .build();

    let w_2_1 = world
        .create_entity()
        .with(WidgetComponent(Box::new(DemoWidget)))
        .with(Area::default())
        .build();

    let w_2_2 = world
        .create_entity()
        .with(WidgetComponent(Box::new(DemoWidget)))
        .with(Area::default())
        .build();

    let w_2 = world
        .create_entity()
        .with(WidgetComponent(Box::new(DemoContainer {
            children: vec![w_2_1, w_2_2],
        })))
        .with(Area::default())
        .build();

    let root = world
        .create_entity()
        .with(WidgetComponent(Box::new(DemoContainer {
            children: vec![w_1, w_2],
        })))
        .with(Area::default())
        .build();

    world.insert(RootWidget(Some(root)));

    {
        let mut layout_system = LayoutSystem;
        dbg!();
        layout_system.run_now(&world);
        dbg!();
    }
    world.maintain();
    dbg!();
}
