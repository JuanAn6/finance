use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::actions;
use crate::models::{Category, CategoryRule, CategoryRulePolicy, User};

#[laravel::input(fills = CategoryRule)]
pub struct RuleForm {
    #[validate(required, min_length(2), max_length(255))]
    pub pattern: String,
    #[validate(required)]
    pub category_id: u64,
}

impl ValidatesRequest for RuleForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };

        if request.route("category_rule").is_some() {
            user.authorize(CategoryRulePolicy::manage, &request.bound::<CategoryRule>().await?)
                .await?;
        }

        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(rules);
        };

        let rule_id = request.route("category_rule").and_then(|id| id.parse::<u64>().ok());

        Ok(rules
            .field(
                "pattern",
                [Rule::unique(CategoryRule::pattern)
                    .filter(CategoryRule::user_id.eq(user.id))
                    .ignore(rule_id)],
            )
            .field(
                "category_id",
                [Rule::exists(Category::id).filter(Category::user_id.eq(user.id))],
            ))
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Reglas"));

    let rules = user
        .category_rules()
        .with(CategoryRule::category)
        .order_by(CategoryRule::position.asc())
        .order_by(CategoryRule::id.desc())
        .get()
        .await?;
    let categories = user.categories().order_by(Category::name.asc()).get().await?;

    Ok(inertia::render("CategoryRules/Index", props! { rules, categories }))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<RuleForm>) -> laravel::Result<Redirect> {
    let changed = db::transaction(async |_| {
        // A new rule goes first, so it also works as an exception to the ones before it...
        let first = user.category_rules().min(CategoryRule::position).await?;

        create!(CategoryRule {
            user: &*user,
            position: first.unwrap_or(0) - 1,
            ..form
        })
        .await?;

        actions::rules::apply(&user).await
    })
    .await?;

    inertia::flash("toast", message("Regla creada.", changed))?;

    Ok(Redirect::back())
}

pub async fn update(
    user: Authenticated<User>,
    mut rule: CategoryRule,
    Valid(form): Valid<RuleForm>,
) -> laravel::Result<Redirect> {
    let changed = db::transaction(async |_| {
        update!(rule { ..form }).await?;

        actions::rules::apply(&user).await
    })
    .await?;

    inertia::flash("toast", message("Regla guardada.", changed))?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, rule: CategoryRule) -> laravel::Result<Redirect> {
    user.authorize(CategoryRulePolicy::manage, &rule).await?;

    let changed = db::transaction(async |_| {
        rule.delete().await?;

        actions::rules::apply(&user).await
    })
    .await?;

    inertia::flash("toast", message("Regla borrada.", changed))?;

    Ok(redirect!(index))
}

pub fn message(done: &str, changed: u64) -> String {
    match changed {
        0 => format!("{done} No cambia ningún movimiento."),
        1 => format!("{done} Ha cambiado la categoría de 1 movimiento."),
        count => format!("{done} Ha cambiado la categoría de {count} movimientos."),
    }
}
