use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Account {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub bank: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct AccountPolicy;

#[policy]
impl AccountPolicy {
    pub fn manage(user: &User, account: &Account) -> Access {
        if user.id == account.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Account)]
pub struct AccountFactory;

impl AccountFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Account> {
        create!(Account {
            user: User::factory(),
            name: fake.unique().word(),
            bank: "Openbank"
        })
    }
}
