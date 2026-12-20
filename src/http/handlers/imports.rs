use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use serde::Serialize;

use crate::actions::imports::{self, Options, TARGETS};
use crate::http::handlers::applications;
use crate::http::handlers::import_files::{PendingFile, SESSION_KEY};
use crate::models::{Category, Status};
use crate::support::spreadsheet::{self, Table};

const SAMPLE_ROWS: usize = 3;
const SAMPLE_LENGTH: usize = 90;

#[derive(Serialize)]
struct Preview {
    name: String,
    rows: usize,
    columns: Vec<Column>,
}

#[derive(Serialize)]
struct Column {
    header: String,
    guess: &'static str,
    samples: Vec<String>,
}

#[derive(Serialize)]
struct Target {
    key: &'static str,
    label: &'static str,
}

pub async fn create(session: Session) -> laravel::Result<Page> {
    let categories = Category::ordered().await?;
    let targets: Vec<Target> = TARGETS.iter().map(|(key, label)| Target { key, label }).collect();

    let file = pending(&session).await?.map(|(file, table)| preview(file, &table));

    head::merge(Head::new().title("Import"));

    Ok(inertia::render("Import", props! { file, targets, categories }))
}

#[laravel::input]
#[validate(anyone)]
pub struct RunImport {
    #[validate(required, max_items(200), each(max_length(40)))]
    pub mapping: Vec<String>,
    #[validate(exists(Category::id))]
    pub category_id: Option<i64>,
    #[validate(max_length(80))]
    pub new_category: Option<String>,
    pub default_status: Status,
    #[validate(max_value(3650))]
    pub stale_after_days: Option<u32>,
    #[serde(default)]
    pub day_first: bool,
    #[serde(default)]
    pub skip_duplicates: bool,
}

pub async fn store(session: Session, Valid(input): Valid<RunImport>) -> laravel::Result<Redirect> {
    let Some((_, table)) = pending(&session).await? else {
        laravel::validation::invalid!(mapping => "The uploaded file is no longer available. Upload it again.");
    };

    if input.mapping.len() != table.headers.len() || !input.mapping.iter().all(|target| imports::is_target(target)) {
        laravel::validation::invalid!(mapping => "The column mapping doesn't match the uploaded file.");
    }

    if !input.mapping.iter().any(|target| target == "company_name") {
        laravel::validation::invalid!(mapping => "Choose which column holds the company name.");
    }

    let category = match (&input.new_category, input.category_id) {
        (Some(name), _) => Some(Category::named(name).await?),
        (None, Some(id)) => Category::find(id).await?,
        (None, None) => None,
    };

    let summary = imports::run(
        &table,
        &input.mapping,
        &Options {
            category,
            default_status: input.default_status,
            stale_after_days: input.stale_after_days.filter(|days| *days > 0),
            day_first: input.day_first,
            skip_duplicates: input.skip_duplicates,
        },
    )
    .await?;

    PendingFile::discard(&session).await?;

    inertia::flash("toast", summary.describe())?;

    Ok(redirect!(applications::index))
}

async fn pending(session: &Session) -> laravel::Result<Option<(PendingFile, Table)>> {
    let Some(file) = session.get::<PendingFile>(SESSION_KEY) else {
        return Ok(None);
    };

    if !storage::exists(&file.path).await? {
        session.forget(SESSION_KEY);

        return Ok(None);
    }

    match Table::read(&storage::get(&file.path).await?) {
        Ok(table) => Ok(Some((file, table))),
        Err(_) => {
            PendingFile::discard(session).await?;

            Ok(None)
        }
    }
}

fn preview(file: PendingFile, table: &Table) -> Preview {
    let guesses = imports::guess_targets(&table.headers);

    let columns = table
        .headers
        .iter()
        .enumerate()
        .map(|(index, header)| Column {
            header: header.clone(),
            guess: guesses[index],
            samples: table
                .rows
                .iter()
                .filter_map(|row| row.get(index))
                .filter_map(|cell| spreadsheet::clean(cell))
                .take(SAMPLE_ROWS)
                .map(excerpt)
                .collect(),
        })
        .collect();

    Preview {
        name: file.name,
        rows: table.rows.len(),
        columns,
    }
}

fn excerpt(cell: &str) -> String {
    let flat = cell.split_whitespace().collect::<Vec<_>>().join(" ");

    if flat.chars().count() <= SAMPLE_LENGTH {
        return flat;
    }

    let mut short: String = flat.chars().take(SAMPLE_LENGTH).collect();
    short.push('…');
    short
}
