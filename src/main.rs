use mtk::run_application;

fn main() {
    run_application(|app| {
        app.send_event();
    });
}
