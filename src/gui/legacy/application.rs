use std::future::Future;

use async_channel as chan;
use async_executor::LocalExecutor;
use async_oneshot as oneshot;
use futures_lite::future::block_on;
use slotmap::SlotMap;

use crate::gui::legacy::window::{RootMount, Window, WindowBuilder, WindowConfig, WindowId};

#[derive(Default)]
pub struct ApplicationConfig;

pub fn run_app<Fut>(config: &ApplicationConfig, ctor: impl FnOnce(ApplicationContext) -> Fut)
where
    Fut: Future<Output = ()>,
{
    let (tx, rx) = chan::unbounded();
    let app = Application::new(config, rx);
    let context = ApplicationContext::new(tx);

    let executor = LocalExecutor::new();
    let core_task = executor.spawn(app.run());
    block_on(executor.run(ctor(context)));
    block_on(core_task);
}

pub struct ApplicationContext {
    command_buffer: chan::Sender<ApplicationCmd>,
}

impl ApplicationContext {
    fn new(command_buffer: chan::Sender<ApplicationCmd>) -> Self {
        ApplicationContext { command_buffer }
    }
}

impl ApplicationContext {
    pub async fn add_window(
        &self,
        config: WindowConfig,
        ctor: impl FnOnce(&mut WindowBuilder),
        root_factory: impl FnOnce(RootMount),
    ) -> WindowId {
        _ = config;
        _ = ctor;

        let mut builder = WindowBuilder::default();
        ctor(&mut builder);
        {
            let root = RootMount {
                builder: &mut builder,
            };
            root_factory(root);
        }

        let (result_tx, result_rx) = oneshot::oneshot();
        self.command_buffer
            .try_send(ApplicationCmd::AddWindow(builder, result_tx))
            .unwrap();
        let res = result_rx.await.unwrap();
        return res;
    }
}

enum ApplicationCmd {
    AddWindow(WindowBuilder, oneshot::Sender<WindowId>),
}

struct Application {
    command_buffer: chan::Receiver<ApplicationCmd>,
    windows_pool: SlotMap<WindowId, Window>,
    // backend_chan_rx: chan::Receiver<ApplicationCmd>,
    // backend_chan_tx: chan::Receiver<ApplicationCmd>,
}

impl Application {
    fn new(config: &ApplicationConfig, command_buffer: chan::Receiver<ApplicationCmd>) -> Self {
        _ = config;
        Application {
            command_buffer,
            windows_pool: SlotMap::new(),
        }
    }

    async fn run(mut self) {
        while let Ok(cmd) = self.command_buffer.recv().await {
            match cmd {
                ApplicationCmd::AddWindow(builder, mut reply_chan) => {
                    reply_chan.send(self.add_window(builder)).unwrap();
                }
            }
        }
    }

    fn add_window(&mut self, builder: WindowBuilder) -> WindowId {
        let window = builder.build();
        let window_id = self.windows_pool.insert(window);
        window_id
    }
}
