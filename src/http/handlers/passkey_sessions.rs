use laravel::auth::Auth;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::passkey_challenges::{LOGIN, failure, site};
use crate::models::{Passkey, User};
use crate::support::webauthn::{self, Assertion, StoredKey};

#[laravel::input]
#[validate(anyone)]
pub struct PasskeyLogin {
    #[validate(required, max_length(2048))]
    pub credential_id: String,
    #[validate(required, max_length(8192))]
    pub client_data: String,
    #[validate(required, max_length(8192))]
    pub authenticator_data: String,
    #[validate(required, max_length(8192))]
    pub signature: String,
}

/// Sign in with a passkey: the browser proves it holds the private key by signing the challenge we issued.
pub async fn store(auth: Auth<User>, session: Session, Valid(input): Valid<PasskeyLogin>) -> laravel::Result<Response> {
    let Some(challenge) = session.pull::<String>(LOGIN) else {
        return Ok(failure("That took too long. Try signing in again."));
    };

    let Some(mut passkey) = Passkey::first_where(Passkey::credential_id.eq(&input.credential_id)).await? else {
        return Ok(failure("This passkey isn't registered with this tracker."));
    };

    let assertion = Assertion {
        client_data: &input.client_data,
        authenticator_data: &input.authenticator_data,
        signature: &input.signature,
    };
    let stored = StoredKey {
        public_key: &passkey.public_key,
        algorithm: passkey.algorithm,
        sign_count: u32::try_from(passkey.sign_count).unwrap_or(u32::MAX),
    };

    let sign_count = match webauthn::verify_assertion(&site()?, &challenge, &assertion, &stored) {
        Ok(sign_count) => sign_count,
        Err(error) => {
            tracing::warn!(passkey.id = passkey.id, %error, "passkey sign-in failed");

            return Ok(failure(error.to_string()));
        }
    };

    let user = User::find_or_fail(passkey.user_id).await?;

    update!(passkey {
        sign_count: i64::from(sign_count),
        last_used_at: laravel::now()
    })
    .await?;

    auth.login(&user).remember(true).await?;

    Ok(Json(json!({ "redirect": "/" })).into_response())
}
