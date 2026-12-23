use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    accounts, categories, categorized_transactions, category_rules, completed_imports, dashboard, imports,
    raised_category_rules, sessions, transactions,
};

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
        resource!(transactions);
        route.post("/transactions/categorize", categorized_transactions::store);
        resource!(category_rules);
        route.post("/category-rules/{category_rule}/raise", raised_category_rules::store);
    });

    route.fallback(async || laravel::abort(404));
}
