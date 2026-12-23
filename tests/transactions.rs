use app::models::{Account, Category, Transaction, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn guests_cannot_see_transactions(app: Application) {
    app.get("/transactions").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_only_see_their_own_transactions_newest_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    for (description, day) in [("Viejo", 1), ("Nuevo", 9)] {
        create!(Transaction::factory() { account: &account, description, booked_on: date(2026, 12, day) }).await?;
    }
    Transaction::factory().create().await?;

    app.get("/transactions")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Transactions/Index")
        .has_count("transactions.data", 2)
        .equals("transactions.data.0.description", "Nuevo")
        .equals("transactions.data.0.account.name", &account.name);

    Ok(())
}

#[laravel::test]
async fn transactions_can_be_filtered(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let savings = create!(Account::factory() { user: &user }).await?;
    let food = create!(Category::factory() { user: &user }).await?;
    create!(Transaction::factory() {
        account: &account, category: &food, description: "MERCADONA 100%", booked_on: date(2026, 11, 30),
    })
    .await?;
    create!(Transaction::factory() {
        account: &account, description: "NÓMINA", notes: "Paga extra", booked_on: date(2026, 12, 1),
    })
    .await?;
    create!(Transaction::factory() {
        account: &savings, description: "Intereses", booked_on: date(2026, 12, 31),
    })
    .await?;

    for (query, expected) in [
        ("search=nomina".to_owned(), vec!["NÓMINA"]),
        ("search=N%C3%B3mina".to_owned(), vec!["NÓMINA"]),
        ("search=EXTRA".to_owned(), vec!["NÓMINA"]),
        ("search=%25".to_owned(), vec!["MERCADONA 100%"]),
        (format!("account={}", savings.id), vec!["Intereses"]),
        (format!("category={}", food.id), vec!["MERCADONA 100%"]),
        ("category=none".to_owned(), vec!["Intereses", "NÓMINA"]),
        ("from=2026-12-01&to=2026-12-31".to_owned(), vec!["Intereses", "NÓMINA"]),
        ("to=2026-11-30".to_owned(), vec!["MERCADONA 100%"]),
        (format!("category=none&account={}", account.id), vec!["NÓMINA"]),
        (
            "from=ayer&account=x".to_owned(),
            vec!["Intereses", "NÓMINA", "MERCADONA 100%"],
        ),
    ] {
        let response = app.get(format!("/transactions?{query}")).acting_as(&user).await;
        let page = response.assert_ok().assert_inertia();
        page.has_count("transactions.data", expected.len());

        for (index, description) in expected.into_iter().enumerate() {
            page.equals(&format!("transactions.data.{index}.description"), description);
        }
    }

    Ok(())
}

#[laravel::test]
async fn pages_keep_the_filters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    for _ in 0..51 {
        create!(Transaction::factory() { account: &account }).await?;
    }

    app.get("/transactions?category=none")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions.data", 50)
        .equals("transactions.total", 51);

    app.get("/transactions?category=none&page=2")
        .acting_as(&user)
        .await
        .assert_see("category=none")
        .assert_inertia()
        .has_count("transactions.data", 1);

    Ok(())
}

#[laravel::test]
async fn users_can_categorize_and_annotate_a_transaction(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let transaction = create!(Transaction::factory() { account: &account }).await?;
    let url = format!("/transactions/{}", transaction.id);

    app.put(&url)
        .acting_as(&user)
        .form([("category_id", category.id.to_string()), ("notes", "Cena".to_owned())])
        .await
        .assert_redirect();

    let saved = Transaction::find_or_fail(transaction.id).await?;
    assert_eq!(saved.category_id, Some(category.id));
    assert_eq!(saved.notes.as_deref(), Some("Cena"));

    app.put(&url)
        .acting_as(&user)
        .form([("category_id", ""), ("notes", "")])
        .await
        .assert_redirect();

    let saved = Transaction::find_or_fail(transaction.id).await?;
    assert_eq!((saved.category_id, saved.notes), (None, None));

    Ok(())
}

#[laravel::test]
async fn users_can_categorize_several_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let first = create!(Transaction::factory() { account: &account }).await?;
    let second = create!(Transaction::factory() { account: &account }).await?;
    let untouched = create!(Transaction::factory() { account: &account }).await?;
    let foreign = Transaction::factory().create().await?;

    app.post("/transactions/categorize")
        .acting_as(&user)
        .json(json!({ "transaction_ids": [first.id, second.id, foreign.id], "category_id": category.id }))
        .await
        .assert_redirect();

    for (id, expected) in [
        (first.id, Some(category.id)),
        (second.id, Some(category.id)),
        (untouched.id, None),
        (foreign.id, None),
    ] {
        assert_eq!(Transaction::find_or_fail(id).await?.category_id, expected);
    }

    app.post("/transactions/categorize")
        .acting_as(&user)
        .json(json!({ "transaction_ids": [first.id], "category_id": null }))
        .await
        .assert_redirect();

    assert_eq!(Transaction::find_or_fail(first.id).await?.category_id, None);

    Ok(())
}

#[laravel::test]
async fn categories_and_transactions_of_other_users_cannot_be_used(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let transaction = create!(Transaction::factory() { account: &account }).await?;
    let foreign_category = Category::factory().create().await?;
    let foreign = Transaction::factory().create().await?;

    app.put(format!("/transactions/{}", transaction.id))
        .acting_as(&user)
        .form([("category_id", foreign_category.id.to_string())])
        .await
        .assert_invalid(&["category_id"]);
    app.post("/transactions/categorize")
        .acting_as(&user)
        .form([
            ("transaction_ids[]", transaction.id.to_string()),
            ("category_id", foreign_category.id.to_string()),
        ])
        .await
        .assert_invalid(&["category_id"]);
    app.put(format!("/transactions/{}", foreign.id))
        .acting_as(&user)
        .form([("notes", "Mía")])
        .await
        .assert_not_found();

    assert_eq!(Transaction::find_or_fail(transaction.id).await?.category_id, None);

    Ok(())
}

#[laravel::test]
async fn deleting_a_category_keeps_its_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let transaction = create!(Transaction::factory() { account: &account, category: &category }).await?;

    app.delete(format!("/categories/{}", category.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/categories");

    assert_eq!(Transaction::find_or_fail(transaction.id).await?.category_id, None);

    Ok(())
}

#[laravel::test]
async fn a_page_that_no_longer_exists_still_reports_the_total(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    create!(Transaction::factory() { account: &account }).await?;

    app.get("/transactions?page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("transactions.data", 0)
        .equals("transactions.total", 1);

    Ok(())
}
