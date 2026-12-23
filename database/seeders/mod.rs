use laravel::db::{self, seeder};
use laravel::model::{create, row, update};
use laravel::numeric::Decimal;
use laravel::time::ToSpan;

use crate::actions::rules;
use crate::models::{Account, Category, CategoryRule, CategorySource, Transaction, User};

const EMAIL: &str = "admin@example.com";
const MONTHS: i32 = 12;

/// Day of the month, description, amount in cents and whether it changes from month to month.
const MONTHLY: [(i32, &str, i64, bool); 23] = [
    (1, "NOMINA EMPRESA EJEMPLO SL", 215_000, false),
    (2, "RECIBO ALQUILER PISO", -85_000, false),
    (3, "TRASPASO A CUENTA DE AHORRO", -20_000, false),
    (4, "COMPRA MERCADONA CALLE MAYOR", -7_240, true),
    (5, "RECIBO ENDESA ENERGIA", -5_830, true),
    (6, "RESTAURANTE CASA PEPE", -2_750, true),
    (6, "RECIBO FIBRA Y MOVIL", -4_500, false),
    (7, "SPOTIFY", -1_199, false),
    (8, "REPSOL ESTACION DE SERVICIO", -4_860, true),
    (9, "AMAZON PEDIDO", -3_690, true),
    (10, "FARMACIA CENTRAL", -1_425, true),
    (11, "COMPRA MERCADONA CALLE MAYOR", -8_115, true),
    (12, "NETFLIX", -1_399, false),
    (13, "RESTAURANTE EL PUERTO", -3_380, true),
    (14, "CINES CENTRO", -1_980, true),
    (16, "AMAZON DEVOLUCION", 1_250, true),
    (17, "BIZUM MARTA CENA", -1_500, true),
    (18, "COMPRA MERCADONA CALLE MAYOR", -6_970, true),
    (20, "RESTAURANTE CASA PEPE", -2_410, true),
    (21, "REPSOL ESTACION DE SERVICIO", -5_120, true),
    (22, "RETIRADA CAJERO", -5_000, false),
    (25, "COMPRA MERCADONA CALLE MAYOR", -7_730, true),
    (27, "RESTAURANTE LA PLAZA", -3_140, true),
];

/// The first one wins when several match.
const RULES: [(&str, &str); 14] = [
    ("nomina", "Nómina"),
    ("traspaso", "Traspasos"),
    ("alquiler", "Vivienda"),
    ("endesa", "Suministros"),
    ("fibra y movil", "Suministros"),
    ("mercadona", "Supermercado"),
    ("restaurante", "Restaurantes"),
    ("repsol", "Transporte"),
    ("amazon", "Compras"),
    ("spotify", "Suscripciones"),
    ("netflix", "Suscripciones"),
    ("cines", "Ocio"),
    ("farmacia", "Salud"),
    ("hotel", "Viajes"),
];

const LIMITS: [(&str, i64); 6] = [
    ("Supermercado", 320),
    ("Restaurantes", 90),
    ("Transporte", 120),
    ("Compras", 100),
    ("Ocio", 40),
    ("Suscripciones", 30),
];

/// A demo user with a year of movements until today. Does nothing if the user already exists.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if User::query().filter(User::email.eq(EMAIL)).exists().await? {
        return Ok(());
    }

    db::transaction(async |_| {
        let user = create!(User {
            name: "Admin",
            email: EMAIL,
            password: "password"
        })
        .await?;
        let checking = create!(Account {
            user: &user,
            name: "Cuenta corriente",
            bank: "Openbank"
        })
        .await?;
        let savings = create!(Account {
            user: &user,
            name: "Ahorro",
            bank: "Openbank"
        })
        .await?;

        Category::create_initial(&user).await?;

        for (name, limit) in LIMITS {
            let mut category = find_category(&user, name).await?;

            update!(category {
                monthly_limit: Some(Decimal::from(limit))
            })
            .await?;
        }

        for (position, (pattern, name)) in (0..).zip(RULES) {
            let category = find_category(&user, name).await?;

            create!(CategoryRule {
                user: &user,
                category: &category,
                pattern,
                position
            })
            .await?;
        }

        add_movements(&checking, &savings).await?;
        rules::apply(&user).await?;

        let leisure = find_category(&user, "Ocio").await?;

        create!(Transaction {
            account: &checking,
            category: &leisure,
            category_source: CategorySource::Manual,
            booked_on: laravel::time::today().first_of_month(),
            description: "LIBRERIA CERVANTES",
            amount: cents(-2_450),
            occurrence: 1,
            notes: "Regalo de cumpleaños",
        })
        .await?;

        Ok(())
    })
    .await
}

async fn find_category(user: &User, name: &str) -> laravel::Result<Category> {
    user.categories().filter(Category::name.eq(name)).first_or_fail().await
}

async fn add_movements(checking: &Account, savings: &Account) -> laravel::Result<()> {
    let today = laravel::time::today();
    let mut movements = Vec::new();

    for month in 0..MONTHS {
        let first_day = today.first_of_month().saturating_sub(month.months());

        for (day, description, amount, varies) in MONTHLY {
            let percentage = if varies {
                84 + i64::from((month * 7 + day * 3) % 5) * 8
            } else {
                100
            };

            movements.push((
                checking.id,
                first_day.saturating_add((day - 1).days()),
                description,
                amount * percentage / 100,
            ));
        }

        movements.push((
            savings.id,
            first_day.saturating_add(2.days()),
            "TRASPASO DESDE CUENTA CORRIENTE",
            20_000,
        ));

        if first_day.month() == 8 {
            movements.push((checking.id, first_day.saturating_add(9.days()), "HOTEL PLAYA", -42_000));
        }
    }

    let rows = movements
        .into_iter()
        .filter(|(_, booked_on, ..)| *booked_on <= today)
        .map(|(account_id, booked_on, description, amount)| {
            row!(Transaction {
                account_id,
                booked_on,
                description,
                amount: cents(amount),
                occurrence: 1
            })
        });

    Transaction::insert(rows).await?;

    Ok(())
}

fn cents(amount: i64) -> Decimal {
    Decimal::from(amount) / Decimal::from(100)
}
