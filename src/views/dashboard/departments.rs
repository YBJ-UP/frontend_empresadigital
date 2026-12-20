use freya::prelude::*;

#[derive(PartialEq)]
pub struct Departments;

impl Component for Departments {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child("LOL")
    }
}
