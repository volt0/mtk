pub mod gui;

pub use test_run_inner::test_run;

mod test_run_inner {
    use async_executor::LocalExecutor;
    use async_trait::async_trait;
    use futures_lite::future;
    use xtra::{Actor, Context, Handler, Message};
    use xtra::spawn::Smol;

    struct Printer {
        times: usize,
    }

    impl Actor for Printer {}

    impl Printer {
        fn new() -> Self {
            Printer { times: 0 }
        }
    }

    #[async_trait]
    impl Handler<Print> for Printer {
        async fn handle(&mut self, msg: Print, _: &mut Context<Self>) {
            self.times += 1;
            println!("Printing {}. Printed {} times so far.", msg.0, self.times);
        }
    }

    struct Print(String);

    impl Message for Print {
        type Result = ();
    }

    pub fn test_run() {
        let executor = LocalExecutor::new();
        future::block_on(executor.run(async move {
            let actor = Printer::new();
            let addr = actor.create(None).spawn(&mut Smol::Global);
            // addr.do_send()
            addr.send(Print("hello".to_string())).await.unwrap();
        }));
    }
}

