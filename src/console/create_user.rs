use laravel::console::{Console, command};
use laravel::db;
use laravel::hash::MAX_PASSWORD_BYTES;
use laravel::model::{FoundOrCreated, create};

use crate::models::{Category, User};

/// Create a user, or change their name and password.
#[command("user:create")]
async fn create_user(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("Nombre").required(true).await?;

    let email = console
        .ask("Correo electrónico")
        .required(true)
        .validate(|email: &String| {
            if email.contains('@') {
                Ok(())
            } else {
                Err("Escribe un correo electrónico válido.")
            }
        })
        .await?;

    let password = console
        .password("Contraseña")
        .required(true)
        .validate(|password: &String| {
            if password.chars().count() >= 8 && password.len() <= MAX_PASSWORD_BYTES {
                Ok(())
            } else {
                Err("Usa entre 8 y 72 caracteres.")
            }
        })
        .await?;

    let email = email.trim().to_lowercase();

    let user = db::transaction(async |_| {
        let user = User::update_or_create(
            User::email.eq(&email),
            create!(User {
                name: name.trim(),
                password: &password,
                remember_token: None,
                ..
            }),
        )
        .found_or_created()
        .await?;

        let (FoundOrCreated::Created(saved) | FoundOrCreated::Found(saved)) = &user;

        if saved.categories().count().await? == 0 {
            Category::create_initial(saved).await?;
        }

        Ok(user)
    })
    .await?;

    console.success(match user {
        FoundOrCreated::Created(_) => format!("Usuario {email} creado. Ya puede entrar."),
        FoundOrCreated::Found(_) => format!("Contraseña de {email} cambiada."),
    });

    Ok(())
}
