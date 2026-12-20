use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Category, JobApplication, Status};

#[laravel::input]
#[validate(anyone)]
pub struct BulkChange {
    #[validate(required, max_items(1000), distinct)]
    pub ids: Vec<i64>,
    #[validate(required, one_of(["status", "category", "delete"]))]
    pub action: String,
    #[validate(required_if(action, "status"))]
    pub status: Option<Status>,
    #[validate(exists(Category::id))]
    pub category_id: Option<i64>,
}

pub async fn update(Valid(input): Valid<BulkChange>) -> laravel::Result<Redirect> {
    let selected = || JobApplication::query().filter(JobApplication::id.is_in(input.ids.clone()));

    let message = match (input.action.as_str(), input.status) {
        ("status", Some(status)) => {
            let applications = selected().get().await?;
            let count = applications.len();

            for application in applications {
                actions::applications::change_status(application, status).await?;
            }

            format!("{count} marked as {}", status.label().to_lowercase())
        }
        ("category", _) => {
            let count = update!(selected() { category_id: input.category_id }).await?;

            format!("{count} moved")
        }
        ("delete", _) => {
            let count = selected().delete().await?;

            format!("{count} deleted")
        }
        _ => laravel::abort!(422),
    };

    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}
