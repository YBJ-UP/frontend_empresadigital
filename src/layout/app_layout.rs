use freya::{
    components::{light_theme, use_init_theme},
    elements::{
        extensions::{ChildrenExt, ContainerSizeExt},
        rect::rect,
    },
    prelude::Component,
    router::Outlet,
};

use crate::Route;

#[derive(PartialEq)]
pub struct AppLayout;

impl Component for AppLayout {
    fn render(&self) -> impl freya::prelude::IntoElement {
        use_init_theme(light_theme);
        rect().expanded().child(Outlet::<Route>::new())
    }
}
