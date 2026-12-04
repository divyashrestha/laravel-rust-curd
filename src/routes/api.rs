use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{admin, public};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // Admin routes (authenticated)
    route
        .prefix("/admin")
        .middleware(Authenticate)
        .group(|route| {
            route.get("/users", admin::index);
            route.get("/users/{id}", admin::show);
            route.put("/users/{id}/role", admin::update_role);
            route.delete("/users/{id}", admin::destroy);

            route.get("/posts", admin::posts::index);
            route.get("/posts/{id}", admin::posts::show);
            route.post("/posts", admin::posts::store);
            route.put("/posts/{id}", admin::posts::update_post);
            route.delete("/posts/{id}", admin::posts::destroy);
            route.post("/posts/{id}/publish", admin::posts::publish);
            route.post("/posts/{id}/archive", admin::posts::archive);

            route.get("/categories", admin::categories::index);
            route.get("/categories/{id}", admin::categories::show);
            route.post("/categories", admin::categories::store);
            route.put("/categories/{id}", admin::categories::update_category);
            route.delete("/categories/{id}", admin::categories::destroy);

            route.get("/tags", admin::tags::index);
            route.get("/tags/{id}", admin::tags::show);
            route.post("/tags", admin::tags::store);
            route.put("/tags/{id}", admin::tags::update_tag);
            route.delete("/tags/{id}", admin::tags::destroy);

            route.get("/media", admin::media::index);
            route.get("/media/{id}", admin::media::show);
            route.post("/media", admin::media::store);
            route.delete("/media/{id}", admin::media::destroy);

            route.get("/comments", admin::comments::index);
            route.get("/comments/{id}", admin::comments::show);
            route.put("/comments/{id}/approve", admin::comments::approve);
            route.put("/comments/{id}/reject", admin::comments::reject);
            route.put("/comments/{id}/spam", admin::comments::mark_spam);
            route.delete("/comments/{id}", admin::comments::destroy);
        });

    // Public API routes (no auth required)
    route
        .prefix("/api")
        .group(|route| {
            route.get("/posts", public::posts::list);
            route.get("/posts/{slug}", public::posts::show);
            route.get("/categories", public::categories::list);
            route.get("/categories/{slug}/posts", public::categories::posts);
            route.get("/tags/{slug}/posts", public::tags::posts);
            route.get("/authors/{slug}", public::authors::show);
            route.get("/search", public::search::search);
            route.get("/feed.xml", public::feed::rss);

            route.post("/posts/{slug}/comments", public::comments::store);
            route.get("/posts/{slug}/comments", public::comments::index);
            route.get("/posts/{slug}/comments/{id}", public::comments::show);
        });

    route.fallback(async || laravel::abort(404));
}