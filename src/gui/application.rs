use std::sync::mpsc::{channel, Receiver, Sender};

use crate::gui::window::{WindowBuilder, WindowRootMount};

#[derive(Default)]
pub struct ApplicationConfig;

pub fn run_app(config: &ApplicationConfig, ctor: impl FnOnce(&ApplicationContext)) {
    _ = config;

    let (tx, rx) = channel();
    let app = Application { rx };
    let mut context = ApplicationContext { tx };
    ctor(&mut context);
    app.run();
}

pub struct ApplicationContext {
    tx: Sender<ApplicationOp>,
}

impl ApplicationContext {
    pub fn add_window(&self, root_ctor: impl FnOnce(WindowRootMount)) {
        let root = WindowRootMount {};
        let builder = WindowBuilder {};
        root_ctor(root);
        self.tx.send(ApplicationOp::AddWindow(builder)).unwrap();
    }
}

enum ApplicationOp {
    AddWindow(WindowBuilder),
}

struct Application {
    rx: Receiver<ApplicationOp>,
}

impl Application {
    fn run(self) {
        for op in self.rx.try_iter() {
            _ = op;
            dbg!();
        }
    }
}
