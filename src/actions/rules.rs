use std::collections::HashMap;

use laravel::db;
use laravel::model::update;

use crate::models::{CategoryRule, CategorySource, Transaction, User};
use crate::support::csv::Movement;
use crate::support::text::normalize;

const UPDATE_ROWS: usize = 1000;

/// A user's rules, ready to compare with many descriptions.
pub struct Matcher(Vec<(String, u64)>);

impl Matcher {
    pub async fn for_user(user_id: u64) -> laravel::Result<Self> {
        let rules = CategoryRule::query()
            .filter(CategoryRule::user_id.eq(user_id))
            .order_by(CategoryRule::position.asc())
            .order_by(CategoryRule::id.desc())
            .get()
            .await?;

        Ok(Self(
            rules
                .into_iter()
                .map(|rule| (normalize(&rule.pattern), rule.category_id))
                .collect(),
        ))
    }

    /// Also looks at the bank's own description, so renaming a movement does not lose its category.
    pub fn category_for(&self, description: &str, imported_as: Option<&Movement>) -> Option<u64> {
        let description = normalize(description);
        let original = imported_as.map(|original| normalize(&original.description));

        self.0
            .iter()
            .find(|(pattern, _)| {
                description.contains(pattern) || original.as_ref().is_some_and(|original| original.contains(pattern))
            })
            .map(|(_, category_id)| *category_id)
    }
}

/// Recalculates every category that was not chosen by hand. Returns how many changed.
pub async fn apply(user: &User) -> laravel::Result<u64> {
    db::transaction(async |_| {
        let matcher = Matcher::for_user(user.id).await?;
        let not_manual = Transaction::category_id.is_null() | Transaction::category_source.eq(CategorySource::Rule);
        let transactions = user.transactions().filter(not_manual.clone()).get().await?;
        let mut changes: HashMap<Option<u64>, Vec<u64>> = HashMap::new();

        for transaction in transactions {
            let category_id = matcher.category_for(&transaction.description, transaction.imported_as.as_ref());

            if category_id != transaction.category_id {
                changes.entry(category_id).or_default().push(transaction.id);
            }
        }

        let mut changed = 0;

        for (category_id, ids) in changes {
            for ids in ids.chunks(UPDATE_ROWS) {
                let transactions = Transaction::query()
                    .filter(Transaction::id.is_in(ids.to_vec()))
                    .filter(not_manual.clone());

                changed += update!(transactions {
                    category_id,
                    category_source: category_id.map(|_| CategorySource::Rule),
                })
                .await?;
            }
        }

        Ok(changed)
    })
    .await
}
