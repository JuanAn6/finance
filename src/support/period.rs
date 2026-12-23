use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PeriodName {
    ThisMonth,
    PreviousMonth,
    LastThreeMonths,
    ThisYear,
    Custom,
}

/// The days to summarize, both included, and the earlier ones to compare them with.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Period {
    pub name: PeriodName,
    pub from: Date,
    pub to: Date,
    pub previous_from: Date,
    pub previous_to: Date,
}

impl Period {
    /// Unfinished periods end today and are compared with the same days of the earlier one.
    pub fn new(name: PeriodName, custom: Option<(Date, Date)>, today: Date) -> Self {
        let this_month = today.first_of_month();
        let to_date = |name, from: Date, months: i32| Self {
            name,
            from,
            to: today,
            previous_from: from.saturating_sub(months.months()),
            previous_to: today.saturating_sub(months.months()),
        };

        match (name, custom) {
            (PeriodName::Custom, Some((from, to))) => {
                let (from, to) = (from.min(to), from.max(to));
                let previous_to = from.saturating_sub(1.day());

                Self {
                    name,
                    from,
                    to,
                    previous_from: previous_to.saturating_sub(to.duration_since(from)),
                    previous_to,
                }
            }
            (PeriodName::PreviousMonth, _) => {
                let from = this_month.saturating_sub(1.month());

                Self {
                    name,
                    from,
                    to: from.last_of_month(),
                    previous_from: from.saturating_sub(1.month()),
                    previous_to: from.saturating_sub(1.day()),
                }
            }
            (PeriodName::LastThreeMonths, _) => to_date(name, this_month.saturating_sub(2.months()), 3),
            (PeriodName::ThisYear, _) => to_date(name, today.first_of_year(), 12),
            (PeriodName::ThisMonth | PeriodName::Custom, _) => to_date(PeriodName::ThisMonth, this_month, 1),
        }
    }
}
