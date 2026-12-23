use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Account, Transaction, User};
use crate::support::csv::CsvFormat;

#[model]
pub struct Import {
    pub id: u64,
    pub account_id: u64,
    pub filename: String,
    /// The uploaded file, kept to recognize it if it is uploaded again.
    #[serde(skip)]
    pub contents: Option<String>,
    pub format: CsvFormat,
    #[default]
    pub transactions_count: i32,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub account: BelongsTo<Account>,
    #[has_many]
    pub transactions: HasMany<Transaction>,
}

pub struct ImportPolicy;

#[policy]
impl ImportPolicy {
    pub async fn manage(user: &User, import: &Import) -> laravel::Result<Access> {
        if user
            .accounts()
            .filter(Account::id.eq(import.account_id))
            .exists()
            .await?
        {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }
}
