use freya::prelude::*;

#[derive(PartialEq)]
pub struct Employees;

impl Component for Employees {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child("LOL")
    }
}
