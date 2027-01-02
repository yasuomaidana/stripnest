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
pub enum PackError {
    /// An argument is outside its allowed range.
    InvalidInput(InvalidInput),
    /// An item does not fit the strip's width in any orientation it may take. When several items do
    /// not fit, it is the first of them in the list as the caller passed it.
    Infeasible {
        /// Position of the item in the list as the caller passed it, from 0.
        index: usize,
    },
    /// A coordinate or span does not fit in 64 bits, the strip length does not fit in 64 bits, or the total item area times 1,000,000 does not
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
    /// A contour is degenerate or self-intersecting.
    Contour {
        /// Position in the input list.
        index: usize,
    },
    /// The width of an item is not positive.
    ItemWidth {
        /// Position of the item in the list as the caller passed it, from 0.
        index: usize,
    },
    /// The height of an item is not positive.
    ItemHeight {
        /// Position of the item in the list as the caller passed it, from 0.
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
            Self::Contour { index } => write!(f, "invalid contour for item {index}"),
            Self::ItemWidth { index } => write!(f, "the width of item {index} is not positive"),
            Self::ItemHeight { index } => write!(f, "the height of item {index} is not positive"),
        }
    }
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(reason) => write!(f, "invalid input: {reason}"),
            Self::Infeasible { index } => {
                write!(f, "item {index} does not fit the width of the strip")
            }
            Self::Overflow => f.write_str("the strip length or the total item area is too large"),
        }
    }
}

impl Error for InvalidInput {}

impl Error for PackError {}
