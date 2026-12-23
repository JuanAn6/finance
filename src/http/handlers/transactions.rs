use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::{Deserialize, Serialize};

use crate::actions::rules::Matcher;
use crate::models::{Account, Category, CategorySource, Transaction, TransactionPolicy, User};
use crate::support::csv::Movement;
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

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Out,
    In,
}

#[laravel::input]
pub struct TransactionForm {
    #[validate(required)]
    pub account_id: u64,
    #[validate(required)]
    pub booked_on: Date,
    #[validate(required, max_length(500))]
    pub description: String,
    #[validate(required)]
    pub direction: Direction,
    /// Without a sign, because phone keyboards for numbers may not have one.
    #[validate(required, decimal(0, 2), min_value(0), max_value(999999999999))]
    pub amount: Decimal,
    pub category_id: Option<u64>,
    #[validate(max_length(255))]
    pub notes: Option<String>,
}

impl ValidatesRequest for TransactionForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };

        if request.route("transaction").is_some() {
            user.authorize(TransactionPolicy::manage, &request.bound::<Transaction>().await?)
                .await?;
        }

        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(rules);
        };

        Ok(rules
            .field(
                "account_id",
                [Rule::exists(Account::id).filter(Account::user_id.eq(user.id))],
            )
            .field(
                "category_id",
                [Rule::exists(Category::id).filter(Category::user_id.eq(user.id))],
            ))
    }
}

impl TransactionForm {
    fn signed_amount(&self) -> Decimal {
        match self.direction {
            Direction::Out => Decimal::from(0) - &self.amount,
            Direction::In => self.amount.clone(),
        }
    }

    /// The next free number among movements identical to this one.
    async fn next_occurrence(&self, edited_id: Option<u64>) -> laravel::Result<i32> {
        let last = Transaction::query()
            .filter(Transaction::account_id.eq(self.account_id))
            .filter(Transaction::booked_on.eq(self.booked_on))
            .filter(Transaction::amount.eq(self.signed_amount()))
            .filter(Transaction::description.eq(&self.description))
            .when_some(edited_id, |query, id| query.filter(Transaction::id.ne(id)))
            .max(Transaction::occurrence)
            .await?;

        Ok(last.unwrap_or(0) + 1)
    }

    async fn category_from_rules(
        &self,
        user: &User,
        imported_as: Option<&Movement>,
    ) -> laravel::Result<(Option<u64>, Option<CategorySource>)> {
        let category_id = Matcher::for_user(user.id)
            .await?
            .category_for(&self.description, imported_as);

        Ok((category_id, category_id.map(|_| CategorySource::Rule)))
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

pub async fn store(user: Authenticated<User>, Valid(form): Valid<TransactionForm>) -> laravel::Result<Redirect> {
    let (category_id, category_source) = match form.category_id {
        Some(id) => (Some(id), Some(CategorySource::Manual)),
        None => form.category_from_rules(&user, None).await?,
    };

    create!(Transaction {
        account_id: form.account_id,
        category_id,
        category_source,
        booked_on: form.booked_on,
        description: &form.description,
        amount: form.signed_amount(),
        occurrence: form.next_occurrence(None).await?,
        notes: form.notes,
    })
    .await?;

    inertia::flash("toast", "Movimiento añadido.")?;

    Ok(Redirect::back())
}

pub async fn update(
    user: Authenticated<User>,
    mut transaction: Transaction,
    Valid(form): Valid<TransactionForm>,
) -> laravel::Result<Redirect> {
    let amount = form.signed_amount();
    let is_renamed = form.description != transaction.description;
    let is_same_movement = !is_renamed
        && form.account_id == transaction.account_id
        && form.booked_on == transaction.booked_on
        && amount == transaction.amount;

    let (category_id, category_source) = if form.category_id != transaction.category_id {
        (form.category_id, form.category_id.map(|_| CategorySource::Manual))
    } else if is_renamed && transaction.category_source != Some(CategorySource::Manual) {
        form.category_from_rules(&user, transaction.imported_as.as_ref())
            .await?
    } else {
        (transaction.category_id, transaction.category_source)
    };

    let occurrence = if is_same_movement {
        transaction.occurrence
    } else {
        form.next_occurrence(Some(transaction.id)).await?
    };

    update!(transaction {
        account_id: form.account_id,
        category_id,
        category_source,
        booked_on: form.booked_on,
        description: form.description,
        amount,
        occurrence,
        notes: form.notes,
    })
    .await?;

    inertia::flash("toast", "Movimiento guardado.")?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, transaction: Transaction) -> laravel::Result<Redirect> {
    user.authorize(TransactionPolicy::manage, &transaction).await?;

    transaction.delete().await?;

    inertia::flash("toast", "Movimiento borrado.")?;

    Ok(Redirect::back())
}
