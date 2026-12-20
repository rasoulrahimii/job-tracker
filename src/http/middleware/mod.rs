mod handle_inertia_requests;

use laravel::auth::{Auth, Authenticate};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

/// Signing in is optional. Until the owner sets a password in Settings there is no user, and the tracker is
/// open to anyone who can reach it. Once a user exists, every page requires that user to be signed in.
#[middleware]
pub async fn require_owner(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if auth.check().await? || !User::is_registered().await? {
        return Ok(next.run(request).await);
    }

    Authenticate.handle(request, next).await
}
