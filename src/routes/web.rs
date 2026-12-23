use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{accounts, categories, completed_imports, dashboard, imports, sessions};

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
        resource!(imports);
        route.post("/imports/{import}/complete", completed_imports::store);
    });

    route.fallback(async || laravel::abort(404));
}
