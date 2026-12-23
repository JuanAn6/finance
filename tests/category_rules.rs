use app::models::{Account, Category, CategoryRule, CategorySource, Transaction, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn category_of(transaction: &Transaction) -> laravel::Result<(Option<u64>, Option<CategorySource>)> {
    let transaction = Transaction::find_or_fail(transaction.id).await?;

    Ok((transaction.category_id, transaction.category_source))
}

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
async fn guests_cannot_see_rules(app: Application) {
    app.get("/category-rules").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_new_rule_categorizes_matching_transactions_except_manual_ones(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let food = create!(Category::factory() { user: &user }).await?;
    let other = create!(Category::factory() { user: &user }).await?;
    let matching = create!(Transaction::factory() { account: &account, description: "COMPRA CAFETERÍA 12" }).await?;
    let different = create!(Transaction::factory() { account: &account, description: "Luz" }).await?;
    let manual = create!(Transaction::factory() { account: &account, description: "Cafetería" }).await?;
    let foreign = create!(Transaction::factory() { description: "Cafetería" }).await?;

    app.put(format!("/transactions/{}", manual.id))
        .acting_as(&user)
        .form(with(unchanged(&manual), &[("category_id", &other.id.to_string())]))
        .await
        .assert_redirect();
    app.post("/category-rules")
        .acting_as(&user)
        .form([
            ("pattern", "cafeteria".to_owned()),
            ("category_id", food.id.to_string()),
        ])
        .await
        .assert_redirect();

    assert_eq!(
        category_of(&matching).await?,
        (Some(food.id), Some(CategorySource::Rule))
    );
    assert_eq!(category_of(&different).await?, (None, None));
    assert_eq!(
        category_of(&manual).await?,
        (Some(other.id), Some(CategorySource::Manual))
    );
    assert_eq!(category_of(&foreign).await?, (None, None));

    Ok(())
}

#[laravel::test]
async fn rules_categorize_imported_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let food = create!(Category::factory() { user: &user }).await?;
    create!(CategoryRule::factory() { user: &user, category: &food, pattern: "Mercadona" }).await?;
    create!(CategoryRule::factory() { pattern: "Luz" }).await?;

    app.post("/imports")
        .acting_as(&user)
        .attach(
            "file",
            Attachment::from_data(
                "Fecha;Concepto;Importe\n01/12/2026;COMPRA MERCADONA;-9,00\n02/12/2026;Luz;-40,00\n",
                "movimientos.csv",
            ),
        )
        .form([("account_id", account.id.to_string())])
        .await
        .assert_redirect();
    let import = user.imports().first_or_fail().await?;
    app.post(format!("/imports/{}/complete", import.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/imports");

    let saved = user.transactions().order_by(Transaction::booked_on.asc()).get().await?;
    assert_eq!(saved[0].category_id, Some(food.id));
    assert_eq!(saved[0].category_source, Some(CategorySource::Rule));
    assert_eq!((saved[1].category_id, saved[1].category_source), (None, None));

    Ok(())
}

#[laravel::test]
async fn the_rule_on_top_wins(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let shopping = create!(Category::factory() { user: &user }).await?;
    let subscriptions = create!(Category::factory() { user: &user }).await?;
    let transaction = create!(Transaction::factory() { account: &account, description: "AMAZON PRIME" }).await?;

    for (pattern, category) in [("Amazon", &shopping), ("Prime", &subscriptions)] {
        app.post("/category-rules")
            .acting_as(&user)
            .form([
                ("pattern", pattern.to_owned()),
                ("category_id", category.id.to_string()),
            ])
            .await
            .assert_redirect();

        assert_eq!(category_of(&transaction).await?.0, Some(category.id));
    }

    let amazon = user
        .category_rules()
        .filter(CategoryRule::pattern.eq("Amazon"))
        .first_or_fail()
        .await?;

    app.post(format!("/category-rules/{}/raise", amazon.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/category-rules");

    assert_eq!(category_of(&transaction).await?.0, Some(shopping.id));
    app.get("/category-rules")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("CategoryRules/Index")
        .has_count("rules", 2)
        .equals("rules.0.pattern", "Amazon");

    Ok(())
}

#[laravel::test]
async fn editing_or_deleting_a_rule_recalculates_its_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let coffee = create!(Transaction::factory() { account: &account, description: "Café" }).await?;
    let bread = create!(Transaction::factory() { account: &account, description: "Pan" }).await?;
    let rule = create!(CategoryRule::factory() { user: &user, category: &category, pattern: "Café" }).await?;
    let url = format!("/category-rules/{}", rule.id);

    app.put(&url)
        .acting_as(&user)
        .form([("pattern", "Pan".to_owned()), ("category_id", category.id.to_string())])
        .await
        .assert_redirect_to("/category-rules");
    assert_eq!(category_of(&coffee).await?, (None, None));
    assert_eq!(
        category_of(&bread).await?,
        (Some(category.id), Some(CategorySource::Rule))
    );

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/category-rules");
    assert_eq!(category_of(&bread).await?, (None, None));

    Ok(())
}

#[laravel::test]
async fn adding_a_note_does_not_make_a_category_manual(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let transaction = create!(Transaction::factory() {
        account: &account, category: &category, category_source: Some(CategorySource::Rule),
    })
    .await?;

    app.put(format!("/transactions/{}", transaction.id))
        .acting_as(&user)
        .form(with(
            unchanged(&transaction),
            &[("category_id", &category.id.to_string()), ("notes", "Cena")],
        ))
        .await
        .assert_redirect();
    assert_eq!(category_of(&transaction).await?.1, Some(CategorySource::Rule));

    app.post("/transactions/categorize")
        .acting_as(&user)
        .json(json!({ "transaction_ids": [transaction.id], "category_id": category.id }))
        .await
        .assert_redirect();
    assert_eq!(category_of(&transaction).await?.1, Some(CategorySource::Manual));

    Ok(())
}

#[laravel::test]
async fn invalid_rules_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let foreign = Category::factory().create().await?;
    create!(CategoryRule::factory() { user: &user, category: &category, pattern: "Luz" }).await?;

    for (pattern, category_id, error) in [
        ("Luz", category.id.to_string(), "pattern"),
        ("a", category.id.to_string(), "pattern"),
        ("Agua", foreign.id.to_string(), "category_id"),
        ("Agua", String::new(), "category_id"),
    ] {
        app.post("/category-rules")
            .acting_as(&user)
            .form([("pattern", pattern.to_owned()), ("category_id", category_id)])
            .await
            .assert_invalid(&[error]);
    }

    app.post("/category-rules")
        .acting_as(&user)
        .form([("pattern", "Agua")])
        .await
        .assert_invalid_messages(&[("category_id", "El campo categoría es obligatorio.")]);

    assert_eq!(user.category_rules().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn rules_of_other_users_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rule = create!(CategoryRule::factory() { pattern: "Ajena" }).await?;
    let url = format!("/category-rules/{}", rule.id);

    app.put(&url)
        .acting_as(&user)
        .form([("pattern", "Mía")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();
    app.post(format!("{url}/raise"))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert_eq!(CategoryRule::find_or_fail(rule.id).await?.pattern, "Ajena");

    Ok(())
}
