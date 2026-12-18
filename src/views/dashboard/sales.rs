use freya::prelude::*;

#[derive(PartialEq)]
pub struct Sales;

impl Component for Sales {
    fn render(&self) -> impl IntoElement {
        rect()
            .expanded()
            .background(Color::TRANSPARENT)
            .child("LOL")
    }
}
