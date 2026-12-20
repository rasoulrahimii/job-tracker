use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Category, JobApplication, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let sign_in_enabled = user.is_some() || User::is_registered().await?;

        // A guest looking at the sign-in page must not learn anything about the data behind it...
        let sidebar = if user.is_some() || !sign_in_enabled {
            Some(json!({
                "total": JobApplication::query().count().await?,
                "categories": Category::ordered().await?,
            }))
        } else {
            None
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            today => laravel::time::today(),
            auth => json!({ "enabled": sign_in_enabled, "username": user.map(|user| user.username) }),
            sidebar,
            storage => "server",
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
