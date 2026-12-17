use freya::prelude::*;

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(App::new)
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
        rect().expanded().child("LOL")
    }
}
