use laravel::db;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::category_rules::{self, message};
use crate::models::{CategoryRule, CategoryRulePolicy, User};

/// Moves the rule one place up, ahead of the one that used to win over it.
pub async fn store(user: Authenticated<User>, rule: CategoryRule) -> laravel::Result<Redirect> {
    user.authorize(CategoryRulePolicy::manage, &rule).await?;

    let changed = db::transaction(async |_| {
        let mut rules = user
            .category_rules()
            .order_by(CategoryRule::position.asc())
            .order_by(CategoryRule::id.desc())
            .get()
            .await?;

        if let Some(index) = rules
            .iter()
            .position(|other| other.id == rule.id)
            .filter(|index| *index > 0)
        {
            rules.swap(index - 1, index);
        }

        for (position, mut rule) in (0..).zip(rules) {
            update!(rule { position }).await?;
        }

        actions::rules::apply(&user).await
    })
    .await?;

    inertia::flash("toast", message("Orden guardado.", changed))?;

    Ok(redirect!(category_rules::index))
}
