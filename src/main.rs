use mtk::run_application;

fn main() {
    run_application(|app| {
        app.create_window(|window| {
            window.set_title("Hello, world!");
        });
    });
}
