use app::models::{Category, CategoryKind, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_only_see_their_own_categories(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Category::factory() { user: &user, name: "Mascotas" }).await?;
    Category::factory().create().await?;

    app.get("/categories")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Categories/Index")
        .has_count("categories", 1)
        .equals("categories.0.name", "Mascotas")
        .equals("categories.0.kind", "expense");

    Ok(())
}

#[laravel::test]
async fn users_can_create_edit_and_delete_a_category(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Mascotas"), ("kind", "expense"), ("color", "#2563eb")])
        .await
        .assert_redirect_to("/categories");

    let category = user.categories().first_or_fail().await?;
    let url = format!("/categories/{}", category.id);

    app.put(&url)
        .acting_as(&user)
        .form([("name", "Mascotas"), ("kind", "transfer"), ("color", "#dc2626")])
        .await
        .assert_redirect_to("/categories");

    let category = Category::find_or_fail(category.id).await?;

    assert_eq!(category.kind, CategoryKind::Transfer);
    assert_eq!(category.color, "#dc2626");

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/categories");

    assert_eq!(user.categories().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_monthly_limit_is_optional(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let fields = [("name", "Ocio"), ("kind", "expense"), ("color", "#2563eb")];

    for (limit, expected) in [("120.5", Some("120.50")), ("", None)] {
        app.put(format!("/categories/{}", category.id))
            .acting_as(&user)
            .form(fields.into_iter().chain([("monthly_limit", limit)]).collect::<Vec<_>>())
            .await
            .assert_redirect_to("/categories");

        let saved = Category::find_or_fail(category.id).await?.monthly_limit;
        assert_eq!(saved.map(|limit| limit.to_string()).as_deref(), expected);
    }

    for (limit, message) in [
        ("0", "El campo límite mensual debe ser como mínimo 1."),
        ("10.999", "El campo límite mensual debe tener 0-2 decimales."),
        (
            "9999999999",
            "El campo límite mensual no puede ser mayor que 999999999.",
        ),
        ("mucho", "El campo límite mensual no es válido."),
    ] {
        app.put(format!("/categories/{}", category.id))
            .acting_as(&user)
            .form(fields.into_iter().chain([("monthly_limit", limit)]).collect::<Vec<_>>())
            .await
            .assert_invalid_messages(&[("monthly_limit", message)]);
    }

    Ok(())
}

#[laravel::test]
async fn invalid_categories_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Category::factory() { user: &user, name: "Mascotas" }).await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Mascotas"), ("kind", "expense"), ("color", "rojo")])
        .await
        .assert_invalid(&["name", "color"]);

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Otra"), ("kind", "otro"), ("color", "#2563eb")])
        .await
        .assert_invalid(&["kind"]);

    assert_eq!(user.categories().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn categories_of_other_users_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { name: "Ajena" }).await?;
    let url = format!("/categories/{}", category.id);

    app.put(&url)
        .acting_as(&user)
        .form([("name", "Mía"), ("kind", "expense"), ("color", "#2563eb")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();

    assert_eq!(Category::find_or_fail(category.id).await?.name, "Ajena");

    Ok(())
}
