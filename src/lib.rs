use crate::{layout::app_layout::AppLayout, views::login::Login};
use freya::router::*;

pub mod layout {
    pub mod app_layout;
}

pub mod views {
    pub mod login;
}

pub mod api {
    pub mod errors;
}

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppLayout)]
        #[route("/login")]
        Login,
}
