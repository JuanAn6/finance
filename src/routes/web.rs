use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{accounts, categories, dashboard, sessions};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", dashboard::show);
        route.post("/logout", sessions::destroy);

        resource!(accounts);
        resource!(categories);
    });

    route.fallback(async || laravel::abort(404));
}
