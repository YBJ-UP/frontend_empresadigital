use freya::{prelude::*, router::RouterContext};

use crate::Route;

#[derive(PartialEq)]
pub struct Home;

impl Component for Home {
    fn render(&self) -> impl IntoElement {
        rect()
            .expanded()
            .spacing(16.)
            .horizontal()
            .content(Content::Wrap {
                wrap_spacing: Some(16.),
            })
            .background(Color::TRANSPARENT)
            .children(
                [
                    (
                        "Ventas",
                        "Ventas por sucursal y sus detalles.",
                        Route::Sales,
                    ),
                    (
                        "Clientes",
                        "Información de contacto de los clientes.",
                        Route::Clients,
                    ),
                    (
                        "Servicios",
                        "Catálogo de servicios con sus precios.",
                        Route::Services,
                    ),
                    (
                        "Paquetes",
                        "Conjuntos de servicios con sus precios",
                        Route::Packages,
                    ),
                    ("Sucursales", "Sucursales y áreas.", Route::Offices),
                    ("Áreas", "Áreas con su información.", Route::Departments),
                    ("Empleados", "Personal, puestos y estado.", Route::Employees),
                    (
                        "Movimientos",
                        "Gastos y adquisiciones internas de la empresa",
                        Route::Internal,
                    ),
                ]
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
