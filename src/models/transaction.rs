use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Account, Import};

#[model]
pub struct Transaction {
    pub id: u64,
    pub account_id: u64,
    pub import_id: Option<u64>,
    pub booked_on: Date,
    pub description: String,
    pub amount: Decimal,
    pub balance: Option<Decimal>,
    /// Tells apart identical movements on the same day, counting from one.
    pub occurrence: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub account: BelongsTo<Account>,
    #[belongs_to]
    pub import: BelongsTo<Option<Import>>,
}
