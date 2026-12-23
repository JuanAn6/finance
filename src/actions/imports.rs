use std::collections::HashSet;

use laravel::db;
use laravel::model::{row, update};
use laravel::numeric::Decimal;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::rules::Matcher;
use crate::models::{Account, CategorySource, Import, Transaction};
use crate::support::csv::{self, Movement, RowError, SavedFormat};
use crate::support::text::normalize;

const INSERT_ROWS: usize = 1000;
/// Banks may move a movement a few days, for example from the purchase to the charge.
const SUSPICIOUS_DAYS: i32 = 3;

#[derive(Debug, Default, Serialize)]
pub struct Preview {
    pub missing: Option<&'static str>,
    pub movements: Vec<Movement>,
    pub suspects: Vec<Suspect>,
    pub duplicates: usize,
    pub errors: Vec<RowError>,
}

/// A new movement that looks like one already saved. The user decides whether to import it.
#[derive(Debug, Serialize)]
pub struct Suspect {
    /// Its place among the movements of the file.
    pub position: usize,
    #[serde(flatten)]
    pub movement: Movement,
    pub saved_on: Date,
    pub saved_description: String,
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
    let (movements, suspects) = without_duplicates(import.account_id, movements).await?;

    Ok(Preview {
        missing,
        duplicates: total - movements.len() - suspects.len(),
        movements,
        suspects,
        errors,
    })
}

/// Saves the new movements and the suspects accepted by their position. Returns how many it saved.
pub async fn complete(import: &Import, accepted: &[usize]) -> laravel::Result<usize> {
    db::transaction(async |_| {
        // Two imports into the same account must not look for duplicates at the same time...
        let mut account = Account::query()
            .filter(Account::id.eq(import.account_id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let mut import = Import::find_or_fail(import.id).await?;

        if import.completed_at.is_some() {
            return Ok(0);
        }

        let Preview {
            mut movements,
            suspects,
            ..
        } = preview(&import).await?;

        movements.extend(
            suspects
                .into_iter()
                .filter(|suspect| accepted.contains(&suspect.position))
                .map(|suspect| suspect.movement),
        );

        if movements.is_empty() {
            return Ok(0);
        }

        let matcher = Matcher::for_user(account.user_id).await?;

        for movements in movements.chunks(INSERT_ROWS) {
            let rows = movements.iter().map(|movement| {
                let category_id = matcher.category_for(&movement.description, None);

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
                    imported_as: movement.clone(),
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
            transactions_count: i32::try_from(movements.len())?,
            completed_at: laravel::now(),
        })
        .await?;

        Ok(movements.len())
    })
    .await
}

type Key = (Date, Decimal, String, i32);

fn key(movement: &Movement) -> Key {
    (
        movement.booked_on,
        movement.amount.clone(),
        movement.description.clone(),
        movement.occurrence,
    )
}

/// Splits the movements that are not in the account yet into new ones and suspects.
async fn without_duplicates(
    account_id: u64,
    movements: Vec<Movement>,
) -> laravel::Result<(Vec<Movement>, Vec<Suspect>)> {
    let dates = movements.iter().map(|movement| movement.booked_on);
    let (Some(first), Some(last)) = (dates.clone().min(), dates.max()) else {
        return Ok((movements, Vec::new()));
    };
    let first = first.saturating_sub(SUSPICIOUS_DAYS.days());
    let last = last.saturating_add(SUSPICIOUS_DAYS.days());

    let current = Transaction::query()
        .filter(Transaction::account_id.eq(account_id))
        .filter(Transaction::booked_on.between(first, last))
        .get()
        .await?;
    let imported = Transaction::query()
        .filter(db::raw!(
            "transactions.import_id in (select id from imports where account_id = {account_id})
                and (transactions.imported_as->>'booked_on')::date between {first} and {last}"
        ))
        .get()
        .await?;

    let mut saved: HashSet<Key> = HashSet::new();
    let mut originals = Vec::new();

    for transaction in current {
        let shown = Movement {
            booked_on: transaction.booked_on,
            description: transaction.description.clone(),
            amount: transaction.amount.clone(),
            balance: None,
            occurrence: transaction.occurrence,
        };

        saved.insert(key(&shown));

        if transaction.import_id.is_none() {
            originals.push((shown, transaction));
        }
    }

    for mut transaction in imported {
        if let Some(original) = transaction.imported_as.take() {
            saved.insert(key(&original));
            originals.push((original, transaction));
        }
    }

    // A saved movement that is also in the file is not the one another line looks like...
    let in_file: HashSet<Key> = movements.iter().map(key).collect();
    originals.retain(|(original, _)| !in_file.contains(&key(original)));

    let mut new: Vec<_> = movements
        .into_iter()
        .enumerate()
        .filter(|(_, movement)| !saved.contains(&key(movement)))
        .collect();
    let mut suspects = Vec::new();

    // The same description is a better match, so it chooses first...
    for is_alike in [has_same_description, has_same_date] {
        let mut others = Vec::new();

        for (position, movement) in new {
            let alike = originals
                .iter()
                .position(|(original, _)| original.amount == movement.amount && is_alike(original, &movement));

            match alike {
                Some(index) => {
                    let (_, transaction) = originals.swap_remove(index);

                    suspects.push(Suspect {
                        position,
                        movement,
                        saved_on: transaction.booked_on,
                        saved_description: transaction.description,
                    });
                }
                None => others.push((position, movement)),
            }
        }

        new = others;
    }

    suspects.sort_by_key(|suspect| suspect.position);

    Ok((new.into_iter().map(|(_, movement)| movement).collect(), suspects))
}

fn has_same_description(saved: &Movement, movement: &Movement) -> bool {
    let hours = saved.booked_on.duration_since(movement.booked_on).as_hours().abs();

    normalize(&saved.description) == normalize(&movement.description) && hours <= i64::from(SUSPICIOUS_DAYS) * 24
}

fn has_same_date(saved: &Movement, movement: &Movement) -> bool {
    saved.booked_on == movement.booked_on
}
