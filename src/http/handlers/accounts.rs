use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::models::{Account, AccountPolicy, User};

#[laravel::input(fills = Account)]
pub struct AccountForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(100))]
    pub bank: Option<String>,
}

impl ValidatesRequest for AccountForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };

        if request.route("account").is_some() {
            user.authorize(AccountPolicy::manage, &request.bound::<Account>().await?)
                .await?;
        }

        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(rules);
        };

        let account_id = request.route("account").and_then(|id| id.parse::<u64>().ok());

        Ok(rules.field(
            "name",
            [Rule::unique(Account::name)
                .filter(Account::user_id.eq(user.id))
                .ignore(account_id)],
        ))
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Cuentas"));

    let accounts = user.accounts().order_by(Account::name.asc()).get().await?;

    Ok(inertia::render("Accounts/Index", props! { accounts }))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<AccountForm>) -> laravel::Result<Redirect> {
    create!(Account { user: &*user, ..form }).await?;

    inertia::flash("toast", "Cuenta creada.")?;

    Ok(redirect!(index))
}

pub async fn update(mut account: Account, Valid(form): Valid<AccountForm>) -> laravel::Result<Redirect> {
    update!(account { ..form }).await?;

    inertia::flash("toast", "Cuenta guardada.")?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, account: Account) -> laravel::Result<Redirect> {
    user.authorize(AccountPolicy::manage, &account).await?;

    account.delete().await?;

    inertia::flash("toast", "Cuenta borrada.")?;

    Ok(redirect!(index))
}
