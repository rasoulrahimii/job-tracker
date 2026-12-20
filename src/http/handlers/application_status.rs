use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{JobApplication, Status};

#[laravel::input]
#[validate(anyone)]
pub struct ChangeStatus {
    pub status: Status,
}

pub async fn update(job_application: JobApplication, Valid(input): Valid<ChangeStatus>) -> laravel::Result<Redirect> {
    let application = actions::applications::change_status(job_application, input.status).await?;

    inertia::flash(
        "toast",
        format!(
            "{} marked as {}",
            application.company_name,
            application.status.label().to_lowercase()
        ),
    )?;

    Ok(Redirect::back())
}
