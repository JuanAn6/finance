use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::models::{Account, Category, CategorySource, Transaction, User};

#[laravel::input]
pub struct CategorizeForm {
    #[validate(required, max_items(100))]
    pub transaction_ids: Vec<u64>,
    pub category_id: Option<u64>,
}

impl ValidatesRequest for CategorizeForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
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

pub async fn store(user: Authenticated<User>, Valid(form): Valid<CategorizeForm>) -> laravel::Result<Redirect> {
    let accounts: Vec<u64> = user.accounts().pluck(Account::id).await?;
    let transactions = Transaction::query()
        .filter(Transaction::id.is_in(form.transaction_ids))
        .filter(Transaction::account_id.is_in(accounts));

    let saved = update!(transactions {
        category_id: form.category_id,
        category_source: form.category_id.map(|_| CategorySource::Manual),
    })
    .await?;

    let message = match saved {
        1 => "Se ha guardado 1 movimiento.".to_owned(),
        count => format!("Se han guardado {count} movimientos."),
    };

    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}
