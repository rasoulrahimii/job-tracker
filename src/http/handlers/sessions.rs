use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::http::handlers::applications;
use crate::models::{Passkey, User};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required)]
    pub username: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create(auth: Auth<User>) -> laravel::Result<Response> {
    if auth.check().await? || !User::is_registered().await? {
        return Ok(redirect!(applications::index).into_response());
    }

    let has_passkeys = Passkey::query().exists().await?;

    head::merge(Head::new().title("Sign in"));

    Ok(inertia::render("Login", props! { has_passkeys }).into_response())
}

pub async fn store(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.username, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    Ok(Redirect::intended(applications::index, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(redirect!(create))
}
