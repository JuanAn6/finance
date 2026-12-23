use app::models::{Category, User};
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_creates_a_user(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("Nombre", "Ana")
        .expects_question("Correo electrónico", "Ana@Example.com")
        .expects_password("Contraseña", "una-contraseña")
        .await
        .assert_successful();

    let user = User::query()
        .filter(User::email.eq("ana@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.name, "Ana");
    assert!(hash::check("una-contraseña", &user.password).await);
    assert_eq!(user.categories().count().await?, 15);

    Ok(())
}

#[laravel::test]
async fn it_changes_the_password_of_an_existing_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Category::factory() { user: &user }).await?;

    app.command("user:create")
        .expects_question("Nombre", "Ana")
        .expects_question("Correo electrónico", &user.email)
        .expects_password("Contraseña", "otra-contraseña")
        .await
        .assert_successful();

    let changed = User::find_or_fail(user.id).await?;

    assert_eq!(User::query().count().await?, 1);
    assert!(hash::check("otra-contraseña", &changed.password).await);
    assert_eq!(changed.categories().count().await?, 1);

    Ok(())
}
