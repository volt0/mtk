use std::future::Future;
use std::sync::mpsc::{channel, Receiver, Sender};

use async_executor::LocalExecutor;
use futures_lite::future::block_on;

use crate::gui::window::{WindowBuilder, WindowRootMount};

#[derive(Default)]
pub struct ApplicationConfig;

pub fn run_app<Fut>(config: &ApplicationConfig, ctor: impl FnOnce(ApplicationContext) -> Fut)
where
    Fut: Future<Output = ()>,
{
    _ = config;

    let (tx, rx) = channel();
    let app = Application { rx };
    let context = ApplicationContext { tx };

    let executor = LocalExecutor::new();
    block_on(executor.run(async move {
        ctor(context).await;
    }));
    app.run();
}

pub struct ApplicationContext {
    tx: Sender<ApplicationOp>,
}

impl ApplicationContext {
    pub async fn add_window(&self, root_ctor: impl FnOnce(WindowRootMount)) {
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
