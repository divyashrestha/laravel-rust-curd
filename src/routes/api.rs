use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::admin;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .prefix("/admin")
        .middleware(Authenticate)
        .group(|route| {
            route.get("/users", admin::index);
            route.get("/users/{id}", admin::show);
            route.put("/users/{id}/role", admin::update_role);
            route.delete("/users/{id}", admin::destroy);
        });

    route.fallback(async || laravel::abort(404));
}