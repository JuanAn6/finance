use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");

    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Sessions/Create");
}

#[laravel::test]
async fn there_is_no_sign_up(app: Application) {
    app.get("/register").await.assert_not_found();
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ana@example.com", password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", "Ana@Example.com"), ("password", "password")])
        .await;

    response.assert_redirect_to("/").assert_authenticated_as(&user);

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("userName", user.name.as_str());

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid_messages(&[("email", "El correo o la contraseña no son correctos.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_limited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
