use freya::{
    elements::{
        extensions::{BackgroundExt, ChildrenExt, ContainerSizeExt},
        rect::rect,
    },
    prelude::Component,
    router::Outlet,
    torin::size::Size,
};

use crate::Route;

#[derive(PartialEq)]
pub struct DashboardLayout;

impl Component for DashboardLayout {
    fn render(&self) -> impl freya::prelude::IntoElement {
        rect()
            .expanded()
            .child(
                rect()
                    .height(Size::Fill)
                    .background((21, 38, 58))
                    .width(Size::px(120.)),
            )
            .child(Outlet::<Route>::new())
    }
}
