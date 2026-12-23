use app::actions;
use app::models::{Account, Import, Transaction, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

const DECEMBER: &str = "Fecha;Concepto;Importe;Saldo\n\
    01/12/2026;Café;-1,50;98,50\n\
    01/12/2026;Café;-1,50;97,00\n\
    02/12/2026;Nómina;1.900,00;1.997,00\n";

async fn upload(app: &Application, user: &User, account: &Account, contents: &str) -> laravel::Result<Import> {
    app.post("/imports")
        .acting_as(user)
        .attach("file", Attachment::from_data(contents.to_owned(), "movimientos.csv"))
        .form([("account_id", account.id.to_string())])
        .await
        .assert_redirect();

    Import::query().order_by(Import::id.desc()).first_or_fail().await
}

async fn complete(app: &Application, user: &User, import: &Import) {
    app.post(format!("/imports/{}/complete", import.id))
        .acting_as(user)
        .await
        .assert_redirect_to("/imports");
}

#[laravel::test]
async fn guests_cannot_import(app: Application) {
    app.get("/imports").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_review_a_file_before_importing_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let import = upload(&app, &user, &account, DECEMBER).await?;

    app.get(format!("/imports/{}", import.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Imports/Show")
        .equals("newCount", 3)
        .equals("duplicateCount", 0)
        .equals("errorCount", 0)
        .equals("movements.0.amount", "-1.50")
        .equals("from", "2026-12-01")
        .equals("to", "2026-12-02");

    assert_eq!(Transaction::query().count().await?, 0);

    complete(&app, &user, &import).await;

    let import = Import::find_or_fail(import.id).await?;
    assert_eq!(import.transactions_count, 3);
    assert_eq!(import.contents.as_deref(), Some(DECEMBER));
    assert!(import.completed_at.is_some());
    app.assert_database_has(
        "transactions",
        json!({ "account_id": account.id, "booked_on": "2026-12-02", "description": "Nómina" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn importing_again_only_adds_new_movements(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let first = upload(&app, &user, &account, DECEMBER).await?;
    complete(&app, &user, &first).await;
    complete(&app, &user, &first).await;
    assert_eq!(Transaction::query().count().await?, 3);

    let repeated = upload(&app, &user, &account, DECEMBER).await?;
    assert_eq!(actions::imports::complete(&repeated, &[]).await?, 0);

    let longer = format!("{DECEMBER}01/12/2026;Café;-1,50;1.995,50\n");
    let second = upload(&app, &user, &account, &longer).await?;
    assert_eq!(actions::imports::complete(&second, &[]).await?, 1);
    assert_eq!(Transaction::query().count().await?, 4);

    let other = create!(Account::factory() { user: &user }).await?;
    let elsewhere = upload(&app, &user, &other, DECEMBER).await?;
    assert_eq!(actions::imports::complete(&elsewhere, &[]).await?, 3);

    Ok(())
}

#[laravel::test]
async fn undoing_an_import_only_deletes_its_movements(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let first = upload(&app, &user, &account, DECEMBER).await?;
    complete(&app, &user, &first).await;
    let second = upload(&app, &user, &account, "Fecha;Concepto;Importe\n03/12/2026;Luz;-40,00\n").await?;
    complete(&app, &user, &second).await;

    app.delete(format!("/imports/{}", first.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/imports");

    let left = Transaction::query().get().await?;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].description, "Luz");

    Ok(())
}

#[laravel::test]
async fn the_chosen_columns_are_remembered_for_the_next_file(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let unknown = "Cuándo;Qué;Cuánto\n01/12/2026;Café;-1,50\n";
    let import = upload(&app, &user, &account, unknown).await?;
    let url = format!("/imports/{}", import.id);

    app.get(&url)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("missing", "Elige la columna de la fecha.")
        .equals("newCount", 0);

    let format = json!({
        "delimiter": "semicolon", "header_row": 0, "date": 0, "description": 1, "amount": 2,
        "debit": null, "credit": null, "balance": null,
        "date_order": "day_month_year", "decimal_separator": "comma",
    });
    app.put(&url)
        .acting_as(&user)
        .json(format)
        .await
        .assert_redirect_to(&url);
    complete(&app, &user, &import).await;

    let next = upload(&app, &user, &account, "Cuándo;Qué;Cuánto\n05/12/2026;Pan;-2,00\n").await?;
    assert_eq!(next.format.amount, Some(2));
    assert_eq!(actions::imports::complete(&next, &[]).await?, 1);

    Ok(())
}

#[laravel::test]
async fn files_that_cannot_be_imported_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let foreign = Account::factory().create().await?;

    for (file, account_id, error) in [
        (
            Attachment::from_data("PK\u{3}\u{4}...", "movimientos.xlsx"),
            account.id,
            "file",
        ),
        (Attachment::fake("movimientos.csv", 5121), account.id, "file"),
        (
            Attachment::from_data(DECEMBER, "movimientos.csv"),
            foreign.id,
            "account_id",
        ),
    ] {
        app.post("/imports")
            .acting_as(&user)
            .attach("file", file)
            .form([("account_id", account_id.to_string())])
            .await
            .assert_invalid(&[error]);
    }

    assert_eq!(Import::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn imports_of_other_users_are_not_found(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &owner }).await?;
    let import = upload(&app, &owner, &account, DECEMBER).await?;
    let url = format!("/imports/{}", import.id);

    app.get(&url).acting_as(&user).await.assert_not_found();
    app.put(&url).acting_as(&user).json(json!({})).await.assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();
    app.post(format!("{url}/complete"))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get("/imports")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("imports", 0);

    assert_eq!(Transaction::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_document_that_was_already_imported_is_recognized(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user, name: "Nómina" }).await?;
    let other = create!(Account::factory() { user: &user }).await?;
    let stranger = User::factory().create().await?;
    let foreign = create!(Account::factory() { user: &stranger }).await?;
    let first = upload(&app, &user, &account, DECEMBER).await?;
    let review = async |user: &User, import: &Import| {
        app.get(format!("/imports/{}", import.id))
            .acting_as(user)
            .await
            .assert_ok()
            .assert_inertia()
    };

    review(&user, &first).await.equals("repeated", json!(null));
    complete(&app, &user, &first).await;

    let again = upload(&app, &user, &other, DECEMBER).await?;
    review(&user, &again).await.equals("repeated.account.name", "Nómina");

    let theirs = upload(&app, &stranger, &foreign, DECEMBER).await?;
    review(&stranger, &theirs).await.equals("repeated", json!(null));

    app.get(format!("/imports/{}", first.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/imports");

    Ok(())
}

#[laravel::test]
async fn movements_like_a_saved_one_are_only_imported_if_accepted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let first = upload(&app, &user, &account, DECEMBER).await?;
    complete(&app, &user, &first).await;

    // The shown description changes, but the bank's one is still what counts...
    let salary = user
        .transactions()
        .filter(Transaction::description.eq("Nómina"))
        .first_or_fail()
        .await?;
    app.put(format!("/transactions/{}", salary.id))
        .acting_as(&user)
        .form([
            ("account_id", account.id.to_string()),
            ("booked_on", "2026-12-02".to_owned()),
            ("description", "Sueldo".to_owned()),
            ("direction", "in".to_owned()),
            ("amount", "1900.00".to_owned()),
        ])
        .await
        .assert_redirect();

    let moved = "Fecha;Concepto;Importe\n\
        01/12/2026;Café;-1,50\n\
        01/12/2026;Café;-1,50\n\
        02/12/2026;Café;-1,50\n\
        05/12/2026;NOMINA;1.900,00\n\
        05/12/2026;Nómina;1.900,01\n\
        06/12/2026;Nómina;1.900,00\n";
    let second = upload(&app, &user, &account, moved).await?;

    app.get(format!("/imports/{}", second.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("duplicateCount", 2)
        .equals("newCount", 3)
        .has_count("suspects", 1)
        .equals("suspects.0.position", 3)
        .equals("suspects.0.description", "NOMINA")
        .equals("suspects.0.saved_on", "2026-12-02")
        .equals("suspects.0.saved_description", "Sueldo");

    app.post(format!("/imports/{}/complete", second.id))
        .acting_as(&user)
        .json(json!({ "accepted": [] }))
        .await
        .assert_redirect_to("/imports");
    assert_eq!(user.transactions().count().await?, 6);

    let third = upload(
        &app,
        &user,
        &account,
        "Fecha;Concepto;Importe\n03/12/2026;Nómina;1.900,00\n",
    )
    .await?;
    for _ in 0..2 {
        app.post(format!("/imports/{}/complete", third.id))
            .acting_as(&user)
            .json(json!({ "accepted": [0] }))
            .await
            .assert_redirect_to("/imports");
        assert_eq!(user.transactions().count().await?, 7);
    }

    Ok(())
}

#[laravel::test]
async fn movements_with_a_saved_date_and_amount_are_suspects(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let other = create!(Account::factory() { user: &user }).await?;
    let by_hand = async |account: &Account, description: &str, day: i8, amount: &str| {
        create!(Transaction::factory() {
            account,
            description,
            booked_on: date(2026, 12, day),
            amount: amount.parse::<Decimal>()?,
        })
        .await
    };
    by_hand(&account, "Regalo Ana", 5, "-24.50").await?;
    by_hand(&account, "Gimnasio", 9, "-30.00").await?;
    by_hand(&other, "Cine", 7, "-9.00").await?;

    // The gym at the end shares its description, so it matches before the transfer of the same day...
    let contents = "Fecha;Concepto;Importe\n\
        05/12/2026;BIZUM 1234;-24,50\n\
        05/12/2026;BIZUM 1234;24,50\n\
        06/12/2026;BIZUM 1234;-24,50\n\
        07/12/2026;CINE;-9,00\n\
        09/12/2026;TRANSFERENCIA;-30,00\n\
        10/12/2026;GIMNASIO;-30,00\n";
    let import = upload(&app, &user, &account, contents).await?;

    app.get(format!("/imports/{}", import.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("newCount", 4)
        .has_count("suspects", 2)
        .equals("suspects.0.position", 0)
        .equals("suspects.0.saved_description", "Regalo Ana")
        .equals("suspects.1.position", 5)
        .equals("suspects.1.saved_description", "Gimnasio");

    Ok(())
}
