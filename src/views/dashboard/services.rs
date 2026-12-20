use freya::prelude::*;

#[derive(PartialEq)]
pub struct Services;

impl Component for Services {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child("LOL")
    }
}
