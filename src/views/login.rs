use freya::prelude::*;

#[derive(PartialEq)]
pub struct Login;

impl Component for Login {
    fn render(&self) -> impl freya::prelude::IntoElement {
        rect()
            .center()
            .horizontal()
            .content(Content::Flex)
            .expanded()
            .child(
                rect()
                    .padding(15.)
                    .min_height(Size::px(200.))
                    .min_width(Size::px(200.))
                    .background((12, 100, 12))
                    .center()
                    .rounded()
                    .color(Color::WHITE)
                    .child("Iniciar sesión"),
            )
            .child(
                rect()
                    .padding(15.)
                    .min_height(Size::px(200.))
                    .min_width(Size::px(200.))
                    .background(Color::WHITE)
                    .center()
                    .rounded()
                    .child("Iniciar sesión"),
            )
    }
}
