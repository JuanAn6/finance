use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Account, Category, Import, User};
use crate::support::csv::Movement;

/// Who chose the category. Rules never change one chosen by hand.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CategorySource {
    Manual,
    Rule,
}

#[model]
pub struct Transaction {
    pub id: u64,
    pub account_id: u64,
    pub import_id: Option<u64>,
    pub category_id: Option<u64>,
    pub category_source: Option<CategorySource>,
    pub booked_on: Date,
    pub description: String,
    pub amount: Decimal,
    pub balance: Option<Decimal>,
    /// Tells apart identical movements on the same day, counting from one.
    pub occurrence: i32,
    pub notes: Option<String>,
    /// As the bank's file had it, which is what detects duplicates. Editing the movement never changes it.
    pub imported_as: Option<Movement>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub account: BelongsTo<Account>,
    #[belongs_to]
    pub import: BelongsTo<Option<Import>>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
}

pub struct TransactionPolicy;

#[policy]
impl TransactionPolicy {
    pub async fn manage(user: &User, transaction: &Transaction) -> laravel::Result<Access> {
        if user
            .accounts()
            .filter(Account::id.eq(transaction.account_id))
            .exists()
            .await?
        {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }
}

#[factory(Transaction)]
pub struct TransactionFactory;

impl TransactionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Transaction> {
        create!(Transaction {
            account: Account::factory(),
            booked_on: laravel::time::today(),
            description: fake.sentence(),
            amount: Decimal::from(-10),
            occurrence: 1,
        })
    }
}
