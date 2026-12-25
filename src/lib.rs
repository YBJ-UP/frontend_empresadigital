use crate::{
    layout::{app_layout::AppLayout, dashboard_layout::DashboardLayout},
    views::{
        dashboard::{
            clients::Clients, dashboard_home::Home, departments::Departments, employees::Employees,
            internal::Internal, offices::Offices, packages::Packages, sales::Sales,
            services::Services,
        },
        login::Login,
    },
};
use freya::router::*;

pub mod channel;

pub mod layout {
    pub mod app_layout;
    pub mod dashboard_layout;
}

pub mod views {
    pub mod dashboard {
        pub mod clients;
        pub mod dashboard_home;
        pub mod departments;
        pub mod employees;
        pub mod internal;
        pub mod offices;
        pub mod packages;
        pub mod sales;
        pub mod services;
    }
    pub mod login;
}

pub mod model {
    pub mod login;
    pub mod sales;
}

pub mod api {
    pub mod errors;
    pub mod requests;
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
                Sales,
                #[route("/clients")]
                Clients,
                #[route("/services")]
                Services,
                #[route("/packages")]
                Packages,
                #[route("/offices")]
                Offices,
                #[route("/departments")]
                Departments,
                #[route("/employees")]
                Employees,
                #[route("/internal")]
                Internal
}
