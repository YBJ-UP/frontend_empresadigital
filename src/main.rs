use freya::{prelude::*, router::*};
use front_bdn::Route;
use tokio::runtime::Builder;

fn main() {
    let rt = Builder::new_multi_thread().enable_all().build().unwrap();
    let _rt = rt.enter();
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(App::new)
                .with_min_size(360., 700.)
                .with_size(600., 900.)
                .with_app_id("empresadigital")
                .with_title("Empresa"),
        ),
    );
}

#[derive(PartialEq)]
struct App {
    token: Option<String>,
}

impl App {
    fn new() -> Self {
        Self { token: None }
    }
}

impl Component for App {
    fn render(&self) -> impl IntoElement {
        Router::<Route>::new(|| RouterConfig::default().with_initial_path(Route::Login))
    }
}
