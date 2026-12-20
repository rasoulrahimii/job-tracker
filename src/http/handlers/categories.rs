use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Category;

#[laravel::input]
#[validate(anyone)]
pub struct NewCategory {
    #[validate(required, max_length(80), unique(Category::name))]
    pub name: String,
    #[validate(one_of(["indigo", "sky", "emerald", "amber", "rose", "violet", "teal", "orange", "zinc"]))]
    pub color: Option<String>,
    #[validate(max_length(500))]
    pub description: Option<String>,
}

#[laravel::input(fills = Category)]
#[validate(anyone)]
pub struct EditCategory {
    #[validate(required, max_length(80), unique(Category::name, ignore = route))]
    pub name: String,
    #[validate(required, one_of(["indigo", "sky", "emerald", "amber", "rose", "violet", "teal", "orange", "zinc"]))]
    pub color: String,
    #[validate(max_length(500))]
    pub description: Option<String>,
}

pub async fn store(Valid(input): Valid<NewCategory>) -> laravel::Result<Redirect> {
    let count = Category::query().count().await?;
    let position = i64::try_from(count).unwrap_or(0);
    let color = input
        .color
        .clone()
        .unwrap_or_else(|| Category::COLORS[position.unsigned_abs() as usize % Category::COLORS.len()].to_owned());

    let category = create!(Category {
        color,
        position,
        name: input.name,
        description: input.description
    })
    .await?;

    inertia::flash("toast", format!("Category “{}” created", category.name))?;

    Ok(Redirect::back())
}

pub async fn update(mut category: Category, Valid(input): Valid<EditCategory>) -> laravel::Result<Redirect> {
    update!(category { ..input }).await?;

    inertia::flash("toast", "Category saved")?;

    Ok(Redirect::back())
}

pub async fn destroy(category: Category) -> laravel::Result<Redirect> {
    let name = category.name.clone();

    category.delete().await?;

    inertia::flash(
        "toast",
        format!("Category “{name}” deleted. Its applications were kept."),
    )?;

    Ok(Redirect::back())
}
