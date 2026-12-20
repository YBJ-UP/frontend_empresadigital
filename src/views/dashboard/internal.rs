use freya::prelude::*;

#[derive(PartialEq)]
pub struct Internal;

impl Component for Internal {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child("LOL")
    }
}
