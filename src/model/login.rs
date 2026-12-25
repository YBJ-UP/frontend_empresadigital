use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginBody {
    email: String,
    password: String,
}

impl LoginBody {
    pub fn new() -> Self {
        Self {
            email: String::new(),
            password: String::new(),
        }
    }
    pub fn email(mut self, email: String) -> Self {
        self.email = email;
        self
    }
    pub fn password(mut self, password: String) -> Self {
        self.password = password;
        self
    }
}
