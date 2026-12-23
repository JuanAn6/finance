use std::collections::HashSet;

use laravel::db;
use laravel::model::{row, update};
use serde::Serialize;

use crate::actions::rules::Matcher;
use crate::models::{Account, CategorySource, Import, Transaction};
use crate::support::csv::{self, Movement, RowError, SavedFormat};

const INSERT_ROWS: usize = 1000;

#[derive(Debug, Default, Serialize)]
pub struct Preview {
    pub missing: Option<&'static str>,
    pub movements: Vec<Movement>,
    pub duplicates: usize,
    pub errors: Vec<RowError>,
}

pub async fn preview(import: &Import) -> laravel::Result<Preview> {
    let missing = csv::missing(&import.format);

    if missing.is_some() {
        return Ok(Preview {
            missing,
            ..Preview::default()
        });
    }

    let rows = csv::rows(import.contents.as_deref().unwrap_or_default(), import.format.delimiter);
    let (movements, errors) = csv::parse(&rows, &import.format);
    let total = movements.len();
    let movements = without_duplicates(import.account_id, movements).await?;

    Ok(Preview {
        missing,
        duplicates: total - movements.len(),
        movements,
        errors,
    })
}

/// Saves the new movements and forgets the file. Returns how many it saved.
pub async fn complete(import: &Import) -> laravel::Result<usize> {
    db::transaction(async |_| {
        // Two imports into the same account must not look for duplicates at the same time...
        let mut account = Account::query()
            .filter(Account::id.eq(import.account_id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let mut import = Import::find_or_fail(import.id).await?;
        let Preview { movements, .. } = preview(&import).await?;

        if movements.is_empty() {
            return Ok(0);
        }

        let matcher = Matcher::for_user(account.user_id).await?;

        for movements in movements.chunks(INSERT_ROWS) {
            let rows = movements.iter().map(|movement| {
                let category_id = matcher.category_for(&movement.description);

                row!(Transaction {
                    account_id: account.id,
                    import_id: import.id,
                    category_id,
                    category_source: category_id.map(|_| CategorySource::Rule),
                    booked_on: movement.booked_on,
                    description: &movement.description,
                    amount: &movement.amount,
                    balance: movement.balance.clone(),
                    occurrence: movement.occurrence,
                })
            });

            Transaction::insert(rows).await?;
        }

        let rows = csv::rows(import.contents.as_deref().unwrap_or_default(), import.format.delimiter);
        let csv_format = SavedFormat {
            titles: csv::titles(&rows, &import.format),
            format: import.format.clone(),
        };

        update!(account {
            csv_format: Some(csv_format)
        })
        .await?;
        update!(import {
            contents: None::<String>,
            transactions_count: i32::try_from(movements.len())?,
            completed_at: laravel::now(),
        })
        .await?;

        Ok(movements.len())
    })
    .await
}

async fn without_duplicates(account_id: u64, mut movements: Vec<Movement>) -> laravel::Result<Vec<Movement>> {
    let dates = movements.iter().map(|movement| movement.booked_on);
    let (Some(first), Some(last)) = (dates.clone().min(), dates.max()) else {
        return Ok(movements);
    };

    let saved: HashSet<_> = Transaction::query()
        .filter(Transaction::account_id.eq(account_id))
        .filter(Transaction::booked_on.between(first, last))
        .get()
        .await?
        .into_iter()
        .map(|saved| (saved.booked_on, saved.amount, saved.description, saved.occurrence))
        .collect();

    movements.retain(|movement| {
        !saved.contains(&(
            movement.booked_on,
            movement.amount.clone(),
            movement.description.clone(),
            movement.occurrence,
        ))
    });

    Ok(movements)
}
