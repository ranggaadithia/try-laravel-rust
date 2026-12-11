use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::users;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/users", users::index);
}
