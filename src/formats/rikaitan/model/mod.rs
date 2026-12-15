//! Rikaitan data model.
//!
//! Ported from the typescript [rikaitan-dict-builder] library. See also the [spec].
//!
//! [rikaitan-dict-builder]: https://github.com/Ajatt-Tools/rikaitan-dict-builder/tree/master/src/types/rikaitan
//! [spec]: https://github.com/Ajatt-Tools/rikaitan/tree/main/ext/data/schemas

use serde::{Deserialize, Serialize};

mod term_bank;
pub use term_bank::*;

mod term_meta_bank;
pub use term_meta_bank::*;

mod tag_bank;
pub use tag_bank::*;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RikaitanDefinition {
    TermBankEntry(TermBankEntry),
    TermMetaBankEntry(TermMetaBankEntry),
}
