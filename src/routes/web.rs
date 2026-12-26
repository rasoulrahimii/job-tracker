use laravel::http::middleware::{LimitUploads, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    account, application_details, application_status, applications, attachments, board, bulk_applications, categories,
    exports, import_files, imports, insights, passkey_challenges, passkey_sessions, passkeys, sessions, settings,
    timeline_events,
};
use crate::http::middleware::require_owner;

pub fn routes(route: &mut Router) {
    route.get("/login", sessions::create);
    route.post("/login", sessions::store);
    route
        .post("/login/passkey", passkey_sessions::store)
        .middleware(Throttle::per_minute(10));
    route
        .post("/passkeys/challenge", passkey_challenges::store)
        .middleware(Throttle::per_minute(30));

    route.middleware(require_owner).group(|route| {
        route.get("/", applications::index);
        route.get("/applications/create", applications::create);
        route.post("/applications", applications::store);
        route.post("/applications/bulk", bulk_applications::update);
        route.get("/applications/{job_application}", applications::show);
        route.get("/applications/{job_application}/edit", applications::edit);
        route.put("/applications/{job_application}", applications::update);
        route.delete("/applications/{job_application}", applications::destroy);
        route.put("/applications/{job_application}/status", application_status::update);
        route.patch("/applications/{job_application}/details", application_details::update);
        route.post("/applications/{job_application}/events", timeline_events::store);
        route.put("/events/{timeline_event}", timeline_events::update);
        route.delete("/events/{timeline_event}", timeline_events::destroy);

        route
            .post("/applications/{job_application}/attachments", attachments::store)
            .middleware(LimitUploads::megabytes(24));
        route.get("/attachments/{attachment}", attachments::show);
        route.put("/attachments/{attachment}", attachments::update);
        route.delete("/attachments/{attachment}", attachments::destroy);

        route.get("/board", board::show);
        route.get("/insights", insights::show);

        route.get("/import", imports::create);
        route.post("/import", imports::store);
        route.post("/import/file", import_files::store);
        route.delete("/import/file", import_files::destroy);
        route.get("/export", exports::show);

        route.get("/settings", settings::show);
        route.post("/categories", categories::store);
        route.put("/categories/{category}", categories::update);
        route.delete("/categories/{category}", categories::destroy);
        route.post("/account", account::store);
        route.put("/account", account::update);
        route.delete("/account", account::destroy);
        route.post("/passkeys", passkeys::store);
        route.delete("/passkeys/{passkey}", passkeys::destroy);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
