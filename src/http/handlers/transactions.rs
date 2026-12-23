use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::models::{Account, Category, CategorySource, Transaction, TransactionPolicy, User};
use crate::support::text::normalize;

const PER_PAGE: u64 = 50;
const UNCATEGORIZED: &str = "none";

#[laravel::query]
#[derive(Serialize)]
pub struct TransactionFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub account: Option<u64>,
    /// A category's id, or `none` for the movements without one.
    pub category: Option<String>,
    pub from: Option<Date>,
    pub to: Option<Date>,
}

#[laravel::input(fills = Transaction)]
pub struct TransactionForm {
    pub category_id: Option<u64>,
    #[validate(max_length(255))]
    pub notes: Option<String>,
}

impl ValidatesRequest for TransactionForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };

        user.authorize(TransactionPolicy::manage, &request.bound::<Transaction>().await?)
            .await?;

        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(rules);
        };

        Ok(rules.field(
            "category_id",
            [Rule::exists(Category::id).filter(Category::user_id.eq(user.id))],
        ))
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<TransactionFilters>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Movimientos"));

    let uncategorized = filters.category.as_deref() == Some(UNCATEGORIZED);
    let category_id = filters
        .category
        .as_deref()
        .and_then(|category| category.parse::<u64>().ok());

    let transactions = user
        .transactions()
        .with(Transaction::account)
        .with(Transaction::category)
        .when_some(filters.search.as_deref(), |query, search| {
            let search = normalize(search);

            query.filter(db::raw!(
                "position({search} in translate(
                    lower(transactions.description || ' ' || coalesce(transactions.notes, '')),
                    'áàéèíïóòúüÁÀÉÈÍÏÓÒÚÜ',
                    'aaeeiioouuaaeeiioouu'
                )) > 0"
            ))
        })
        .when_some(filters.account, |query, id| {
            query.filter(Transaction::account_id.eq(id))
        })
        .when(uncategorized, |query| query.filter(Transaction::category_id.is_null()))
        .when_some(category_id, |query, id| query.filter(Transaction::category_id.eq(id)))
        .when_some(filters.from, |query, from| {
            query.filter(Transaction::booked_on.ge(from))
        })
        .when_some(filters.to, |query, to| query.filter(Transaction::booked_on.le(to)))
        .order_by(Transaction::booked_on.desc())
        .order_by(Transaction::id.desc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters);

    let accounts = user.accounts().order_by(Account::name.asc()).get().await?;
    let categories = user.categories().order_by(Category::name.asc()).get().await?;

    Ok(inertia::render(
        "Transactions/Index",
        props! { transactions, accounts, categories, filters },
    ))
}

pub async fn update(mut transaction: Transaction, Valid(form): Valid<TransactionForm>) -> laravel::Result<Redirect> {
    let category_source = if form.category_id == transaction.category_id {
        transaction.category_source
    } else {
        form.category_id.map(|_| CategorySource::Manual)
    };

    update!(transaction {
        category_source,
        ..form
    })
    .await?;

    inertia::flash("toast", "Movimiento guardado.")?;

    Ok(Redirect::back())
}
