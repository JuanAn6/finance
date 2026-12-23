use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::imports;
use crate::models::{Import, ImportPolicy, User};

pub async fn store(user: Authenticated<User>, import: Import) -> laravel::Result<Redirect> {
    user.authorize(ImportPolicy::manage, &import).await?;

    let message = match actions::imports::complete(&import).await? {
        0 => "No había movimientos nuevos.".to_owned(),
        1 => "Se ha importado 1 movimiento.".to_owned(),
        count => format!("Se han importado {count} movimientos."),
    };

    inertia::flash("toast", message)?;

    Ok(redirect!(imports::index))
}
