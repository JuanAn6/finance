use laravel::head::{self, Head};
use laravel::inertia::{self, Page};

#[laravel::auth::page(home)]
pub async fn show() -> Page {
    head::merge(Head::new().title("Resumen"));

    inertia::render("Dashboard", ())
}
