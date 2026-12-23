use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::summary::summarize;
use crate::models::{Account, Category, CategoryKind, Transaction, User};
use crate::support::period::{Period, PeriodName};

const TIMEZONE: &str = "Europe/Madrid";
const LARGEST_EXPENSES: u64 = 5;
/// Half-typed years, such as 0002, have no earlier period that the database can hold.
const YEARS: std::ops::RangeInclusive<i16> = 1900..=2999;

#[laravel::query]
pub struct SummaryFilters {
    #[default = PeriodName::ThisMonth]
    pub period: PeriodName,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub account: Option<u64>,
}

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>, Query(filters): Query<SummaryFilters>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Resumen"));

    let today = laravel::now().in_tz(TIMEZONE)?.date();
    let custom = filters
        .from
        .zip(filters.to)
        .filter(|(from, to)| YEARS.contains(&from.year()) && YEARS.contains(&to.year()));
    let period = Period::new(filters.period, custom, today);
    let summary = summarize(user.id, filters.account, &period).await?;

    let expense_categories: Vec<u64> = user
        .categories()
        .filter(Category::kind.eq(CategoryKind::Expense))
        .pluck(Category::id)
        .await?;
    let largest_expenses = user
        .transactions()
        .with(Transaction::category)
        .filter(Transaction::booked_on.between(period.from, period.to))
        .filter(Transaction::amount.lt(Decimal::from(0)))
        .filter(Transaction::category_id.is_null() | Transaction::category_id.is_in(expense_categories))
        .when_some(filters.account, |query, id| {
            query.filter(Transaction::account_id.eq(id))
        })
        .order_by(Transaction::amount.asc())
        .order_by(Transaction::id.asc())
        .limit(LARGEST_EXPENSES)
        .get()
        .await?;

    let accounts = user.accounts().order_by(Account::name.asc()).get().await?;
    let has_transactions = user.transactions().exists().await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            period,
            account => filters.account,
            accounts,
            summary,
            largestExpenses => largest_expenses,
            hasTransactions => has_transactions,
        },
    ))
}
