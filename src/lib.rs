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

/// Integral time representation of `1/705_600_000` seconds.
///
/// Wraps an [`i64`] capable of representing:
///
/// | time | capacity +/- |
/// | --- | --- |
/// | years | `414` |
/// | weeks | `21_613` |
/// | days | `151_292` |
/// | hours | `3_631_020` |
/// | minutes | `217_861_206` |
/// | seconds | `13_071_672_387` |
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
    /// [`Flicks`] with a duration of one second.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::SECOND, Flicks::from_secs(1))
    /// ```
    pub const SECOND: Flicks = Flicks::new(FLICKS_PER_SECOND);

    /// [`Flicks`] with a duration of one millisecond.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::MILLISECOND, Flicks::from_millis(1))
    /// ```
    pub const MILLISECOND: Flicks = Flicks::new(FLICKS_PER_SECOND / 1000);

    /// [`Flicks`] with a duration of one week.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::WEEK, Flicks::from_secs(604_800))
    /// ```
    pub const WEEK: Flicks = Flicks::from_weeks(1);

    /// [`Flicks`] with a duration of one day.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::DAY, Flicks::from_secs(86400))
    /// ```
    pub const DAY: Flicks = Flicks::from_days(1);

    /// [`Flicks`] with a duration of one hour.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::HOUR, Flicks::from_secs(3600))
    /// ```
    pub const HOUR: Flicks = Flicks::from_hours(1);

    /// [`Flicks`] with a duration of one minute.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::MINUTE, Flicks::from_secs(60))
    /// ```
    pub const MINUTE: Flicks = Flicks::from_mins(1);

    /// [`Flicks`] with a duration of zero time.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::ZERO, Flicks::new(0))
    /// ```
    /// `
    pub const ZERO: Flicks = Flicks::new(0);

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
    #[inline]
    pub const fn from_secs(secs: i64) -> Self {
        Flicks(FLICKS_PER_SECOND * secs)
    }

    /// Creates a new [`Flicks`] from a given number of milliseconds..
    ///
    /// # Overflow Behavior
    ///
    /// If `millis` * `705_600` does not fit in an `i64`, this panics when
    /// overflow checks are enabled (the default in debug builds) and wraps
    /// when they are not (the default in release builds).
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_millis(1), Flicks::new(705_600_000 / 1000))
    /// ```
    #[inline]
    pub const fn from_millis(millis: i64) -> Self {
        Flicks(millis * FLICKS_PER_SECOND / 1000)
    }

    /// Creates a new [`Flicks`] from a given number of weeks.
    ///
    /// # Overflow Behavior
    ///
    /// If `weeks` * `426_746_880_000_000` does not fit in an `i64`, this panics when
    /// overflow checks are enabled (the default in debug builds) and wraps
    /// when they are not (the default in release builds).
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_weeks(1), Flicks::from_secs(604800))
    /// ```
    #[inline]
    pub const fn from_weeks(weeks: i64) -> Self {
        Flicks(weeks * FLICKS_PER_SECOND * 60 * 60 * 24 * 7)
    }

    /// Creates a new [`Flicks`] from a given number of days.
    ///
    /// # Overflow Behavior
    ///
    /// If `days` * `60,963,840,000,000` does not fit in an `i64`, this panics when
    /// overflow checks are enabled (the default in debug builds) and wraps
    /// when they are not (the default in release builds).
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_days(1), Flicks::from_secs(86400))
    /// ```
    #[inline]
    pub const fn from_days(days: i64) -> Self {
        Flicks(days * FLICKS_PER_SECOND * 60 * 60 * 24)
    }

    /// Creates a new [`Flicks`] from a given number of hours.
    ///
    /// # Overflow Behavior
    ///
    /// If `hours` * `2,540,160,000,000` does not fit in an `i64`, this panics when
    /// overflow checks are enabled (the default in debug builds) and wraps
    /// when they are not (the default in release builds).
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_hours(1), Flicks::from_secs(3600))
    /// ```
    #[inline]
    pub const fn from_hours(hours: i64) -> Self {
        Flicks(hours * FLICKS_PER_SECOND * 60 * 60)
    }

    /// Creates a new [`Flicks`] from a given number of minutes.
    ///
    /// # Overflow Behavior
    ///
    /// If `mins` * `42,336,000,000` does not fit in an `i64`, this panics when
    /// overflow checks are enabled (the default in debug builds) and wraps
    /// when they are not (the default in release builds).
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_mins(1), Flicks::from_secs(60))
    /// ```
    #[inline]
    pub const fn from_mins(mins: i64) -> Self {
        Flicks(mins * FLICKS_PER_SECOND * 60)
    }

    /// Create [`Flicks`] from given weeks.
    ///
    /// Returns [`None`] if the operation would overflow.
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_weeks_checked(1).unwrap(), Flicks::from_weeks(1));
    /// assert_eq!(Flicks::from_weeks_checked(i64::MAX), None);
    /// ```
    #[inline]
    pub const fn from_weeks_checked(weeks: i64) -> Option<Self> {
        let Some(flicks) = weeks.checked_mul(FLICKS_PER_SECOND * 60 * 60 * 24 * 7) else {
            return None;
        };

        Some(Flicks(flicks))
    }

    /// Create [`Flicks`] from given days.
    ///
    /// Returns [`None`] if the operation would overflow.
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_days_checked(1).unwrap(), Flicks::from_days(1));
    /// assert_eq!(Flicks::from_days_checked(i64::MAX), None);
    /// ```
    #[inline]
    pub const fn from_days_checked(days: i64) -> Option<Self> {
        let Some(flicks) = days.checked_mul(FLICKS_PER_SECOND * 60 * 60 * 24) else {
            return None;
        };

        Some(Flicks(flicks))
    }

    /// Create [`Flicks`] from given hours.
    ///
    /// Returns [`None`] if the operation would overflow.
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_hours_checked(1).unwrap(), Flicks::from_hours(1));
    /// assert_eq!(Flicks::from_hours_checked(i64::MAX), None);
    /// ```
    #[inline]
    pub const fn from_hours_checked(hours: i64) -> Option<Self> {
        let Some(flicks) = hours.checked_mul(FLICKS_PER_SECOND * 60 * 60) else {
            return None;
        };

        Some(Flicks(flicks))
    }

    /// Create [`Flicks`] from given minutes.
    ///
    /// Returns [`None`] if the operation would overflow.
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_mins_checked(1).unwrap(), Flicks::from_mins(1));
    /// assert_eq!(Flicks::from_mins_checked(i64::MAX), None);
    /// ```
    #[inline]
    pub const fn from_mins_checked(mins: i64) -> Option<Self> {
        let Some(flicks) = mins.checked_mul(FLICKS_PER_SECOND * 60) else {
            return None;
        };

        Some(Flicks(flicks))
    }

    /// Create [`Flicks`] from given seconds.
    ///
    /// Returns non if the operation would overflow.
    ///
    /// # Example
    ///
    /// ```
    /// use flick_time::{Flicks};
    ///
    /// assert_eq!(Flicks::from_secs_checked(1).unwrap(), Flicks::from_secs(1));
    /// assert_eq!(Flicks::from_secs_checked(i64::MAX), None);
    /// ```
    #[inline]
    pub const fn from_secs_checked(secs: i64) -> Option<Self> {
        let Some(flicks) = secs.checked_mul(FLICKS_PER_SECOND) else {
            return None;
        };

        Some(Flicks(flicks))
    }
}

/// An iterator oveer [`Flicks`],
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

/// Error types for [`Flicks`] type.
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
