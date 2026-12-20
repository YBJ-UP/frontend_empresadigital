use freya::prelude::*;

#[derive(PartialEq)]
pub struct Clients;

impl Component for Clients {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child("LOL")
    }
}
