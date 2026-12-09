use laravel::auth::RedirectIfAuthenticated;
use crate::http::handlers::social;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::http::handlers::dev;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/dev/spotify-sync", dev::spotify_sync);
    route.get("/dev/slug", dev::slug_test);
    route.get("/dev/schema", dev::schema_check);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/auth/{provider}/redirect", social::redirect);
        route.get("/auth/{provider}/callback", social::callback);});
}
