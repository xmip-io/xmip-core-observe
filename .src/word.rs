//! A closed set of words as a publication writes it: each value one word,
//! and a word no value is called — or none at all — read as the set's own
//! fallback, so an unfamiliar publication still reads. Written once for
//! the topology's words (`topology::words`), a mood and a pause state;
//! until 2026-12-09 each set kept its own copy, and each read a word by
//! first copying it.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{Error, Visitor};
use serde::{Deserializer, Serializer};

use crate::health::Health;
use crate::pause_state::PauseState;

/// A value a publication writes as one word, and reads back from any word.
pub(crate) trait Worded: Copy {
    /// The word a publication writes.
    fn written(self) -> &'static str;

    /// The value `word` reads as: the one it names, or the set's fallback.
    fn reading(word: &str) -> Self;
}

/// What a word no value is called, and a field a publication leaves out,
/// read as.
pub(crate) fn unknown<T: Worded>() -> T {
    T::reading("")
}

/// `value` as its word: serde's `with = "crate::word"`.
pub(crate) fn serialize<T: Worded, S: Serializer>(
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(value.written())
}

/// The value the word read names, or the fallback: serde's
/// `with = "crate::word"`. The word is read where it lies, never copied.
pub(crate) fn deserialize<'de, T: Worded, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    deserializer.deserialize_str(Word(PhantomData))
}

/// Reads one word as a `T`.
struct Word<T>(PhantomData<T>);

impl<T: Worded> Visitor<'_> for Word<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a string")
    }

    fn visit_str<E: Error>(self, word: &str) -> Result<T, E> {
        Ok(T::reading(word))
    }
}

/// A mood no one is called reads as `Stressed`, so it shows and is looked
/// at.
impl Worded for Health {
    fn written(self) -> &'static str {
        self.word()
    }

    fn reading(word: &str) -> Self {
        Self::named(word).unwrap_or(Self::Stressed)
    }
}

/// A state no one is called reads as paused ([`PauseState::read`]).
impl Worded for PauseState {
    fn written(self) -> &'static str {
        self.word()
    }

    fn reading(word: &str) -> Self {
        Self::read(word)
    }
}
