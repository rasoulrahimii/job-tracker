use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::settings;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct EnableSignIn {
    #[transform(lowercase)]
    #[validate(required, min_length(2), max_length(60), regex(r"\A[a-z0-9._@-]+\z").message("Use letters, numbers, dots, dashes or underscores."))]
    pub username: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditAccount {
    #[transform(lowercase)]
    #[validate(required, min_length(2), max_length(60), regex(r"\A[a-z0-9._@-]+\z").message("Use letters, numbers, dots, dashes or underscores."))]
    pub username: String,
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(password, confirmed)]
    pub password: Option<Password>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DisableSignIn {
    #[validate(required, current_password)]
    pub current_password: Password,
}

/// Turn sign-in on by creating the tracker's owner. Until this happens the tracker is open to anyone who can reach it.
pub async fn store(auth: Auth<User>, Valid(input): Valid<EnableSignIn>) -> laravel::Result<Redirect> {
    if User::is_registered().await? {
        laravel::abort!(409, "Sign-in is already turned on.");
    }

    let user = create!(User {
        username: &input.username,
        password: &input.password,
    })
    .await?;

    auth.login(&user).remember(true).await?;

    inertia::flash("toast", "Sign-in is on. You'll need your password from now on.")?;

    Ok(Redirect::back())
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<EditAccount>,
) -> laravel::Result<Redirect> {
    update!(user {
        username: &input.username
    })
    .await?;

    if let Some(password) = &input.password {
        auth.update_password(password).await?;
    }

    inertia::flash("toast", "Account updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(auth: Auth<User>, _input: Valid<DisableSignIn>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    User::query().delete().await?;

    inertia::flash("toast", "Sign-in is off. The tracker is open again.")?;

    Ok(redirect!(settings::show))
}
