use freya::radio::*;

#[derive(Default, PartialEq, Eq)]
pub enum WindowSize {
    Small,
    Medium,
    #[default]
    Large,
}

#[derive(Default, PartialEq, Eq)]
pub struct AppState {
    token: Option<String>,
    email: Option<String>,
    window_size: WindowSize,
}

pub enum AppActions {
    ClearAll,
    SetEmail(String),
    SetToken(String),
}

#[derive(PartialEq, Eq, Clone, Hash)]
pub enum AppChannel {
    State,
}

impl RadioChannel<AppState> for AppChannel {}

impl DataReducer for AppState {
    type Action = AppActions;
    type Channel = AppChannel;

    fn reduce(&mut self, action: Self::Action) -> ChannelSelection<Self::Channel> {
        match action {
            AppActions::ClearAll => {
                self.email = None;
                self.token = None
            }
            AppActions::SetToken(token) => self.token = Some(token),
            AppActions::SetEmail(email) => self.email = Some(email),
        };
        ChannelSelection::Select(AppChannel::State)
    }
}
