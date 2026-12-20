use freya::prelude::*;

#[derive(PartialEq)]
pub struct Offices;

impl Component for Offices {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child("LOL")
    }
}
