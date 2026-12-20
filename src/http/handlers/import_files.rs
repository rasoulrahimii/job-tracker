use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::storage;
use serde::{Deserialize, Serialize};

use crate::support::spreadsheet::Table;

pub const SESSION_KEY: &str = "import.file";

/// An uploaded spreadsheet waiting for its columns to be mapped.
#[derive(Serialize, Deserialize, Clone)]
pub struct PendingFile {
    pub path: String,
    pub name: String,
}

impl PendingFile {
    pub async fn discard(session: &Session) -> laravel::Result<()> {
        if let Some(file) = session.pull::<PendingFile>(SESSION_KEY) {
            storage::delete(&file.path).await?;
        }

        Ok(())
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct Upload {
    #[validate(required, extensions("csv", "tsv", "txt"), max_kilobytes(8192))]
    pub file: UploadedFile,
}

pub async fn store(session: Session, Valid(input): Valid<Upload>) -> laravel::Result<Redirect> {
    if let Err(error) = Table::read(&input.file.bytes().await?) {
        laravel::validation::invalid!(file => error.to_string());
    }

    PendingFile::discard(&session).await?;

    let name: String = input.file.client_name().chars().take(120).collect();
    let path = input.file.store("imports").await?;

    session.put(SESSION_KEY, PendingFile { path, name });

    Ok(redirect!(crate::http::handlers::imports::create))
}

pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    PendingFile::discard(&session).await?;

    inertia::flash("toast", "Import cancelled")?;

    Ok(redirect!(crate::http::handlers::imports::create))
}
