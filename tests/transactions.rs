use app::actions;
use app::models::{Account, Category, CategoryRule, CategorySource, Import, Transaction, User};
use app::support::csv;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

/// What the edit form sends for a movement when nothing changes.
fn unchanged(transaction: &Transaction) -> Vec<(&'static str, String)> {
    let is_expense = transaction.amount < Decimal::from(0);

    vec![
        ("account_id", transaction.account_id.to_string()),
        ("booked_on", transaction.booked_on.to_string()),
        ("description", transaction.description.clone()),
        ("direction", if is_expense { "out" } else { "in" }.to_owned()),
        ("amount", transaction.amount.abs().to_string()),
    ]
}

fn with(mut form: Vec<(&'static str, String)>, changes: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    for (name, value) in changes {
        form.retain(|(field, _)| field != name);
        form.push((name, (*value).to_owned()));
    }

    form
}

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
        .form(with(
            unchanged(&transaction),
            &[("category_id", &category.id.to_string()), ("notes", "Cena")],
        ))
        .await
        .assert_redirect();

    let saved = Transaction::find_or_fail(transaction.id).await?;
    assert_eq!(saved.category_id, Some(category.id));
    assert_eq!(saved.notes.as_deref(), Some("Cena"));

    app.put(&url)
        .acting_as(&user)
        .form(with(unchanged(&transaction), &[("category_id", ""), ("notes", "")]))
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
        .form(with(
            unchanged(&transaction),
            &[("category_id", &foreign_category.id.to_string())],
        ))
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
        .form(with(unchanged(&foreign), &[("notes", "Mía")]))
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

#[laravel::test]
async fn users_can_add_transactions_by_hand(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let food = create!(Category::factory() { user: &user }).await?;
    let leisure = create!(Category::factory() { user: &user }).await?;
    create!(CategoryRule::factory() { user: &user, category: &food, pattern: "cafe" }).await?;
    let coffee = [
        ("account_id", account.id.to_string()),
        ("booked_on", "2026-12-05".to_owned()),
        ("description", "Café".to_owned()),
        ("direction", "out".to_owned()),
        ("amount", "1.5".to_owned()),
    ];

    // Two identical coffees on the same day are two movements...
    for changes in [
        &[][..],
        &[("category_id", leisure.id.to_string().as_str()), ("notes", "Con Ana")][..],
        &[("description", "Nómina"), ("direction", "in"), ("amount", "1900")][..],
    ] {
        app.post("/transactions")
            .acting_as(&user)
            .form(with(coffee.to_vec(), changes))
            .await
            .assert_redirect();
    }

    let saved = user.transactions().order_by(Transaction::id.asc()).get().await?;
    let summary: Vec<_> = saved
        .iter()
        .map(|saved| {
            (
                saved.amount.to_string(),
                saved.occurrence,
                saved.category_id,
                saved.category_source,
            )
        })
        .collect();

    assert_eq!(
        summary,
        [
            ("-1.50".to_owned(), 1, Some(food.id), Some(CategorySource::Rule)),
            ("-1.50".to_owned(), 2, Some(leisure.id), Some(CategorySource::Manual)),
            ("1900.00".to_owned(), 1, None, None),
        ]
    );
    assert_eq!(saved[1].notes.as_deref(), Some("Con Ana"));

    Ok(())
}

#[laravel::test]
async fn invalid_transactions_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let foreign = Account::factory().create().await?;

    app.post("/transactions")
        .acting_as(&user)
        .form([("notes", "Nada más")])
        .await
        .assert_invalid(&["account_id", "booked_on", "description", "direction", "amount"]);
    app.post("/transactions")
        .acting_as(&user)
        .form([
            ("account_id", foreign.id.to_string()),
            ("booked_on", "2026-12-05".to_owned()),
            ("description", "Café".to_owned()),
            ("direction", "out".to_owned()),
            ("amount", "-3".to_owned()),
        ])
        .await
        .assert_invalid_messages(&[
            ("account_id", "El valor elegido en cuenta no es válido."),
            ("amount", "El campo importe debe ser como mínimo 0."),
        ]);

    assert_eq!(Transaction::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn changing_the_description_applies_the_rules_unless_the_category_is_manual(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let food = create!(Category::factory() { user: &user }).await?;
    let leisure = create!(Category::factory() { user: &user }).await?;
    create!(CategoryRule::factory() { user: &user, category: &food, pattern: "cafe" }).await?;
    let plain = create!(Transaction::factory() { account: &account, description: "Bar" }).await?;
    let manual = create!(Transaction::factory() {
        account: &account, description: "Cine", category: &leisure, category_source: Some(CategorySource::Manual),
    })
    .await?;

    for (transaction, category_id) in [(&plain, String::new()), (&manual, leisure.id.to_string())] {
        app.put(format!("/transactions/{}", transaction.id))
            .acting_as(&user)
            .form(with(
                unchanged(transaction),
                &[("description", "Café"), ("category_id", &category_id)],
            ))
            .await
            .assert_redirect();
    }

    let plain = Transaction::find_or_fail(plain.id).await?;
    let manual = Transaction::find_or_fail(manual.id).await?;
    assert_eq!((plain.category_id, plain.occurrence), (Some(food.id), 1));
    assert_eq!((manual.category_id, manual.occurrence), (Some(leisure.id), 2));

    Ok(())
}

#[laravel::test]
async fn edited_transactions_are_not_imported_again_and_keep_their_rule(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let other = create!(Account::factory() { user: &user }).await?;
    let contents = "Fecha;Concepto;Importe\n01/12/2026;Café;-1,50\n01/12/2026;Café;-1,50\n02/12/2026;Pan;-2,00\n";
    let food = create!(Category::factory() { user: &user }).await?;
    create!(CategoryRule::factory() { user: &user, category: &food, pattern: "cafe" }).await?;
    let format = csv::detect(contents, None);
    let import = async || {
        create!(Import {
            account: &account,
            filename: "a.csv",
            contents,
            format: format.clone()
        })
        .await
    };

    assert_eq!(actions::imports::complete(&import().await?, &[]).await?, 3);

    let saved = user.transactions().order_by(Transaction::id.asc()).get().await?;
    let account_id = other.id.to_string();
    let food_id = food.id.to_string();
    let edits: [&[(&'static str, &str)]; 3] = [
        &[
            ("description", "Desayuno"),
            ("booked_on", "2025-06-01"),
            ("category_id", &food_id),
        ],
        &[("notes", "Sin más cambios")],
        &[("amount", "2.20"), ("account_id", &account_id)],
    ];

    for (transaction, changes) in saved.iter().zip(edits) {
        app.put(format!("/transactions/{}", transaction.id))
            .acting_as(&user)
            .form(with(unchanged(transaction), changes))
            .await
            .assert_redirect();
    }

    let renamed = Transaction::find_or_fail(saved[0].id).await?;
    assert_eq!(
        (renamed.category_id, renamed.category_source),
        (Some(food.id), Some(CategorySource::Rule))
    );
    let edited = Transaction::find_or_fail(saved[2].id).await?;
    assert_eq!(
        (edited.account_id, edited.amount.to_string()),
        (other.id, "-2.20".to_owned())
    );
    let original = edited.imported_as.expect("imported movements keep the original");
    assert_eq!(
        (original.description.as_str(), original.amount.to_string()),
        ("Pan", "-2.00".to_owned())
    );

    assert_eq!(actions::imports::complete(&import().await?, &[]).await?, 0);
    assert_eq!(user.transactions().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn users_can_only_delete_their_own_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let deleted = create!(Transaction::factory() { account: &account }).await?;
    let kept = create!(Transaction::factory() { account: &account }).await?;
    let foreign = Transaction::factory().create().await?;

    app.delete(format!("/transactions/{}", deleted.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.delete(format!("/transactions/{}", foreign.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    let left: Vec<u64> = Transaction::query()
        .order_by(Transaction::id.asc())
        .pluck(Transaction::id)
        .await?;
    assert_eq!(left, [kept.id, foreign.id]);

    Ok(())
}
