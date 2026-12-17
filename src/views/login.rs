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
                    .padding(45.)
                    .height(Size::px(375.))
                    .width(Size::px(400.))
                    .background((21, 38, 58))
                    .rounded_xl()
                    .cross_align(Alignment::Center)
                    .color(Color::WHITE)
                    .font_size(36.)
                    .font_weight(600)
                    .child("Panel de servicio"),
            )
            .child(
                rect()
                    .padding(45.)
                    .height(Size::px(375.))
                    .width(Size::px(475.))
                    .background(Color::WHITE)
                    .rounded_xl()
                    .child(label().text("Iniciar sesión").font_weight(600))
                    .child(
                        label()
                            .text("Acceso solo para personal de la empresa")
                            .font_size(12.),
                    ),
            )
    }
}
