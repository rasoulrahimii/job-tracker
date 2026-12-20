//! Reading what the page sends: query strings and form data.

use std::collections::BTreeMap;

use job_tracker_core::Day;
use serde_json::Value;

/// A URL split into its path segments and query parameters.
#[derive(Debug, Default, Clone)]
pub struct Url {
    pub path: String,
    pub query: Vec<(String, String)>,
}

impl Url {
    pub fn parse(url: &str) -> Self {
        let url = url.split('#').next().unwrap_or_default();
        let (path, query) = url.split_once('?').unwrap_or((url, ""));

        Self {
            path: format!("/{}", path.trim_matches('/')),
            query: query
                .split('&')
                .filter(|pair| !pair.is_empty())
                .map(|pair| {
                    let (key, value) = pair.split_once('=').unwrap_or((pair, ""));

                    (decode(key), decode(value))
                })
                .collect(),
        }
    }

    pub fn segments(&self) -> Vec<&str> {
        self.path.split('/').filter(|segment| !segment.is_empty()).collect()
    }

    /// A query parameter, trimmed. Blank values count as absent.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.trim())
            .filter(|value| !value.is_empty())
    }

    /// The same URL with one query parameter changed or removed.
    pub fn with(&self, key: &str, value: Option<String>) -> String {
        let mut query: Vec<(String, String)> = self.query.iter().filter(|(name, _)| name != key).cloned().collect();

        if let Some(value) = value {
            query.push((key.to_owned(), value));
        }

        if query.is_empty() {
            return self.path.clone();
        }

        let pairs: Vec<String> = query
            .iter()
            .map(|(name, value)| format!("{}={}", encode(name), encode(value)))
            .collect();

        format!("{}?{}", self.path, pairs.join("&"))
    }
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b'+' => decoded.push(b' '),
            b'%' => {
                let byte = text
                    .get(index + 1..index + 3)
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok());

                match byte {
                    Some(byte) => {
                        decoded.push(byte);
                        index += 2;
                    }
                    None => decoded.push(b'%'),
                }
            }
            byte => decoded.push(byte),
        }

        index += 1;
    }

    String::from_utf8_lossy(&decoded).into_owned()
}

fn encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());

    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => encoded.push(char::from(byte)),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }

    encoded
}

/// Messages for fields that could not be accepted, keyed by field name.
pub type Errors = BTreeMap<String, String>;

/// Form data, with the same leniency the server applies: text is trimmed, blank means absent, and numbers
/// may arrive as text.
pub struct Input<'a> {
    data: &'a Value,
    pub errors: Errors,
}

impl<'a> Input<'a> {
    pub fn new(data: &'a Value) -> Self {
        Self {
            data,
            errors: Errors::new(),
        }
    }

    /// Whether the field was sent at all, even if empty. Partial updates only touch fields that were sent.
    pub fn has(&self, key: &str) -> bool {
        self.data.get(key).is_some()
    }

    pub fn value(&self, key: &str) -> Option<&'a Value> {
        self.data.get(key)
    }

    pub fn text(&self, key: &str) -> Option<String> {
        let text = match self.data.get(key)? {
            Value::String(text) => text.trim().to_owned(),
            Value::Number(number) => number.to_string(),
            Value::Bool(flag) => flag.to_string(),
            _ => return None,
        };

        (!text.is_empty()).then_some(text)
    }

    /// Optional text no longer than `max` characters.
    pub fn limited(&mut self, key: &str, label: &str, max: usize) -> Option<String> {
        let text = self.text(key)?;

        if text.chars().count() > max {
            self.reject(
                key,
                format!("The {label} field must not be longer than {max} characters."),
            );
        }

        Some(text)
    }

    pub fn required(&mut self, key: &str, label: &str, max: usize) -> String {
        match self.limited(key, label, max) {
            Some(text) => text,
            None => {
                self.reject(key, format!("The {label} field is required."));

                String::new()
            }
        }
    }

    pub fn day(&mut self, key: &str, label: &str) -> Option<Day> {
        let text = self.text(key)?;
        let day = Day::parse(&text);

        if day.is_none() {
            self.reject(key, format!("The {label} field must be a valid date."));
        }

        day
    }

    pub fn id(&self, key: &str) -> Option<i64> {
        match self.data.get(key)? {
            Value::Number(number) => number.as_i64(),
            Value::String(text) => text.trim().parse().ok(),
            _ => None,
        }
    }

    pub fn flag(&self, key: &str) -> bool {
        match self.data.get(key) {
            Some(Value::Bool(flag)) => *flag,
            Some(Value::String(text)) => matches!(text.as_str(), "true" | "1" | "on" | "yes"),
            Some(Value::Number(number)) => number.as_i64() == Some(1),
            _ => false,
        }
    }

    /// One of a fixed set of choices, read with `parse`.
    pub fn choice<T>(&mut self, key: &str, label: &str, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
        let text = self.text(key)?;
        let choice = parse(&text);

        if choice.is_none() {
            self.reject(key, format!("The selected {label} is invalid."));
        }

        choice
    }

    pub fn reject(&mut self, key: &str, message: impl Into<String>) {
        self.errors.entry(key.to_owned()).or_insert_with(|| message.into());
    }

    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn urls_split_into_path_and_decoded_query() {
        let url = Url::parse("/applications/12/?q=rate+limiter&category=3&empty=&name=Caf%C3%A9#top");

        assert_eq!(url.segments(), ["applications", "12"]);
        assert_eq!(url.get("q"), Some("rate limiter"));
        assert_eq!(url.get("name"), Some("Café"));
        assert_eq!(url.get("empty"), None);
        assert_eq!(Url::parse("/").segments(), Vec::<&str>::new());
    }

    #[test]
    fn a_query_parameter_can_be_swapped() {
        let url = Url::parse("/?q=a b&page=2");

        assert_eq!(url.with("page", Some("3".into())), "/?q=a%20b&page=3");
        assert_eq!(Url::parse("/?page=2").with("page", None), "/");
    }

    #[test]
    fn form_data_is_read_leniently() {
        let data = json!({ "name": "  Acme  ", "blank": "   ", "id": "7", "on": "2026-03-04", "starred": true });
        let mut input = Input::new(&data);

        assert_eq!(input.text("name").as_deref(), Some("Acme"));
        assert_eq!(input.text("blank"), None);
        assert!(input.has("blank"));
        assert!(!input.has("missing"));
        assert_eq!(input.id("id"), Some(7));
        assert_eq!(input.day("on", "date"), Day::new(2026, 3, 4));
        assert!(input.flag("starred"));
        assert_eq!(input.required("blank", "company name", 10), "");
        assert_eq!(input.errors["blank"], "The company name field is required.");
    }
}
