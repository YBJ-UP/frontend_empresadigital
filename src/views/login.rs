use freya::{icons, prelude::*, router::RouterContext};

use crate::Route;

#[derive(PartialEq)]
pub struct Login;

impl Component for Login {
    fn render(&self) -> impl freya::prelude::IntoElement {
        let mut pw_mode = use_state(InputMode::new_password);
        let mut correo = use_state(String::new);
        let mut contrasenna = use_state(String::new);
        rect().center().expanded().child(
            rect()
                .content(Content::Flex)
                .horizontal()
                .shadow(
                    Shadow::new()
                        // .spread(6.)
                        .blur(12.)
                        .y(6.)
                        .x(6.)
                        .color(Color::BLACK),
                )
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
                        .spacing(20.)
                        .rounded_xl()
                        .child(
                            label()
                                .text("Iniciar sesión")
                                .font_weight(600)
                                .font_size(24.),
                        )
                        // .child(
                        //     label()
                        //         .text("Acceso solo para personal de la empresa")
                        //         .font_size(12.),
                        // )
                        .child(
                            rect()
                                .spacing(6.)
                                .child(label().text("Correo").font_weight(600))
                                .child(
                                    Input::new(correo)
                                        .placeholder("Correo")
                                        .background(Color::TRANSPARENT)
                                        .expanded()
                                        .focus_border_fill((15, 118, 110))
                                        .leading(
                                            SvgViewer::new(icons::lucide::mail())
                                                .width(Size::px(16.))
                                                .height(Size::px(16.)),
                                        )
                                        .width(Size::Fill),
                                ),
                        )
                        .child(
                            rect()
                                .spacing(6.)
                                .child(label().text("Contraseña").font_weight(600))
                                .child(
                                    Input::new(contrasenna)
                                        .placeholder("Contraseña")
                                        .mode(*pw_mode.read())
                                        .background(Color::TRANSPARENT)
                                        .expanded()
                                        .focus_border_fill((15, 118, 110))
                                        .leading(
                                            SvgViewer::new(icons::lucide::lock())
                                                .width(Size::px(16.))
                                                .height(Size::px(16.)),
                                        )
                                        .trailing(
                                            rect()
                                                .cursor(CursorIcon::Pointer)
                                                .child(
                                                    SvgViewer::new(match *pw_mode.read() {
                                                        InputMode::Shown => icons::lucide::eye(),
                                                        InputMode::Hidden(_) => {
                                                            icons::lucide::eye_closed()
                                                        }
                                                    })
                                                    .width(Size::px(16.))
                                                    .height(Size::px(16.)),
                                                )
                                                .on_pointer_down(|e: Event<PointerEventData>| {
                                                    e.stop_propagation();
                                                })
                                                .on_press(move |e: Event<PressEventData>| {
                                                    e.stop_propagation();
                                                    e.prevent_default();
                                                    let mut mode = pw_mode.write();
                                                    match *mode {
                                                        InputMode::Shown => {
                                                            *mode = InputMode::Hidden('*')
                                                        }
                                                        InputMode::Hidden(_) => {
                                                            *mode = InputMode::Shown
                                                        }
                                                    }
                                                }),
                                        )
                                        .width(Size::Fill),
                                )
                                .child(
                                    Button::new()
                                        .filled()
                                        .expanded()
                                        .background((15, 118, 110))
                                        .hover_background((11, 92, 85))
                                        .width(Size::Fill)
                                        .child("Entrar")
                                        .on_press(|_| {
                                            let _ = RouterContext::get().replace(Route::Home);
                                        }),
                                ),
                        ),
                ),
        )
    }
}
