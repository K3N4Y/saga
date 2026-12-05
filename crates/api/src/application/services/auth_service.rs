use argon2::{
    Argon2,
    password_hash::{PasswordVerifier, phc::PasswordHash},
};

use crate::{
    domain::dto::auth::{LoginInfo, LoginRequest},
    error::AppError,
    infrastructure::repositories::user_repo::UserRepository,
};

const DUMMY_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$uqarp6mxNZGVD797SCRK7A$3gIqyvwiVNNcKsow5LC6fKsYqX7JAgI0hlvZrpW4UYo";

#[derive(Clone)]
pub struct AuthService {
    repo: UserRepository,
}

impl AuthService {
    pub fn new(repo: UserRepository) -> Self {
        Self { repo }
    }

    pub async fn login(&self, req: LoginRequest) -> Result<LoginInfo, AppError> {
        let user = self.repo.find_by_email(&req.email).await?;
        let hash = user.as_ref().map(|u| u.password.clone());

        let ok =
            tokio::task::spawn_blocking(move || password_matches(&req.password, hash.as_deref()))
                .await
                .unwrap_or(false);

        match user {
            Some(user) if ok => Ok(LoginInfo {
                id: user.id,
                email: user.email,
                username: user.username,
            }),
            _ => Err(AppError::Authentication("invalid credentials".into())),
        }
    }
}

fn password_matches(password: &str, hash: Option<&str>) -> bool {
    let ok = PasswordHash::new(hash.unwrap_or(DUMMY_HASH)).is_ok_and(|h| {
        Argon2::default()
            .verify_password(password.as_bytes(), &h)
            .is_ok()
    });
    ok && hash.is_some()
}
