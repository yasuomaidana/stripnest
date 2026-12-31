//! Errors of the packing functions.

use core::error::Error;
use core::fmt;

/// Why a packing call failed. No partial result comes with it.
///
/// When the input has several faults, the call reports the first in this order: strip width; item,
/// edge, then end clearance; the first invalid item of the list, width before height; the first
/// infeasible item of the list; overflow.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackError<K> {
    /// An argument is outside its allowed range.
    InvalidInput(InvalidInput),
    /// An item does not fit the strip's width in any orientation it may take. It is the first such
    /// item of the list.
    Infeasible {
        /// Position of the item in the list, from 0. Keys may repeat; positions do not.
        index: usize,
        /// Key of the item.
        key: K,
    },
    /// The strip length does not fit in 64 bits, or the total item area times 1,000,000 does not
    /// fit in a signed 128-bit integer (an area above about 1.7 × 10^32).
    Overflow,
}

/// The argument that is outside its allowed range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvalidInput {
    /// The strip width is not positive.
    StripWidth,
    /// The item clearance is negative.
    ItemClearance,
    /// The edge clearance is negative.
    EdgeClearance,
    /// The end clearance is negative.
    EndClearance,
    /// The width of an item is not positive.
    ItemWidth {
        /// Position of the item in the list, from 0.
        index: usize,
    },
    /// The height of an item is not positive.
    ItemHeight {
        /// Position of the item in the list, from 0.
        index: usize,
    },
}

impl fmt::Display for InvalidInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StripWidth => f.write_str("the strip width is not positive"),
            Self::ItemClearance => f.write_str("the item clearance is negative"),
            Self::EdgeClearance => f.write_str("the edge clearance is negative"),
            Self::EndClearance => f.write_str("the end clearance is negative"),
            Self::ItemWidth { index } => write!(f, "the width of item {index} is not positive"),
            Self::ItemHeight { index } => write!(f, "the height of item {index} is not positive"),
        }
    }
}

impl<K> fmt::Display for PackError<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(reason) => write!(f, "invalid input: {reason}"),
            Self::Infeasible { index, .. } => {
                write!(f, "item {index} does not fit the width of the strip")
            }
            Self::Overflow => f.write_str("a result does not fit its integer type"),
        }
    }
}

impl Error for InvalidInput {}

impl<K: fmt::Debug> Error for PackError<K> {}
