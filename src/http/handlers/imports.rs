use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};

use crate::actions;
use crate::models::{Account, Import, ImportPolicy, User};
use crate::support::csv::{self, CsvFormat};

const SAMPLE_ROWS: usize = 30;
const LISTED_MOVEMENTS: usize = 10;
const LISTED_ERRORS: usize = 10;

#[laravel::input]
pub struct ImportForm {
    #[validate(required)]
    pub account_id: u64,
    #[validate(required, max_kilobytes(5120))]
    pub file: UploadedFile,
}

impl ValidatesRequest for ImportForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(rules);
        };

        Ok(rules.field(
            "account_id",
            [Rule::exists(Account::id).filter(Account::user_id.eq(user.id))],
        ))
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Importar"));

    let accounts = user.accounts().order_by(Account::name.asc()).get().await?;
    let imports = user
        .imports()
        .with(Import::account)
        .order_by(Import::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Imports/Index", props! { accounts, imports }))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<ImportForm>) -> laravel::Result<Redirect> {
    let account = user
        .accounts()
        .filter(Account::id.eq(form.account_id))
        .first_or_fail()
        .await?;

    let contents = match csv::decode(&form.file.bytes().await?) {
        Ok(contents) => contents,
        Err(message) => invalid!(file => message),
    };

    let format = csv::detect(&contents, account.csv_format.as_ref());
    let filename: String = form.file.client_name().chars().take(255).collect();
    let import = create!(Import {
        account: &account,
        filename,
        contents,
        format
    })
    .await?;

    Ok(redirect!(show, &import))
}

pub async fn show(user: Authenticated<User>, import: Import) -> laravel::Result<Response> {
    user.authorize(ImportPolicy::manage, &import).await?;

    let (Some(contents), None) = (import.contents.as_deref(), import.completed_at) else {
        return Ok(redirect!(index).into_response());
    };

    head::merge(Head::new().title("Revisar importación"));

    let account = Account::find_or_fail(import.account_id).await?;
    let rows = csv::rows(contents, import.format.delimiter);
    let columns = rows
        .iter()
        .take(SAMPLE_ROWS)
        .map(|row| row.cells.len())
        .max()
        .unwrap_or(0);
    let preview = actions::imports::preview(&import).await?;
    let repeated = user
        .imports()
        .with(Import::account)
        .filter(Import::completed_at.is_not_null())
        .filter(Import::contents.eq(contents))
        .order_by(Import::id.desc())
        .first()
        .await?;
    let dates = preview.movements.iter().map(|movement| movement.booked_on);

    Ok(inertia::render(
        "Imports/Show",
        props! {
            accountName => account.name,
            columns,
            rows => rows.iter().take(SAMPLE_ROWS).collect::<Vec<_>>(),
            missing => preview.missing,
            newCount => preview.movements.len(),
            duplicateCount => preview.duplicates,
            suspects => preview.suspects,
            repeated,
            errorCount => preview.errors.len(),
            rowErrors => preview.errors.iter().take(LISTED_ERRORS).collect::<Vec<_>>(),
            movements => preview.movements.iter().take(LISTED_MOVEMENTS).collect::<Vec<_>>(),
            from => dates.clone().min(),
            to => dates.max(),
            import,
        },
    )
    .into_response())
}

pub async fn update(mut import: Import, Valid(format): Valid<CsvFormat>) -> laravel::Result<Redirect> {
    if import.completed_at.is_none() {
        update!(import { format }).await?;
    }

    Ok(redirect!(show, &import))
}

pub async fn destroy(user: Authenticated<User>, import: Import) -> laravel::Result<Redirect> {
    user.authorize(ImportPolicy::manage, &import).await?;

    let message = if import.completed_at.is_some() {
        "Importación deshecha."
    } else {
        "Importación descartada."
    };

    import.delete().await?;

    inertia::flash("toast", message)?;

    Ok(redirect!(index))
}
