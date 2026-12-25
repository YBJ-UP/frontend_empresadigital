use freya::{
    prelude::*,
    radio::{RadioReducer, use_init_radio_station, use_radio},
    router::Outlet,
};

use crate::{
    Route,
    channel::{AppActions, AppChannel, AppState},
};

#[derive(PartialEq)]
pub struct AppLayout;

impl Component for AppLayout {
    fn render(&self) -> impl freya::prelude::IntoElement {
        use_init_theme(light_theme);
        use_init_radio_station::<AppState, AppChannel>(AppState::default);
        let window = Platform::get().current_window();
        let size = *window.root_size.read();
        let mut radio = use_radio(AppChannel::State);
        radio.apply(AppActions::CalculateSize(size));
        rect()
            .expanded()
            .font_family("Times New Roman")
            .font_family("Tinos Nerd Font")
            .font_family("BigBlueTerm347 Nerd Font")
            .background((237, 240, 243))
            .child(Outlet::<Route>::new())
    }
}
