//! Reading spreadsheet exports (CSV) and normalizing their loosely formatted cells.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("the file is not valid UTF-8 text; export the sheet as CSV (UTF-8)")]
    Encoding,
    #[error("the file could not be read as CSV: {0}")]
    Csv(#[from] csv::Error),
    #[error("the file has no header row")]
    Empty,
}

impl Table {
    pub fn read(bytes: &[u8]) -> Result<Self, ReadError> {
        let text = std::str::from_utf8(bytes).map_err(|_| ReadError::Encoding)?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let delimiter = sniff_delimiter(text);

        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .delimiter(delimiter)
            .from_reader(text.as_bytes());

        let mut records = Vec::new();

        for record in reader.records() {
            let cells: Vec<String> = record?.iter().map(|cell| cell.trim().to_owned()).collect();

            if cells.iter().any(|cell| !cell.is_empty()) {
                records.push(cells);
            }
        }

        if records.is_empty() {
            return Err(ReadError::Empty);
        }

        let headers = records.remove(0);
        let width = headers.len();

        for row in &mut records {
            row.resize(width.max(row.len()), String::new());
        }

        Ok(Self { headers, rows: records })
    }
}

fn sniff_delimiter(text: &str) -> u8 {
    let header = text.lines().next().unwrap_or_default();
    let count = |delimiter: char| header.matches(delimiter).count();

    if count('\t') > count(',') && count('\t') >= count(';') {
        b'\t'
    } else if count(';') > count(',') {
        b';'
    } else {
        b','
    }
}

/// Cells such as `-` or `n/a` that people type to mean "nothing here".
pub fn clean(cell: &str) -> Option<&str> {
    let cell = cell.trim();

    match cell.to_ascii_lowercase().as_str() {
        "" | "-" | "--" | "—" | "–" | "n/a" | "na" | "none" | "null" => None,
        _ => Some(cell),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Day {
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };

        ((1900..=2200).contains(&year) && (1..=days).contains(&day)).then_some(Self { year, month, day })
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Every date found in a cell, in order. Cells often hold one date per line.
pub fn dates(cell: &str, day_first: bool) -> Vec<Day> {
    cell.lines()
        .filter_map(|line| find_date(line, day_first, None))
        .collect()
}

/// The first date mentioned in free text. A month and day without a year (`Rejected on Oct 12`) resolves to
/// the first such day on or after `after`.
pub fn find_date(text: &str, day_first: bool, after: Option<Day>) -> Option<Day> {
    let tokens = tokenize(text);

    for (index, token) in tokens.iter().enumerate() {
        let next = |offset: usize| tokens.get(index + offset);

        match token {
            Token::Number(year, 4) => {
                if let (
                    Some(Token::Separator(a)),
                    Some(Token::Number(month, _)),
                    Some(Token::Separator(b)),
                    Some(Token::Number(day, _)),
                ) = (next(1), next(2), next(3), next(4))
                    && a == b
                    && let Some(date) = day_of(*year, *month, *day)
                {
                    return Some(date);
                }
            }
            Token::Number(first, 1 | 2) => {
                if let (
                    Some(Token::Separator(a)),
                    Some(Token::Number(second, 1 | 2)),
                    Some(Token::Separator(b)),
                    Some(Token::Number(year, 4)),
                ) = (next(1), next(2), next(3), next(4))
                    && a == b
                {
                    let (month, day) = if day_first {
                        (*second, *first)
                    } else {
                        (*first, *second)
                    };

                    if let Some(date) = day_of(*year, month, day).or_else(|| day_of(*year, day, month)) {
                        return Some(date);
                    }
                }

                if let Some(Token::Month(month)) = next(1) {
                    match next(2) {
                        Some(Token::Number(year, 4)) => {
                            if let Some(date) = day_of(*year, u32::from(*month), *first) {
                                return Some(date);
                            }
                        }
                        _ => {
                            if let Some(date) = without_year(*month, *first, after) {
                                return Some(date);
                            }
                        }
                    }
                }
            }
            Token::Month(month) => {
                if let Some(Token::Number(day, 1 | 2)) = next(1) {
                    match next(2) {
                        Some(Token::Number(year, 4)) => {
                            if let Some(date) = day_of(*year, u32::from(*month), *day) {
                                return Some(date);
                            }
                        }
                        _ => {
                            if let Some(date) = without_year(*month, *day, after) {
                                return Some(date);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    None
}

fn day_of(year: u32, month: u32, day: u32) -> Option<Day> {
    Day::new(
        i32::try_from(year).ok()?,
        u8::try_from(month).ok()?,
        u8::try_from(day).ok()?,
    )
}

fn without_year(month: u8, day: u32, after: Option<Day>) -> Option<Day> {
    let after = after?;
    let day = u8::try_from(day).ok()?;
    let same_year = Day::new(after.year, month, day)?;

    if same_year >= after {
        Some(same_year)
    } else {
        Day::new(after.year + 1, month, day)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Token {
    Number(u32, usize),
    Month(u8),
    Separator(char),
    Word,
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();

    while let Some(&char) = chars.peek() {
        if char.is_ascii_digit() {
            let mut digits = String::new();

            while let Some(&digit) = chars.peek().filter(|char| char.is_ascii_digit()) {
                digits.push(digit);
                chars.next();
            }

            match digits.parse() {
                Ok(number) if digits.len() <= 4 => tokens.push(Token::Number(number, digits.len())),
                _ => tokens.push(Token::Word),
            }
        } else if char.is_alphabetic() {
            let mut word = String::new();

            while let Some(&letter) = chars.peek().filter(|char| char.is_alphabetic()) {
                word.push(letter);
                chars.next();
            }

            // Ordinal suffixes ("12th") and filler words ("of") never separate a day from its month...
            if matches!(word.to_ascii_lowercase().as_str(), "st" | "nd" | "rd" | "th" | "of") {
                continue;
            }

            tokens.push(month(&word).map_or(Token::Word, Token::Month));
        } else {
            if matches!(char, '/' | '-' | '.') {
                tokens.push(Token::Separator(char));
            }

            chars.next();
        }
    }

    tokens
}

fn month(word: &str) -> Option<u8> {
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];

    let word = word.to_ascii_lowercase();

    if word.len() < 3 {
        return None;
    }

    MONTHS
        .iter()
        .position(|name| {
            *name == word || (word.len() == 3 && name.starts_with(&word)) || (word == "sept" && *name == "september")
        })
        .and_then(|index| u8::try_from(index + 1).ok())
}

/// `remote`, `hybrid` or `onsite`, whichever the cell mentions first.
pub fn work_mode(cell: &str) -> Option<&'static str> {
    let cell = cell.to_lowercase();

    [
        ("remote", "remote"),
        ("hybrid", "hybrid"),
        ("on-site", "onsite"),
        ("onsite", "onsite"),
        ("on site", "onsite"),
        ("in office", "onsite"),
        ("in-office", "onsite"),
    ]
    .into_iter()
    .filter_map(|(needle, mode)| cell.find(needle).map(|position| (position, mode)))
    .min_by_key(|(position, _)| *position)
    .map(|(_, mode)| mode)
}

/// True when a cell says nothing more than its work mode (`Remote`, `Fully remote`, `On-site`).
pub fn is_plain_work_mode(cell: &str) -> bool {
    matches!(
        cell.trim().to_lowercase().as_str(),
        "remote" | "fully remote" | "full remote" | "100% remote" | "hybrid" | "on-site" | "onsite" | "on site"
    )
}

/// Guess how an application ended from a free-text result or outcome note.
pub fn outcome_status(text: &str) -> Option<&'static str> {
    const REJECTED: [&str; 16] = [
        "reject",
        "unfortunately",
        "regret",
        "other candidates",
        "another candidate",
        "not be moving forward",
        "not moving forward",
        "not be proceeding",
        "not proceeding",
        "not to move forward",
        "not to proceed",
        "move forward with other",
        "not selected",
        "not been selected",
        "unsuccessful",
        "position has been filled",
    ];
    const WITHDRAWN: [&str; 5] = [
        "i declined",
        "declined their offer",
        "i withdrew",
        "withdrew my",
        "withdrawn",
    ];
    const ACCEPTED: [&str; 4] = [
        "accepted the offer",
        "accepted their offer",
        "i accepted",
        "signed the contract",
    ];

    let text = text.to_lowercase();
    let mentions = |needles: &[&str]| needles.iter().any(|needle| text.contains(needle));

    if mentions(&WITHDRAWN) {
        Some("withdrawn")
    } else if mentions(&REJECTED) {
        Some("rejected")
    } else if mentions(&ACCEPTED) {
        Some("accepted")
    } else {
        None
    }
}

/// Map a status cell such as `Interview` or `Ghosted` onto one of the tracker's statuses.
pub fn status(cell: &str) -> Option<&'static str> {
    let cell = cell.trim().to_lowercase();

    [
        ("no response", "no_response"),
        ("no reply", "no_response"),
        ("ghost", "no_response"),
        ("reject", "rejected"),
        ("declin", "withdrawn"),
        ("withdr", "withdrawn"),
        ("accept", "accepted"),
        ("hired", "accepted"),
        ("offer", "offer"),
        ("interview", "interviewing"),
        ("assess", "assessment"),
        ("assignment", "assessment"),
        ("test", "assessment"),
        ("screen", "screening"),
        ("phone", "screening"),
        ("applied", "applied"),
        ("sent", "applied"),
        ("saved", "saved"),
        ("wishlist", "saved"),
        ("to apply", "saved"),
    ]
    .into_iter()
    .find(|(needle, _)| cell.contains(needle))
    .map(|(_, status)| status)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u8, day: u8) -> Day {
        Day::new(year, month, day).unwrap()
    }

    #[test]
    fn reads_csv_with_multiline_cells_and_skips_blank_rows() {
        let table = Table::read("\u{feff}Company,Notes\nAcme,\"line one\nline two\"\n,\nGlobex\n".as_bytes()).unwrap();

        assert_eq!(table.headers, ["Company", "Notes"]);
        assert_eq!(
            table.rows,
            [
                vec!["Acme".to_owned(), "line one\nline two".to_owned()],
                vec!["Globex".to_owned(), String::new()]
            ]
        );
    }

    #[test]
    fn reads_semicolon_and_tab_separated_files() {
        assert_eq!(
            Table::read(b"Company;Role\nAcme;Engineer\n").unwrap().rows,
            [["Acme", "Engineer"]]
        );
        assert_eq!(
            Table::read(b"Company\tRole\nAcme\tEngineer\n").unwrap().rows,
            [["Acme", "Engineer"]]
        );
    }

    #[test]
    fn placeholder_cells_are_empty() {
        assert_eq!(clean(" - "), None);
        assert_eq!(clean("N/A"), None);
        assert_eq!(clean(" Lisbon "), Some("Lisbon"));
    }

    #[test]
    fn parses_the_date_formats_people_type() {
        for text in [
            "Apr 11, 2024",
            "April 11 2024",
            "Apr 11,2024",
            "11 Apr 2024",
            "2024-04-11",
            "2024/04/11",
            "4/11/2024",
            "11th of April 2024",
        ] {
            assert_eq!(find_date(text, false, None), Some(day(2024, 4, 11)), "{text}");
        }

        assert_eq!(find_date("11/4/2024", true, None), Some(day(2024, 4, 11)));
        assert_eq!(find_date("27/5/2024", false, None), Some(day(2024, 5, 27)));
        assert_eq!(find_date("8+ years of experience", false, None), None);
    }

    #[test]
    fn finds_every_date_in_a_multiline_cell() {
        assert_eq!(
            dates("5/27/2024\nJul 15 2024\nsoon", false),
            [day(2024, 5, 27), day(2024, 7, 15)]
        );
    }

    #[test]
    fn dates_without_a_year_follow_the_reference_day() {
        let applied = day(2026, 12, 20);

        assert_eq!(
            find_date(
                "Rejected on Oct 12 (12 days after applying)",
                false,
                Some(day(2026, 9, 30))
            ),
            Some(day(2026, 10, 12))
        );
        assert_eq!(
            find_date("Rejected on Jan 4", false, Some(applied)),
            Some(day(2027, 1, 4))
        );
        assert_eq!(find_date("Rejected on Jan 4", false, None), None);
    }

    #[test]
    fn work_mode_is_the_first_one_mentioned() {
        assert_eq!(work_mode("Fully Remote"), Some("remote"));
        assert_eq!(work_mode("Hybrid-Remote"), Some("hybrid"));
        assert_eq!(work_mode("On-site"), Some("onsite"));
        assert_eq!(work_mode("Lisbon"), None);
        assert!(is_plain_work_mode("Fully Remote"));
        assert!(!is_plain_work_mode("Remote - European Region"));
    }

    #[test]
    fn outcomes_are_inferred_from_free_text() {
        assert_eq!(outcome_status("Rejected on Aug 26, 2024"), Some("rejected"));
        assert_eq!(
            outcome_status("We decided to move forward with other candidates"),
            Some("rejected")
        );
        assert_eq!(
            outcome_status("I declined their offer as I was accepted elsewhere."),
            Some("withdrawn")
        );
        assert_eq!(outcome_status("Accepted the offer: Jan 13"), Some("accepted"));
        assert_eq!(outcome_status("They will get back to me"), None);
    }

    #[test]
    fn status_cells_map_to_tracker_statuses() {
        assert_eq!(status("Interview scheduled"), Some("interviewing"));
        assert_eq!(status("Ghosted"), Some("no_response"));
        assert_eq!(status("Offer declined"), Some("withdrawn"));
        assert_eq!(status("???"), None);
    }
}
