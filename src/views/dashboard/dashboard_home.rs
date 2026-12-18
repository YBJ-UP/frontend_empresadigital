use freya::prelude::*;

#[derive(PartialEq)]
pub struct Home;

impl Component for Home {
    fn render(&self) -> impl IntoElement {
        rect()
            .expanded()
            .background(Color::TRANSPARENT)
            .child("LOL")
    }
}
