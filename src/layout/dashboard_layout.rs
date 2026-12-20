use freya::{
    prelude::*,
    router::{Outlet, RouterContext},
};

use crate::Route;

#[derive(PartialEq)]
pub struct DashboardLayout;

impl Component for DashboardLayout {
    fn render(&self) -> impl freya::prelude::IntoElement {
        rect()
            .expanded()
            .horizontal()
            .child(
                rect()
                    .height(Size::Fill)
                    .background((21, 38, 58))
                    .width(Size::px(230.))
                    .padding(16.)
                    .spacing(6.)
                    .child(
                        label()
                            .text("Panel de servicio")
                            .color(Color::WHITE)
                            .font_size(24.)
                            .font_weight(600)
                            .margin(Gaps::new_symmetric(24., 0.)),
                    )
                    .children(
                        [
                            ("Inicio", Route::Home),
                            ("Ventas", Route::Sales),
                            ("Clientes", Route::Clients),
                            ("Servicios", Route::Services),
                            ("Paquetes", Route::Packages),
                            ("Sucursales", Route::Offices),
                            ("Áreas", Route::Departments),
                            ("Empleados", Route::Employees),
                            ("Movimientos", Route::Internal),
                        ]
                        .map(move |(title, route)| {
                            SideBarItem::new()
                                .background(if RouterContext::get().current::<Route>() == route {
                                    Color::from_rgb(34, 53, 85)
                                } else {
                                    Color::TRANSPARENT
                                })
                                .hover_background((35, 48, 70))
                                .on_press(move |_| {
                                    let _ = RouterContext::get().push(route.clone());
                                })
                                .child(
                                    label()
                                        .text(title)
                                        .font_weight(600)
                                        .font_size(16.)
                                        .color(Color::WHITE),
                                )
                        }),
                    ),
            )
            .child(rect().padding(40.).child(Outlet::<Route>::new()))
    }
}
