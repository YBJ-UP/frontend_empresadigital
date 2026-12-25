use freya::{
    icons,
    prelude::*,
    radio::{RadioReducer, use_radio},
    router::RouterContext,
};

use crate::{
    Route,
    api::requests::auth,
    channel::{AppActions, AppChannel, WindowSize},
    model::login::LoginBody,
};

#[derive(Default, PartialEq)]
pub enum Status {
    #[default]
    Ok,
    Loading,
    Error(String),
}

#[derive(PartialEq)]
pub struct Login;

impl Component for Login {
    fn render(&self) -> impl IntoElement {
        let mut radio = use_radio(AppChannel::State);
        let reader = radio.read();

        if reader.get_token().is_some() {
            let _ = RouterContext::get().replace(Route::Home);
        }

        let mut status = use_state(Status::default);

        let mut pw_mode = use_state(InputMode::new_password);

        let correo = use_state(String::new);
        let contrasenna = use_state(String::new);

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
                .maybe(reader.is_size(WindowSize::Large), |e| {
                    e.child(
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
                })
                .child(
                    rect()
                        .padding(45.)
                        .height(Size::px(375.))
                        .maybe(reader.is_size(WindowSize::Small), |e| {
                            e.width(Size::px(275.))
                        })
                        .maybe(!reader.is_size(WindowSize::Small), |e| {
                            e.width(Size::px(475.))
                        })
                        .background(Color::WHITE)
                        .spacing(20.)
                        .rounded_xl()
                        .child(
                            label()
                                .font_weight(600)
                                .font_size(24.)
                                .text("Iniciar sesión"),
                        )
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
                                ),
                        )
                        .child(
                            Button::new()
                                .enabled(
                                    !correo.read().trim().is_empty()
                                        && !contrasenna.read().trim().is_empty()
                                        && *status.read() != Status::Loading,
                                )
                                .filled()
                                .expanded()
                                .background((15, 118, 110))
                                .hover_background((11, 92, 85))
                                .width(Size::Fill)
                                .on_press(move |_| {
                                    *status.write() = Status::Loading;
                                    let body = LoginBody::default()
                                        .email(correo.read().clone())
                                        .password(contrasenna.read().clone());
                                    let url = radio.read().get_url();
                                    spawn(async move {
                                        let result = auth(url, &body).await;

                                        match result {
                                            Ok(token) => {
                                                radio.apply(AppActions::SetToken(token));
                                                radio.apply(AppActions::SetEmail(
                                                    correo.read().clone(),
                                                ));
                                            }
                                            Err(e) => *status.write() = Status::Error(e),
                                        }
                                    });
                                })
                                .child(match *status.read() {
                                    Status::Loading => {
                                        CircularLoader::new().size(16.).into_element()
                                    }
                                    _ => "Iniciar sesión".into_element(),
                                }),
                        )
                        .child(if let Status::Error(e) = &*status.read() {
                            label()
                                .text_align(TextAlign::Center)
                                .color(Color::RED)
                                .text(e.clone())
                                .into_element()
                        } else {
                            "".into_element()
                        }),
                ),
        )
    }
}
