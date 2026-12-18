use crate::{
    layout::{app_layout::AppLayout, dashboard_layout::DashboardLayout},
    views::{
        dashboard::{dashboard_home::Home, sales::Sales},
        login::Login,
    },
};
use freya::router::*;

pub mod layout {
    pub mod app_layout;
    pub mod dashboard_layout;
}

pub mod views {
    pub mod dashboard {
        pub mod dashboard_home;
        pub mod sales;
    }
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
        #[nest("/dashboard")]
            #[layout(DashboardLayout)]
                #[route("/")]
                Home,
                #[route("/sales")]
                Sales
}
