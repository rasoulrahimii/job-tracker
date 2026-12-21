use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::passkey_challenges::{REGISTRATION, failure, site};
use crate::models::{Passkey, PasskeyPolicy, User};
use crate::support::webauthn::{self, Registration};

#[laravel::input]
#[validate(authenticated)]
pub struct NewPasskey {
    #[validate(max_length(60))]
    pub name: Option<String>,
    #[validate(required, max_length(8192))]
    pub client_data: String,
    #[validate(required, max_length(8192))]
    pub authenticator_data: String,
    #[validate(required, max_length(8192))]
    pub public_key: String,
    pub algorithm: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewPasskey>,
) -> laravel::Result<Response> {
    let Some(challenge) = session.pull::<String>(REGISTRATION) else {
        return Ok(failure("That took too long. Try adding the passkey again."));
    };

    let registration = Registration {
        client_data: &input.client_data,
        authenticator_data: &input.authenticator_data,
        public_key: &input.public_key,
        algorithm: input.algorithm,
    };

    let registered = match webauthn::verify_registration(&site()?, &challenge, &registration) {
        Ok(registered) => registered,
        Err(error) => return Ok(failure(error.to_string())),
    };

    if Passkey::query()
        .filter(Passkey::credential_id.eq(&registered.credential_id))
        .exists()
        .await?
    {
        return Ok(failure("This passkey is already registered."));
    }

    let passkey = create!(Passkey {
        user_id: user.id,
        name: input.name.unwrap_or_else(|| "Passkey".to_owned()),
        credential_id: registered.credential_id,
        public_key: registered.public_key,
        algorithm: registered.algorithm,
        sign_count: i64::from(registered.sign_count),
    })
    .await?;

    inertia::flash("toast", format!("“{}” can now sign you in", passkey.name))?;

    Ok(Json(json!({ "id": passkey.id })).into_response())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, passkey: Passkey) -> laravel::Result<Redirect> {
    user.authorize(PasskeyPolicy::delete, &passkey).await?;

    let name = passkey.name.clone();

    passkey.delete().await?;

    inertia::flash("toast", format!("“{name}” removed"))?;

    Ok(Redirect::back())
}
