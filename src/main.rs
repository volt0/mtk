use mtk::gui::{Application, WindowOptions};

#[tokio::main]
async fn main() -> Result<(), ()> {
    let app = Application::new();
    let window = app
        .add_window("[1] !!force_floating;", WindowOptions::default())
        .await;
    app.run().await;

    Ok(())
}
