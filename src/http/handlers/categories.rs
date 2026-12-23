use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::models::{Category, CategoryKind, CategoryPolicy, User};

#[laravel::input(fills = Category)]
pub struct CategoryForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required)]
    pub kind: CategoryKind,
    #[validate(required, hex_color, max_length(7))]
    pub color: String,
    #[validate(decimal(0, 2), min_value(1), max_value(999999999))]
    pub monthly_limit: Option<Decimal>,
}

impl ValidatesRequest for CategoryForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };

        if request.route("category").is_some() {
            user.authorize(CategoryPolicy::manage, &request.bound::<Category>().await?)
                .await?;
        }

        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(rules);
        };

        let category_id = request.route("category").and_then(|id| id.parse::<u64>().ok());

        Ok(rules.field(
            "name",
            [Rule::unique(Category::name)
                .filter(Category::user_id.eq(user.id))
                .ignore(category_id)],
        ))
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Categorías"));

    let categories = user.categories().order_by(Category::name.asc()).get().await?;

    Ok(inertia::render("Categories/Index", props! { categories }))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<CategoryForm>) -> laravel::Result<Redirect> {
    create!(Category { user: &*user, ..form }).await?;

    inertia::flash("toast", "Categoría creada.")?;

    Ok(redirect!(index))
}

pub async fn update(mut category: Category, Valid(form): Valid<CategoryForm>) -> laravel::Result<Redirect> {
    update!(category { ..form }).await?;

    inertia::flash("toast", "Categoría guardada.")?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::manage, &category).await?;

    category.delete().await?;

    inertia::flash("toast", "Categoría borrada.")?;

    Ok(redirect!(index))
}
