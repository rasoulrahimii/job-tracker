use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{Category, Passkey, User};
use crate::support::webauthn::RelyingParty;

pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let categories = Category::ordered().await?;
    let user = auth.user().await?;

    let passkeys = match &user {
        Some(user) => {
            Passkey::query()
                .filter(Passkey::user_id.eq(user.id))
                .order_by(Passkey::id)
                .get()
                .await?
        }
        None => Vec::new(),
    };

    let site = RelyingParty::from_url(&laravel::config().app.url);
    let account = json!({
        "username": user.map(|user| user.username),
        "passkey_origin": site.map(|site| site.origin),
    });

    head::merge(Head::new().title("Settings"));

    Ok(inertia::render("Settings", props! { categories, account, passkeys }))
}
