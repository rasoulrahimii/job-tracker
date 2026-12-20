use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;

use crate::models::{Category, JobApplication};

/// Small in-place edits from the list and detail pages: only the fields that are sent change.
#[laravel::input(fills = JobApplication)]
#[validate(anyone)]
pub struct EditDetails {
    pub starred: Sometimes<bool>,
    #[validate(exists(Category::id))]
    pub category_id: Sometimes<Option<i64>>,
    pub follow_up_on: Sometimes<Option<Date>>,
    #[validate(max_length(200000))]
    pub notes: Sometimes<Option<String>>,
    #[validate(max_length(200000))]
    pub cover_letter: Sometimes<Option<String>>,
    #[validate(max_length(200000))]
    pub job_description: Sometimes<Option<String>>,
}

pub async fn update(
    mut job_application: JobApplication,
    Valid(input): Valid<EditDetails>,
) -> laravel::Result<Redirect> {
    update!(job_application { ..input }).await?;

    Ok(Redirect::back())
}
