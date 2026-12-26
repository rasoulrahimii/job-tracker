//! The job tracker's rules, free of any web framework or database, so the same code runs natively behind the
//! server and as WebAssembly in the browser.

pub mod attachments;
pub mod day;
pub mod demo;
pub mod domain;
pub mod export;
pub mod import;
pub mod insights;
pub mod spreadsheet;
pub mod tools;

pub use attachments::AttachmentKind;
pub use day::Day;
pub use domain::{EventKind, Status, WorkMode};
