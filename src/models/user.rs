use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, HasManyThrough, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Account, Category, CategoryRule, Import, Transaction};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub accounts: HasMany<Account>,
    #[has_many]
    pub categories: HasMany<Category>,
    #[has_many]
    pub category_rules: HasMany<CategoryRule>,
    #[has_many_through(User::accounts, Account::imports)]
    pub imports: HasManyThrough<Import>,
    #[has_many_through(User::accounts, Account::transactions)]
    pub transactions: HasManyThrough<Transaction>,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
