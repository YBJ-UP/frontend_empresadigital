use freya::{
    prelude::*,
    radio::{RadioReducer, use_radio},
    router::{Outlet, RouterContext},
};

use crate::{
    Route,
    channel::{AppActions, AppChannel, WindowSize},
};

#[derive(PartialEq)]
pub struct DashboardLayout;

impl Component for DashboardLayout {
    fn render(&self) -> impl freya::prelude::IntoElement {
        let mut radio = use_radio(AppChannel::State);

        if !radio.read().has_session() {
            let _ = RouterContext::get().replace(Route::Login);
        }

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
                    .color(Color::WHITE)
                    .child(
                        label()
                            .font_size(24.)
                            .font_weight(600)
                            .margin(Gaps::new_symmetric(24., 0.))
                            .text("Panel de servicio"),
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
                                        .color(Color::WHITE)
                                        .font_weight(600)
                                        .font_size(16.)
                                        .text(title),
                                )
                        }),
                    )
                    .maybe(!radio.read().is_size(WindowSize::Small), |e| {
                        e.child(
                            rect()
                                .expanded()
                                .vertical()
                                .content(Content::Flex)
                                .child(rect().height(Size::flex(1.)))
                                .child(label().font_weight(600).text(format!(
                                    "Sesión iniciada como: {}",
                                    radio.read().get_email()
                                )))
                                .child(
                                    Button::new()
                                        .width(Size::Fill)
                                        .padding(Gaps::new_all(0.))
                                        .background(Color::TRANSPARENT)
                                        .hover_background((35, 48, 70))
                                        .border_fill(Color::TRANSPARENT)
                                        .cursor(CursorIcon::Pointer)
                                        .on_press(move |_| {
                                            radio.apply(AppActions::ClearAll);
                                            let _ = RouterContext::get().replace(Route::Login);
                                        })
                                        .child(
                                            label()
                                                .color(Color::WHITE)
                                                .width(Size::Fill)
                                                .font_weight(600)
                                                .text_align(TextAlign::Left)
                                                .text("Cerrar sesión"),
                                        ),
                                ),
                        )
                    }),
            )
            .child(rect().padding(40.).child(Outlet::<Route>::new()))
    }
}
