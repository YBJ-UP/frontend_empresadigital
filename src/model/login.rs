use serde::{Deserialize, Serialize};

#[derive(Default, Serialize)]
pub struct LoginBody {
    email: String,
    password: String,
}

impl LoginBody {
    pub fn email(mut self, email: String) -> Self {
        self.email = email;
        self
    }
    pub fn password(mut self, password: String) -> Self {
        self.password = password;
        self
    }
}

#[derive(Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: String,
}
