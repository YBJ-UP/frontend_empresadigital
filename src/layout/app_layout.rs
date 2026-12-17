use freya::{
    components::{light_theme, use_init_theme},
    elements::{
        extensions::{BackgroundExt, ChildrenExt, ContainerSizeExt, TextStyleExt},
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
        rect()
            .expanded()
            .font_family("Times New Roman")
            .font_family("Tinos Nerd Font")
            .font_family("BigBlueTerm347 Nerd Font")
            .background((237, 240, 243))
            .child(Outlet::<Route>::new())
    }
}
