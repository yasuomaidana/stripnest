//! Limits and seed of the packing search.

use core::time::Duration;

/// When the search stops, and its seed.
///
/// There is always a round limit, a time limit, or both; the search stops at whichever comes first.
/// Only a round limit alone gives the same result every time. The seed is 0 unless it is set.
///
/// ```
/// use core::time::Duration;
/// use stripnest::PackOptions;
///
/// let reproducible = PackOptions::rounds(1_000).with_seed(7);
/// let bounded = PackOptions::time(Duration::from_millis(200)).with_round_limit(1_000);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct PackOptions {
    pub(crate) seed: u64,
    pub(crate) time_limit: Option<Duration>,
    pub(crate) round_limit: Option<u64>,
}

impl PackOptions {
    /// Stops after this many rounds. With 0 rounds the result is the shelf result.
    pub const fn rounds(limit: u64) -> Self {
        Self {
            seed: 0,
            time_limit: None,
            round_limit: Some(limit),
        }
    }

    /// Stops when this much time has passed since the start of the call. How many rounds complete
    /// depends on the machine; [`Packing::rounds_completed`](crate::Packing::rounds_completed)
    /// reports the number.
    ///
    /// A limit so long that the clock cannot represent its end, such as [`Duration::MAX`], counts
    /// as no time limit.
    pub const fn time(limit: Duration) -> Self {
        Self {
            seed: 0,
            time_limit: Some(limit),
            round_limit: None,
        }
    }

    /// The same options with this round limit.
    pub const fn with_round_limit(mut self, limit: u64) -> Self {
        self.round_limit = Some(limit);
        self
    }

    /// The same options with this time limit. As in [`time`](Self::time), one that the clock cannot
    /// represent counts as none.
    pub const fn with_time_limit(mut self, limit: Duration) -> Self {
        self.time_limit = Some(limit);
        self
    }

    /// The same options with this seed. No value is better than another in general.
    pub const fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }
}
