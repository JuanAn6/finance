use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CategoryKind {
    Expense,
    Income,
    Transfer,
}

#[model]
pub struct Category {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub kind: CategoryKind,
    pub color: String,
    pub monthly_limit: Option<Decimal>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Category {
    const INITIAL: [(&str, CategoryKind, &str); 15] = [
        ("Vivienda", CategoryKind::Expense, "#4f46e5"),
        ("Suministros", CategoryKind::Expense, "#0891b2"),
        ("Supermercado", CategoryKind::Expense, "#16a34a"),
        ("Restaurantes", CategoryKind::Expense, "#ea580c"),
        ("Transporte", CategoryKind::Expense, "#2563eb"),
        ("Compras", CategoryKind::Expense, "#db2777"),
        ("Ocio", CategoryKind::Expense, "#9333ea"),
        ("Suscripciones", CategoryKind::Expense, "#c026d3"),
        ("Salud", CategoryKind::Expense, "#dc2626"),
        ("Viajes", CategoryKind::Expense, "#0d9488"),
        ("Seguros e impuestos", CategoryKind::Expense, "#a16207"),
        ("Otros gastos", CategoryKind::Expense, "#64748b"),
        ("Nómina", CategoryKind::Income, "#15803d"),
        ("Otros ingresos", CategoryKind::Income, "#65a30d"),
        ("Traspasos", CategoryKind::Transfer, "#475569"),
    ];

    pub async fn create_initial(user: &User) -> laravel::Result<()> {
        user.categories()
            .create_many(Self::INITIAL.map(|(name, kind, color)| Self::create().name(name).kind(kind).color(color)))
            .await?;

        Ok(())
    }
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn manage(user: &User, category: &Category) -> Access {
        if user.id == category.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            user: User::factory(),
            name: fake.unique().word(),
            kind: CategoryKind::Expense,
            color: "#2563eb",
        })
    }
}
