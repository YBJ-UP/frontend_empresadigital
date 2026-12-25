use freya::{radio::*, torin::geometry::Size2D};

#[derive(Default, PartialEq, Eq, Clone)]
pub enum WindowSize {
    Small,
    Medium,
    #[default]
    Large,
}

impl WindowSize {
    pub fn calculate_size(size: Size2D) -> Self {
        if size.width >= 900. {
            Self::Large
        } else if size.width < 500. {
            Self::Small
        } else {
            Self::Medium
        }
    }
}

#[derive(Default, PartialEq, Eq)]
pub struct AppState {
    token: Option<String>,
    email: Option<String>,
    api_url: &'static str,
    window_size: WindowSize,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            token: None,
            email: None,
            api_url: option_env!("API_URL").unwrap_or({
                println!("No se especificó el URL de la API.\nUsando localhost.");
                "http://localhost:3000"
            }),
            window_size: WindowSize::default(),
        }
    }
    pub fn has_session(&self) -> bool {
        self.token.is_some() && self.email.is_some()
    }
    pub fn is_size(&self, size: WindowSize) -> bool {
        self.window_size == size
    }
    pub fn get_token(&self) -> Option<String> {
        self.token.clone()
    }
    pub fn get_url(&self) -> &'static str {
        self.api_url
    }
    pub fn get_email(&self) -> String {
        match &self.email {
            Some(email) => email.clone(),
            None => "N/A".to_string(),
        }
    }
}

pub enum AppActions {
    ClearAll,
    SetEmail(String),
    SetToken(String),
    CalculateSize(Size2D),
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
            AppActions::CalculateSize(s) => self.window_size = WindowSize::calculate_size(s),
        };
        ChannelSelection::Select(AppChannel::State)
    }
}
