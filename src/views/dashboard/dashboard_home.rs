use freya::{prelude::*, router::RouterContext};

use crate::Route;

#[derive(PartialEq)]
pub struct Home;

impl Component for Home {
    fn render(&self) -> impl IntoElement {
        rect()
            .expanded()
            .padding(40.)
            .background(Color::TRANSPARENT)
            .children(
                [(
                    "Ventas",
                    "Ventas por sucursal y sus detalles.",
                    Route::Sales,
                )]
                .map(move |(title, desc, route)| {
                    Card::new()
                        .width(Size::px(300.))
                        .height(Size::px(125.))
                        .outline()
                        .hoverable(true)
                        .background(Color::WHITE)
                        .hover_background((222, 222, 222))
                        .child(label().text(title).font_size(24.).font_weight(600))
                        .child(paragraph().child(desc))
                        .on_press(move |_| {
                            let _ = RouterContext::get().push(route.clone());
                        })
                }),
            )
    }
}
