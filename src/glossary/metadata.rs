use crate::formats::{mdict::StyleSheet, rikaitan::TagBank};

#[derive(Debug, PartialEq, Eq, Default)]
pub struct GlossaryMetadata {
    // Rikaitan definition tag metadata
    pub tag_bank: Option<TagBank>,
    // Mdict inline styles
    pub stylesheet: Option<StyleSheet>,
}
