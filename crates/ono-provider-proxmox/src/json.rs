//! Bounded JSON decoding of `{"data": …}` envelopes (SPEC F03, F10).

use serde_json::Value as Json;

/// Maximum nesting depth of a response document.
pub const MAX_DEPTH: usize = 64;

/// Why an answer is not a usable envelope (`provider.schema_violation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeError {
    TooDeep,
    InvalidJson,
    MissingData,
}

impl std::fmt::Display for EnvelopeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooDeep => "answer nests deeper than 64 levels",
            Self::InvalidJson => "answer is not valid JSON",
            Self::MissingData => "answer has no `data` member",
        })
    }
}

/// Decodes `body` and returns its `data` member. Depth is checked on the raw bytes before
/// parsing, so a hostile document cannot exhaust the parser's stack.
///
/// # Errors
/// [`EnvelopeError`].
pub fn data(body: &[u8]) -> Result<Json, EnvelopeError> {
    if depth(body) > MAX_DEPTH {
        return Err(EnvelopeError::TooDeep);
    }
    let mut document: Json =
        serde_json::from_slice(body).map_err(|_| EnvelopeError::InvalidJson)?;
    match document.get_mut("data") {
        Some(data) => Ok(data.take()),
        None => Err(EnvelopeError::MissingData),
    }
}

/// Maximum bracket nesting outside strings.
#[must_use]
pub fn depth(bytes: &[u8]) -> usize {
    let (mut current, mut max, mut in_string, mut escaped) = (0usize, 0usize, false, false);
    for &byte in bytes {
        if in_string {
            match (escaped, byte) {
                (true, _) => escaped = false,
                (false, b'\\') => escaped = true,
                (false, b'"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'[' | b'{' => {
                current += 1;
                max = max.max(current);
            }
            b']' | b'}' => current = current.saturating_sub(1),
            _ => {}
        }
    }
    max
}

/// Why an array envelope could not be streamed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemsError {
    Envelope(EnvelopeError),
    NotAnArray,
}

/// Streams the elements of the `data` array of `body` to `each`, one at a time, so that a large
/// answer never exists as one JSON tree in memory (SPEC F10: answers up to 16 MiB within the
/// component's memory ceiling). Depth is checked on the raw bytes first.
///
/// # Errors
/// [`ItemsError`].
pub fn for_each_data_item(body: &[u8], each: &mut dyn FnMut(Json)) -> Result<(), ItemsError> {
    use serde::de::{
        DeserializeSeed, Deserializer, Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor,
    };

    if depth(body) > MAX_DEPTH {
        return Err(ItemsError::Envelope(EnvelopeError::TooDeep));
    }
    const NOT_ARRAY: &str = "ono-proxmox: data is not an array";

    struct Items<'a>(&'a mut dyn FnMut(Json));
    impl<'de> Visitor<'de> for Items<'_> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an array")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
            while let Some(item) = seq.next_element::<Json>()? {
                (self.0)(item);
            }
            Ok(())
        }
        fn visit_map<A: MapAccess<'de>>(self, _: A) -> Result<(), A::Error> {
            Err(A::Error::custom(NOT_ARRAY))
        }
        fn visit_unit<E: serde::de::Error>(self) -> Result<(), E> {
            Err(E::custom(NOT_ARRAY))
        }
        fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<(), E> {
            Err(E::custom(NOT_ARRAY))
        }
        fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<(), E> {
            Err(E::custom(NOT_ARRAY))
        }
        fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<(), E> {
            Err(E::custom(NOT_ARRAY))
        }
        fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<(), E> {
            Err(E::custom(NOT_ARRAY))
        }
        fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<(), E> {
            Err(E::custom(NOT_ARRAY))
        }
    }
    struct DataSeed<'a>(&'a mut dyn FnMut(Json));
    impl<'de> DeserializeSeed<'de> for DataSeed<'_> {
        type Value = ();
        fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
            deserializer.deserialize_any(Items(self.0))
        }
    }
    struct Envelope<'a>(&'a mut dyn FnMut(Json));
    impl<'de> Visitor<'de> for Envelope<'_> {
        type Value = bool;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an object with a `data` member")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<bool, A::Error> {
            let mut seen = false;
            while let Some(key) = map.next_key::<String>()? {
                if key == "data" && !seen {
                    map.next_value_seed(DataSeed(&mut *self.0))?;
                    seen = true;
                } else {
                    map.next_value::<IgnoredAny>()?;
                }
            }
            Ok(seen)
        }
    }
    let mut deserializer = serde_json::Deserializer::from_slice(body);
    match deserializer
        .deserialize_map(Envelope(each))
        .and_then(|seen| deserializer.end().map(|()| seen))
    {
        Ok(true) => Ok(()),
        Ok(false) => Err(ItemsError::Envelope(EnvelopeError::MissingData)),
        Err(error) if error.to_string().contains(NOT_ARRAY) => Err(ItemsError::NotAnArray),
        Err(_) => Err(ItemsError::Envelope(EnvelopeError::InvalidJson)),
    }
}
