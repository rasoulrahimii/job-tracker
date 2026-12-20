use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::actions::imports::{self, Options};
use crate::models::{Category, Status};
use crate::support::spreadsheet::Table;

/// Import applications from a CSV export of a spreadsheet.
#[command("applications:import")]
pub async fn import_applications(
    /// The CSV file to import. Its first row must hold the column names.
    file: PathBuf,
    /// Put the imported applications in this category, creating it if needed.
    #[arg(long)]
    category: Option<String>,
    /// The status for rows whose status can't be told from the file.
    #[arg(long, default_value = "applied")]
    status: String,
    /// Mark applications that are still waiting after this many days as "no response".
    #[arg(long, value_name = "DAYS")]
    stale_after_days: Option<u32>,
    /// Read 3/4/2025 as 3 April rather than March 4.
    #[arg(long)]
    day_first: bool,
    /// Import rows even when the same application is already in the tracker.
    #[arg(long)]
    allow_duplicates: bool,
    /// Override how a column is imported, as "Column name=target". May be repeated.
    #[arg(long = "map", value_name = "COLUMN=TARGET")]
    maps: Vec<String>,
    /// Show how the columns would be imported without importing anything.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(default_status) = Status::from_key(&status) else {
        console.error(format!(
            "`{status}` is not a status. Use one of: {}.",
            keys(Status::ALL.map(Status::key))
        ));

        return Ok(1);
    };

    let bytes = match tokio::fs::read(&file).await {
        Ok(bytes) => bytes,
        Err(error) => {
            console.error(format!("{} can't be read: {error}", file.display()));

            return Ok(1);
        }
    };

    let table = match Table::read(&bytes) {
        Ok(table) => table,
        Err(error) => {
            console.error(error.to_string());

            return Ok(1);
        }
    };

    let mut mapping: Vec<String> = imports::guess_targets(&table.headers)
        .into_iter()
        .map(str::to_owned)
        .collect();

    for map in &maps {
        let Some((column, target)) = map.split_once('=') else {
            console.error(format!("`{map}` should look like \"Column name=target\"."));

            return Ok(1);
        };

        let Some(index) = table
            .headers
            .iter()
            .position(|header| header.eq_ignore_ascii_case(column.trim()))
        else {
            console.error(format!("The file has no column named `{}`.", column.trim()));

            return Ok(1);
        };

        if !imports::is_target(target.trim()) {
            console.error(format!(
                "`{}` is not a target. Use one of: {}.",
                target.trim(),
                keys(imports::TARGETS.map(|(key, _)| key))
            ));

            return Ok(1);
        }

        mapping[index] = target.trim().to_owned();
    }

    console.table(
        ["Column", "Imported as"],
        table
            .headers
            .iter()
            .zip(&mapping)
            .map(|(header, target)| [header, target]),
    );

    if !mapping.iter().any(|target| target == "company_name") {
        console.error("No column holds the company name. Point one at it with --map \"Column name=company_name\".");

        return Ok(1);
    }

    if dry_run {
        console.info(format!(
            "{} rows would be read. Nothing was imported.",
            table.rows.len()
        ));

        return Ok(0);
    }

    let category = match &category {
        Some(name) => Some(Category::named(name).await?),
        None => None,
    };

    let summary = imports::run(
        &table,
        &mapping,
        &Options {
            category,
            default_status,
            stale_after_days: stale_after_days.filter(|days| *days > 0),
            day_first,
            skip_duplicates: !allow_duplicates,
        },
    )
    .await?;

    console.success(format!("{}.", summary.describe()));

    Ok(0)
}

fn keys<const N: usize>(keys: [&str; N]) -> String {
    keys.join(", ")
}
