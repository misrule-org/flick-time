//! Fixed-point time representation.
//!
//! Units of time in a Flick represent `1/705_600_000`th of a second.
//! which allows common Hz rates used in media such as 24 or 60 frames per second.
//! Additionally this can support NTSC broadcast frame rates and common audio sample rates.

mod rate;

use core::fmt::Debug;
use core::ops::Add;
use core::time::Duration;
pub use rate::{CustomRate, FramesPerSecond, Rate, SamplesPerSecond};

type Result<T> = core::result::Result<T, FlickError>;
/// There are `705_600_000` flicks per second.
pub const FLICKS_PER_SECOND: i64 = 705_600_000;

/// Integral time representation divided into [`FLICKS_PER_SECOND`]
///
/// Represents +/- 414 years.
#[derive(Debug, Copy, Clone, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Flicks(i64);

impl IntoIterator for Flicks {
    type IntoIter = FlickIter;
    type Item = i64;

    fn into_iter(self) -> Self::IntoIter {
        FlickIter(self.0)
    }
}

impl Add<Flicks> for Flicks {
    type Output = Flicks;
    fn add(self, rhs: Self) -> Flicks {
        Flicks(self.0.saturating_add(rhs.0))
    }
}

impl AsRef<i64> for Flicks {
    fn as_ref(&self) -> &i64 {
        &self.0
    }
}

impl AsMut<i64> for Flicks {
    fn as_mut(&mut self) -> &mut i64 {
        &mut self.0
    }
}

macro_rules! impl_from_flick {

    ($($ty:ty),* $(,)?) => {
        $(
        impl From<Flicks> for $ty {
            fn from(flicks: Flicks) -> Self {
                flicks.0 as _
            }
        }

        impl From<&Flicks> for $ty {
            fn from(flicks: &Flicks) -> Self {
                flicks.0 as _
            }
        }
        )*
    };
}

impl_from_flick!(u64, u128, usize, i64, i128, isize, f32, f64);

macro_rules! impl_flick_from {

    ($($ty:ty),* $(,)?) => {
        $(
        impl From<$ty> for Flicks {
            fn from(value: $ty) -> Self {
                Self(value as _)
            }
        }
        )*
    };
}

impl_flick_from!(u8, u16, u32, i8, i16, i32, i64);

impl TryFrom<Duration> for Flicks {
    type Error = FlickError;

    /// Rounds to the nearest flick.
    fn try_from(d: Duration) -> Result<Self> {
        let flicks = (d.as_nanos() * 441 + 312) / 625;
        i64::try_from(flicks)
            .map(Flicks)
            .map_err(|_| FlickError::Overflow)
    }
}

impl Flicks {
    /// Create new [`Flicks`] with given i64
    pub const fn new(value: i64) -> Self {
        Flicks(value)
    }

    /// Returns whole seconds represented by [`Flicks`]
    pub fn as_secs(&self) -> i64 {
        self.0.div_euclid(FLICKS_PER_SECOND)
    }

    /// Returns whole milliseconds represented by [`Flicks`]
    pub fn as_millis(&self) -> i64 {
        self.0.div_euclid(FLICKS_PER_SECOND / 1_000)
    }

    /// Returns whole microseconds represented by ['Flicks']
    pub fn as_micros(&self) -> i128 {
        (self.0 as i128 * 10).div_euclid(7056)
    }

    /// Returns whole nanoseconds represented by ['Flicks']
    pub fn as_nanos(&self) -> i128 {
        (self.0 as i128 * 10_000).div_euclid(7056)
    }

    /// Creates a new [`Flicks`] from a given number of seconds.
    ///
    /// # Overflow Behavior
    ///
    /// If `secs` * `705_600_000` does not fit in an `i64`, this panics when
    /// overflow checks are enabled (the default in debug builds) and wraps
    /// when they are not (the default in release builds).
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_secs(1), Flicks::new(705_600_000))
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if secs * 705_600_000 exceeds `i64::MAX`
    pub const fn from_secs(secs: i64) -> Self {
        Flicks(FLICKS_PER_SECOND * secs)
    }

    /// Create [`Flicks`] from given seconds.
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_secs_checked(1).unwrap(), Flicks::from_secs(1));
    /// ```
    pub const fn from_secs_checked(secs: i64) -> Option<Self> {
        let Some(flicks) = secs.checked_mul(FLICKS_PER_SECOND) else {
            return None;
        };

        Some(Flicks(flicks))
    }
}

/// An iterator oveer [`Flick`]s,
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct FlickIter(i64);

impl Iterator for FlickIter {
    type Item = i64;

    fn next(&mut self) -> Option<Self::Item> {
        if i64::MAX == self.0 {
            None
        } else {
            let value = self.0;
            self.0 += 1;

            Some(value)
        }
    }
}

/// Error types for [`Flick`] type.
#[derive(Copy, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum FlickError {
    /// An attempt to use a ratio with 0 as denominator or numerator.
    #[non_exhaustive]
    DivideByZero(i64, i64),
    /// Does not divide evenly into flicks.
    #[non_exhaustive]
    Remainder(i64, i64),
    /// Ratios must be greater than zero.
    #[non_exhaustive]
    InvalidRatio,
    /// Overflow occurred on operation
    #[non_exhaustive]
    Overflow,
}

impl Debug for FlickError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DivideByZero(num, den) => {
                write!(f, "No division by zero: {0} / {1}", num, den)
            }
            Self::Remainder(num, den) => {
                write!(
                    f,
                    "Does not divide cleanly into flicks (705_600_000): {0} / {1}",
                    num, den
                )
            }
            Self::InvalidRatio => {
                write!(f, "Ratio is invalid, must be greater than zero.")
            }
            Self::Overflow => {
                write!(f, "Operation overflowed.")
            }
        }
    }
}
