//! Typed access to the keys of a parsed mapping.
//!
//! The front matter of a scene (YAML) and the manifest (TOML) both parse into
//! a list of keys and [`Value`]s. A reader takes the keys that it knows. What
//! is left is the unknown data that the format keeps (spec section 1.6).

use crate::model::{Unknown, Value};
use crate::types::{Date, Id, Timestamp};

/// A key that has the wrong type or a wrong value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FieldError(pub String);

impl FieldError {
    fn wrong(key: &str, expected: &str) -> Self {
        Self(format!("the key `{key}` must be {expected}"))
    }
}

pub(crate) type FieldResult<T> = Result<T, FieldError>;

/// The keys of one mapping, in their original order.
pub(crate) struct Fields {
    items: Vec<(String, Value)>,
}

impl Fields {
    pub(crate) fn new(items: Vec<(String, Value)>) -> Self {
        Self { items }
    }

    pub(crate) fn take(&mut self, key: &str) -> Option<Value> {
        let index = self.items.iter().position(|(name, _)| name == key)?;
        Some(self.items.remove(index).1)
    }

    pub(crate) fn string(&mut self, key: &str) -> FieldResult<Option<String>> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::Text(text)) => Ok(Some(text)),
            Some(_) => Err(FieldError::wrong(key, "a string")),
        }
    }

    pub(crate) fn required_string(&mut self, key: &str) -> FieldResult<String> {
        self.string(key)?
            .ok_or_else(|| FieldError(format!("the key `{key}` is missing")))
    }

    pub(crate) fn id(&mut self, key: &str) -> FieldResult<Id> {
        let text = self.required_string(key)?;
        Id::parse(&text).map_err(|_| FieldError::wrong(key, "a ULID"))
    }

    pub(crate) fn optional_id(&mut self, key: &str) -> FieldResult<Option<Id>> {
        match self.string(key)? {
            None => Ok(None),
            Some(text) => Id::parse(&text)
                .map(Some)
                .map_err(|_| FieldError::wrong(key, "a ULID")),
        }
    }

    /// A timestamp. YAML gives a string. TOML gives a date-time.
    pub(crate) fn timestamp(&mut self, key: &str) -> FieldResult<Option<Timestamp>> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::Text(text) | Value::Datetime(text)) => Timestamp::parse(&text)
                .map(Some)
                .map_err(|_| FieldError::wrong(key, "a timestamp, such as 2026-12-07T10:15:00Z")),
            Some(_) => Err(FieldError::wrong(key, "a timestamp")),
        }
    }

    pub(crate) fn date(&mut self, key: &str) -> FieldResult<Option<Date>> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::Text(text) | Value::Datetime(text)) => Date::parse(&text)
                .map(Some)
                .map_err(|_| FieldError::wrong(key, "a date, such as 2027-06-01")),
            Some(_) => Err(FieldError::wrong(key, "a date")),
        }
    }

    pub(crate) fn count(&mut self, key: &str) -> FieldResult<Option<u64>> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::Int(number)) => u64::try_from(number)
                .map(Some)
                .map_err(|_| FieldError::wrong(key, "0 or more")),
            Some(_) => Err(FieldError::wrong(key, "an integer")),
        }
    }

    pub(crate) fn boolean(&mut self, key: &str) -> FieldResult<Option<bool>> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::Bool(flag)) => Ok(Some(flag)),
            Some(_) => Err(FieldError::wrong(key, "true or false")),
        }
    }

    pub(crate) fn strings(&mut self, key: &str) -> FieldResult<Vec<String>> {
        match self.take(key) {
            None => Ok(Vec::new()),
            Some(Value::List(items)) => items
                .into_iter()
                .map(|item| match item {
                    Value::Text(text) => Ok(text),
                    _ => Err(FieldError::wrong(key, "a list of strings")),
                })
                .collect(),
            Some(_) => Err(FieldError::wrong(key, "a list of strings")),
        }
    }

    pub(crate) fn map(&mut self, key: &str) -> FieldResult<Option<Vec<(String, Value)>>> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::Map(items)) => Ok(Some(items)),
            Some(_) => Err(FieldError::wrong(key, "a mapping")),
        }
    }

    /// A list of mappings, such as the tables of `[[binder]]`.
    pub(crate) fn maps(&mut self, key: &str) -> FieldResult<Vec<Vec<(String, Value)>>> {
        match self.take(key) {
            None => Ok(Vec::new()),
            Some(Value::List(items)) => items
                .into_iter()
                .map(|item| match item {
                    Value::Map(entries) => Ok(entries),
                    _ => Err(FieldError::wrong(key, "a list of tables")),
                })
                .collect(),
            Some(_) => Err(FieldError::wrong(key, "a list of tables")),
        }
    }

    pub(crate) fn into_unknown(self) -> Unknown {
        self.items
    }
}

/// The key of a label, a status or a keyword: `[a-z0-9][a-z0-9-]{0,31}`.
pub(crate) fn is_definition_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    (1..=32).contains(&bytes.len())
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// A color: `#rrggbb` in lowercase hexadecimal digits.
pub(crate) fn is_color(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
}
