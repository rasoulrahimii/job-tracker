use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Passkey, User};
use crate::support::webauthn::{self, ES256, RS256, RelyingParty};

pub const REGISTRATION: &str = "passkey.registration";
pub const LOGIN: &str = "passkey.login";

/// Start a passkey ceremony: registering a new passkey for the signed-in owner, or signing a guest in with one.
pub async fn store(auth: Auth<User>, session: Session) -> laravel::Result<Json<Value>> {
    let site = site()?;
    let challenge = webauthn::challenge();

    let Some(user) = auth.user().await? else {
        let credentials = Passkey::query().pluck(Passkey::credential_id).await?;

        laravel::abort_if(credentials.is_empty(), 404)?;
        session.put(LOGIN, &challenge);

        return Ok(Json(
            json!({ "purpose": "login", "challenge": challenge, "rp_id": site.id, "credentials": credentials }),
        ));
    };

    let credentials = Passkey::query()
        .filter(Passkey::user_id.eq(user.id))
        .pluck(Passkey::credential_id)
        .await?;

    session.put(REGISTRATION, &challenge);

    Ok(Json(json!({
        "purpose": "registration",
        "challenge": challenge,
        "rp": { "id": site.id, "name": laravel::config().app.name },
        "user": { "id": URL_SAFE_NO_PAD.encode(user.id.to_be_bytes()), "name": user.username },
        "algorithms": [ES256, RS256],
        "credentials": credentials,
    })))
}

pub fn site() -> laravel::Result<RelyingParty> {
    RelyingParty::from_url(&laravel::config().app.url).ok_or_else(|| {
        laravel::abort_with(
            500,
            "Set APP_URL to the address you open this tracker at to use passkeys.",
        )
    })
}

pub fn failure(message: impl Into<String>) -> Response {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(json!({ "message": message.into() })),
    )
        .into_response()
}
