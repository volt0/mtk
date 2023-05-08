use specs::{Component, Join, ReadStorage, System, VecStorage, WriteStorage};

#[derive(Debug)]
struct Control;

impl Component for Control {
    type Storage = VecStorage<Self>;
}

#[derive(Debug)]
struct Layout;

impl Component for Layout {
    type Storage = VecStorage<Self>;
}

impl Layout {
    fn measure(&self) {}
}

struct Size {
    pub width: f32,
    pub height: f32,
}

struct LayoutConstraint {
    pub min: Size,
    pub max: Size,
}

struct LayoutSystem;

impl<'a> System<'a> for LayoutSystem {
    type SystemData = (ReadStorage<'a, Control>, WriteStorage<'a, Layout>);

    fn run(&mut self, (ctrl, mut area): Self::SystemData) {
        for (ctrl, area) in (&ctrl, &mut area).join() {
            dbg!((ctrl, area));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_ecs() {}
}
