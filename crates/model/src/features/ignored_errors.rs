//! Cells whose error-checking warning the user dismissed, per rule (XLSX `<ignoredErrors>`,
//! ECMA-376 Part 1 §18.3.1.51).

use super::RangeRef;
use serde::{Deserialize, Serialize};

/// The error-checking rules an [`IgnoredError`] turns off, one bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IgnoredErrorRules(u16);

impl IgnoredErrorRules {
    /// The rules in file order, with their XLSX attribute names.
    pub const NAMES: [&'static str; 9] = [
        "evalError",
        "twoDigitTextYear",
        "numberStoredAsText",
        "formula",
        "formulaRange",
        "unlockedFormula",
        "emptyCellReference",
        "listDataValidation",
        "calculatedColumn",
    ];

    pub const NONE: Self = Self(0);

    /// The rule with the given attribute name, alone.
    pub fn named(name: &str) -> Option<Self> {
        Self::NAMES.iter().position(|n| *n == name).map(|i| Self(1 << i))
    }

    pub fn is_empty(self) -> bool {
        self.0 & 0x1ff == 0
    }

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0 & 0x1ff;
    }

    /// Each rule that is set, alone, in file order.
    pub fn each(self) -> impl Iterator<Item = Self> {
        (0..Self::NAMES.len()).map(|i| Self(1 << i)).filter(move |r| self.contains(*r))
    }

    /// The attribute names of the rules that are set, in file order.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        Self::NAMES.iter().enumerate().filter(move |(i, _)| self.0 & (1 << i) != 0).map(|(_, n)| *n)
    }
}

/// Ranges with some error-checking rules turned off ("Ignore Error").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IgnoredError {
    pub ranges: Vec<RangeRef>,
    pub rules: IgnoredErrorRules,
}
