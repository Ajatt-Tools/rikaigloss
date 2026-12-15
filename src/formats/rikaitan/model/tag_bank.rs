//! Rikaitan tag bank data model.
//!
//! Ported from the typescript [rikaitan-dict-builder] library.
//!
//! [rikaitan-dict-builder]: https://github.com/Ajatt-Tools/rikaitan-dict-builder/blob/master/src/types/rikaitan/tagbank.ts

use serde::{Deserialize, Serialize, Serializer, ser::SerializeTuple};

pub type TagBank = Vec<TagBankEntry>;

/// A tag. Attribute names come from [wty].
///
/// [wty]: https://github.com/Ajatt-Tools/wiktionary-to-rikaitan/blob/master/src/models/rikaitan.rs
#[derive(Debug, PartialEq, Eq, Clone, Deserialize)]
pub struct TagBankEntry {
    pub short_tag: String, // tagName
    pub category: String,  // category
    pub sort_order: i32,   // sortingOrder
    pub long_tag: String,  // notes (only this changes)
    pub popularity_score: i32,
}

impl Serialize for TagBankEntry {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tup = serializer.serialize_tuple(5)?;
        tup.serialize_element(&self.short_tag)?;
        tup.serialize_element(&self.category)?;
        tup.serialize_element(&self.sort_order)?;
        tup.serialize_element(&self.long_tag)?;
        tup.serialize_element(&self.popularity_score)?;
        tup.end()
    }
}
