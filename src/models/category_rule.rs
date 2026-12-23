use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Category, User};

#[model]
pub struct CategoryRule {
    pub id: u64,
    pub user_id: u64,
    pub category_id: u64,
    /// The text a movement's description must contain.
    pub pattern: String,
    /// The matching rule with the lowest position wins.
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
}

pub struct CategoryRulePolicy;

#[policy]
impl CategoryRulePolicy {
    pub fn manage(user: &User, rule: &CategoryRule) -> Access {
        if user.id == rule.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(CategoryRule)]
pub struct CategoryRuleFactory;

impl CategoryRuleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<CategoryRule> {
        create!(CategoryRule {
            user: User::factory(),
            category: Category::factory(),
            pattern: fake.unique().word(),
            position: 0,
        })
    }
}
