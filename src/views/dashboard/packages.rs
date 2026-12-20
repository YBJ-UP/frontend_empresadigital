use freya::prelude::*;

#[derive(PartialEq)]
pub struct Packages;

impl Component for Packages {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child("LOL")
    }
}
