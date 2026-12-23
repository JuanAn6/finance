use app::models::{Account, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_accounts(app: Application) {
    app.get("/accounts").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_only_see_their_own_accounts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Account::factory() { user: &user, name: "Nómina" }).await?;
    Account::factory().create().await?;

    app.get("/accounts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Accounts/Index")
        .has_count("accounts", 1)
        .equals("accounts.0.name", "Nómina");

    Ok(())
}

#[laravel::test]
async fn users_can_create_an_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/accounts")
        .acting_as(&user)
        .form([("name", "Nómina"), ("bank", "")])
        .await
        .assert_redirect_to("/accounts");

    app.assert_database_has(
        "accounts",
        json!({ "user_id": user.id, "name": "Nómina", "bank": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn account_names_are_unique_for_each_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user, name: "Nómina" }).await?;
    create!(Account::factory() { name: "Ahorro" }).await?;

    app.post("/accounts")
        .acting_as(&user)
        .form([("name", "Nómina")])
        .await
        .assert_invalid(&["name"]);

    app.post("/accounts")
        .acting_as(&user)
        .form([("name", "Ahorro")])
        .await
        .assert_redirect_to("/accounts");

    app.put(format!("/accounts/{}", account.id))
        .acting_as(&user)
        .form([("name", "Nómina"), ("bank", "Openbank")])
        .await
        .assert_redirect_to("/accounts");

    Ok(())
}

#[laravel::test]
async fn users_can_edit_and_delete_an_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let url = format!("/accounts/{}", account.id);

    app.put(&url)
        .acting_as(&user)
        .form([("name", "Ahorro")])
        .await
        .assert_redirect_to("/accounts");

    assert_eq!(Account::find_or_fail(account.id).await?.name, "Ahorro");

    app.delete(&url).acting_as(&user).await.assert_redirect_to("/accounts");

    assert_eq!(user.accounts().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn accounts_of_other_users_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { name: "Ajena" }).await?;
    let url = format!("/accounts/{}", account.id);

    app.put(&url)
        .acting_as(&user)
        .form([("name", "Mía")])
        .await
        .assert_not_found();
    app.put(&url)
        .acting_as(&user)
        .form([("name", "")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();

    assert_eq!(Account::find_or_fail(account.id).await?.name, "Ajena");

    Ok(())
}
