use std::collections::HashMap;

use laravel::db;
use laravel::numeric::Decimal;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::CategoryKind;
use crate::support::period::Period;

const MONTHS: i32 = 12;

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Figures {
    pub income: Decimal,
    pub expenses: Decimal,
    pub savings: Decimal,
}

#[derive(Debug, Serialize)]
pub struct CategoryExpenses {
    pub id: Option<u64>,
    pub name: Option<String>,
    pub color: Option<String>,
    pub amount: Decimal,
}

#[derive(Debug, Serialize)]
pub struct Month {
    pub month: Date,
    #[serde(flatten)]
    pub figures: Figures,
}

/// What a category with a monthly limit has spent in one whole month.
#[derive(Debug, Serialize, db::FromRow)]
pub struct CategoryLimit {
    pub id: u64,
    pub name: String,
    pub color: String,
    pub monthly_limit: Decimal,
    pub spent: Decimal,
}

#[derive(Debug, Serialize)]
pub struct Summary {
    pub figures: Figures,
    /// `None` when the earlier period has no movements to compare with.
    pub previous: Option<Figures>,
    pub categories: Vec<CategoryExpenses>,
    pub months: Vec<Month>,
    /// For the month in which the period ends.
    pub limits: Vec<CategoryLimit>,
    pub transactions: i64,
    pub uncategorized: i64,
}

#[derive(db::FromRow)]
struct Total {
    month: Date,
    kind: CategoryKind,
    category_id: Option<u64>,
    name: Option<String>,
    color: Option<String>,
    amount: Decimal,
    transactions: i64,
}

pub async fn summarize(user_id: u64, account_id: Option<u64>, period: &Period) -> laravel::Result<Summary> {
    let current = totals(user_id, account_id, period.from, period.to).await?;
    let previous = totals(user_id, account_id, period.previous_from, period.previous_to).await?;

    let last_month = period.to.first_of_month();
    let first_month = last_month.saturating_sub((MONTHS - 1).months());
    let year = totals(user_id, account_id, first_month, last_month.last_of_month()).await?;

    let months = (0..MONTHS)
        .map(|offset| first_month.saturating_add(offset.months()))
        .map(|month| Month {
            month,
            figures: figures(year.iter().filter(|total| total.month == month)),
        })
        .collect();

    let limits = limits(user_id, last_month, last_month.last_of_month()).await?;

    Ok(Summary {
        figures: figures(&current),
        previous: (!previous.is_empty()).then(|| figures(&previous)),
        months,
        limits,
        transactions: current.iter().map(|total| total.transactions).sum(),
        uncategorized: current
            .iter()
            .filter(|total| total.category_id.is_none())
            .map(|total| total.transactions)
            .sum(),
        categories: expenses_by_category(current),
    })
}

/// Adds up the movements by month and category. The category's kind decides whether they
/// are income or expenses, so refunds reduce expenses; without a category, the sign does.
async fn totals(user_id: u64, account_id: Option<u64>, from: Date, to: Date) -> laravel::Result<Vec<Total>> {
    db::query!(
        "select
            date_trunc('month', transactions.booked_on)::date as month,
            coalesce(categories.kind, case when transactions.amount < 0 then 'expense' else 'income' end) as kind,
            categories.id as category_id,
            categories.name,
            categories.color,
            sum(transactions.amount) as amount,
            count(*) as transactions
        from transactions
        join accounts on accounts.id = transactions.account_id
        left join categories on categories.id = transactions.category_id
        where accounts.user_id = {user_id}
            and ({account_id}::bigint is null or accounts.id = {account_id}::bigint)
            and transactions.booked_on between {from} and {to}
        group by 1, 2, 3, 4, 5"
    )
    .select_as()
    .await
}

/// Limits belong to the category, so they count every account. The closest to run out go first.
async fn limits(user_id: u64, from: Date, to: Date) -> laravel::Result<Vec<CategoryLimit>> {
    let kind = CategoryKind::Expense;

    db::query!(
        "select
            categories.id,
            categories.name,
            categories.color,
            categories.monthly_limit,
            -coalesce(sum(transactions.amount), 0) as spent
        from categories
        left join transactions on transactions.category_id = categories.id
            and transactions.booked_on between {from} and {to}
        where categories.user_id = {user_id}
            and categories.kind = {kind}
            and categories.monthly_limit is not null
        group by categories.id
        order by -coalesce(sum(transactions.amount), 0) / categories.monthly_limit desc, categories.name"
    )
    .select_as()
    .await
}

fn figures<'a>(totals: impl IntoIterator<Item = &'a Total>) -> Figures {
    let mut income = Decimal::from(0);
    let mut expenses = Decimal::from(0);

    for total in totals {
        match total.kind {
            CategoryKind::Income => income += &total.amount,
            CategoryKind::Expense => expenses -= &total.amount,
            CategoryKind::Transfer => {}
        }
    }

    let savings = &income - &expenses;

    Figures {
        income,
        expenses,
        savings,
    }
}

fn expenses_by_category(totals: Vec<Total>) -> Vec<CategoryExpenses> {
    let mut categories: HashMap<Option<u64>, CategoryExpenses> = HashMap::new();

    for total in totals.into_iter().filter(|total| total.kind == CategoryKind::Expense) {
        let category = categories.entry(total.category_id).or_insert(CategoryExpenses {
            id: total.category_id,
            name: total.name,
            color: total.color,
            amount: Decimal::from(0),
        });

        category.amount = &category.amount - &total.amount;
    }

    let mut categories: Vec<_> = categories.into_values().collect();

    categories.sort_by(|a, b| b.amount.cmp(&a.amount).then_with(|| a.name.cmp(&b.name)));

    categories
}
