use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::imports;
use crate::models::{Import, ImportPolicy};

#[laravel::input]
#[validate(authorize(ImportPolicy::manage, route))]
pub struct CompletionForm {
    /// The suspects to import anyway, by their position in the file.
    pub accepted: Option<Vec<usize>>,
}

pub async fn store(import: Import, Valid(form): Valid<CompletionForm>) -> laravel::Result<Redirect> {
    let message = match actions::imports::complete(&import, &form.accepted.unwrap_or_default()).await? {
        0 => "No había movimientos nuevos.".to_owned(),
        1 => "Se ha importado 1 movimiento.".to_owned(),
        count => format!("Se han importado {count} movimientos."),
    };

    inertia::flash("toast", message)?;

    Ok(redirect!(imports::index))
}
