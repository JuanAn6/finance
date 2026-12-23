use app::models::{Account, Category, CategoryKind, Transaction, User};
use app::support::period::{Period, PeriodName};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

const NOVEMBER: &str = "/?period=custom&from=2026-11-01&to=2026-11-30";

async fn spend(
    account: &Account,
    category: Option<&Category>,
    booked_on: Date,
    amount: &str,
) -> laravel::Result<Transaction> {
    create!(Transaction::factory() {
        account_id: account.id,
        category_id: category.map(|category| category.id),
        booked_on,
        amount: amount.parse::<Decimal>()?,
    })
    .await
}

fn range(period: &Period) -> [String; 4] {
    [period.from, period.to, period.previous_from, period.previous_to].map(|date| date.to_string())
}

#[test]
fn unfinished_periods_are_compared_with_the_same_days() {
    let today = date(2026, 12, 23);

    for (name, expected) in [
        (
            PeriodName::ThisMonth,
            ["2026-12-01", "2026-12-23", "2026-11-01", "2026-11-23"],
        ),
        (
            PeriodName::PreviousMonth,
            ["2026-11-01", "2026-11-30", "2026-10-01", "2026-10-31"],
        ),
        (
            PeriodName::LastThreeMonths,
            ["2026-10-01", "2026-12-23", "2026-07-01", "2026-09-23"],
        ),
        (
            PeriodName::ThisYear,
            ["2026-01-01", "2026-12-23", "2025-01-01", "2025-12-23"],
        ),
    ] {
        assert_eq!(range(&Period::new(name, None, today)), expected);
    }

    let end_of_march = Period::new(PeriodName::ThisMonth, None, date(2026, 3, 31));
    assert_eq!(
        range(&end_of_march),
        ["2026-03-01", "2026-03-31", "2026-02-01", "2026-02-28"]
    );
}

#[test]
fn custom_periods_are_compared_with_as_many_days_before() {
    let today = date(2026, 12, 23);
    let expected = ["2026-11-10", "2026-11-19", "2026-10-31", "2026-11-09"];
    let (from, to) = (date(2026, 11, 10), date(2026, 11, 19));

    assert_eq!(
        range(&Period::new(PeriodName::Custom, Some((from, to)), today)),
        expected
    );
    assert_eq!(
        range(&Period::new(PeriodName::Custom, Some((to, from)), today)),
        expected
    );
    assert_eq!(Period::new(PeriodName::Custom, None, today).name, PeriodName::ThisMonth);
}

#[laravel::test]
async fn totals_follow_the_kind_of_each_category(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let food = create!(Category::factory() { user: &user, name: "Comida" }).await?;
    let shopping = create!(Category::factory() { user: &user, name: "Compras" }).await?;
    let salary = create!(Category::factory() { user: &user, kind: CategoryKind::Income }).await?;
    let transfers = create!(Category::factory() { user: &user, kind: CategoryKind::Transfer }).await?;

    spend(&account, Some(&salary), date(2026, 11, 1), "1900.00").await?;
    spend(&account, Some(&food), date(2026, 11, 2), "-100.10").await?;
    spend(&account, Some(&food), date(2026, 11, 30), "-50.20").await?;
    spend(&account, Some(&shopping), date(2026, 11, 5), "-80.00").await?;
    spend(&account, Some(&shopping), date(2026, 11, 9), "30.00").await?;
    spend(&account, Some(&transfers), date(2026, 11, 9), "-500.00").await?;
    spend(&account, None, date(2026, 11, 10), "-10.00").await?;
    spend(&account, None, date(2026, 11, 10), "5.00").await?;
    // Outside the period or from someone else...
    spend(&account, Some(&food), date(2026, 10, 31), "-7.00").await?;
    spend(&account, Some(&food), date(2026, 12, 1), "-9.00").await?;
    spend(&Account::factory().create().await?, None, date(2026, 11, 10), "-999.00").await?;

    app.get(NOVEMBER)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("summary.figures.income", "1905.00")
        .equals("summary.figures.expenses", "210.30")
        .equals("summary.figures.savings", "1694.70")
        .equals("summary.previous.expenses", "7.00")
        .equals("summary.transactions", 8)
        .equals("summary.uncategorized", 2)
        .has_count("summary.categories", 3)
        .equals("summary.categories.0.name", "Comida")
        .equals("summary.categories.0.amount", "150.30")
        .equals("summary.categories.1.amount", "50.00")
        .equals("summary.categories.2.id", json!(null))
        .equals("summary.categories.2.amount", "10.00")
        .has_count("largestExpenses", 4)
        .equals("largestExpenses.0.amount", "-100.10");

    Ok(())
}

#[laravel::test]
async fn months_cover_the_year_until_the_end_of_the_period(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    spend(&account, None, date(2025, 11, 30), "-1.00").await?;
    spend(&account, None, date(2025, 12, 1), "-2.00").await?;
    spend(&account, None, date(2026, 11, 30), "-3.00").await?;
    spend(&account, None, date(2026, 12, 1), "-4.00").await?;

    app.get(NOVEMBER)
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("summary.months", 12)
        .equals("summary.months.0.month", "2025-12-01")
        .equals("summary.months.0.expenses", "2.00")
        .equals("summary.months.1.expenses", "0")
        .equals("summary.months.11.month", "2026-11-01")
        .equals("summary.months.11.expenses", "3.00")
        .equals("summary.previous", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_summary_can_be_limited_to_one_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let other = create!(Account::factory() { user: &user }).await?;
    let foreign = Account::factory().create().await?;
    spend(&account, None, date(2026, 11, 2), "-10.00").await?;
    spend(&other, None, date(2026, 11, 2), "-20.00").await?;
    spend(&foreign, None, date(2026, 11, 2), "-40.00").await?;

    for (id, expenses, listed) in [(account.id, "10.00", 1), (foreign.id, "0", 0)] {
        app.get(format!("{NOVEMBER}&account={id}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("summary.figures.expenses", expenses)
            .has_count("largestExpenses", listed);
    }

    Ok(())
}

#[laravel::test]
async fn strange_periods_do_not_break_the_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for query in [
        "",
        "?period=otro",
        "?period=custom",
        "?period=custom&from=2026-11-30&to=2026-11-01",
        "?period=custom&from=0001-01-01&to=9999-12-31",
        "?period=custom&from=-009999-01-01&to=-009999-01-02",
    ] {
        app.get(format!("/{query}"))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("hasTransactions", false);
    }

    Ok(())
}

#[laravel::test]
async fn limits_compare_the_whole_month_in_every_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(Account::factory() { user: &user }).await?;
    let other = create!(Account::factory() { user: &user }).await?;
    let limit = |amount: &str| amount.parse::<Decimal>();
    let food = create!(Category::factory() { user: &user, name: "Comida", monthly_limit: limit("200")? }).await?;
    let leisure = create!(Category::factory() { user: &user, name: "Ocio", monthly_limit: limit("50")? }).await?;
    create!(Category::factory() { user: &user, name: "Viajes", monthly_limit: limit("100")? }).await?;
    // Without a limit, not an expense or from someone else...
    create!(Category::factory() { user: &user }).await?;
    create!(Category::factory() { user: &user, kind: CategoryKind::Income, monthly_limit: limit("10")? }).await?;
    create!(Category::factory() { monthly_limit: limit("10")? }).await?;

    spend(&account, Some(&food), date(2026, 11, 1), "-100.00").await?;
    spend(&other, Some(&food), date(2026, 11, 30), "-40.00").await?;
    spend(&other, Some(&food), date(2026, 11, 30), "15.00").await?;
    spend(&account, Some(&food), date(2026, 10, 31), "-500.00").await?;
    spend(&account, Some(&food), date(2026, 12, 1), "-500.00").await?;
    spend(&account, Some(&leisure), date(2026, 11, 5), "-60.00").await?;

    app.get(format!(
        "/?period=custom&from=2026-09-10&to=2026-11-10&account={}",
        account.id
    ))
    .acting_as(&user)
    .await
    .assert_ok()
    .assert_inertia()
    .has_count("summary.limits", 3)
    .equals("summary.limits.0.name", "Ocio")
    .equals("summary.limits.0.spent", "60.00")
    .equals("summary.limits.0.monthly_limit", "50.00")
    .equals("summary.limits.1.name", "Comida")
    .equals("summary.limits.1.spent", "125.00")
    .equals("summary.limits.2.name", "Viajes")
    .equals("summary.limits.2.spent", "0");

    Ok(())
}

#[laravel::test]
async fn the_demo_data_fills_the_summary_and_can_be_seeded_twice(app: Application) -> laravel::Result<()> {
    app::seeders::database().await?;
    app::seeders::database().await?;

    let user = User::query()
        .filter(User::email.eq("admin@example.com"))
        .first_or_fail()
        .await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("hasTransactions", true)
        .equals("summary.figures.income", "2150.00")
        .has_count("summary.limits", 6)
        .has_count("accounts", 2);

    Ok(())
}
