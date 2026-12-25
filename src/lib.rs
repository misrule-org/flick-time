//! Fixed-point time representation.
//!
//! Units of time in a Flick represent `1/705_600_000`th of a second.
//! which allows common Hz rates used in media such as 24 or 60 frames per second.
//! Additionally this can support NTSC broadcast frame rates and common audio sample rates.

mod rate;

use core::fmt::Debug;
use core::ops::{Add, Sub};
use core::time::Duration;
pub use rate::{CustomRate, FramesPerSecond, Rate, SamplesPerSecond};

type Result<T> = core::result::Result<T, FlickError>;
/// There are `705_600_000` flicks per second.
const FLICKS_PER_SECOND: i64 = 705_600_000;

const FLICKS_PER_MILLIS: i64 = 705_600;
const FLICKS_PER_MINUTE: i64 = 42_336_000_000;
const FLICKS_PER_HOUR: i64 = 2_540_160_000_000;
const FLICKS_PER_DAY: i64 = 60_963_840_000_000;
const FLICKS_PER_WEEK: i64 = 426_746_880_000_000;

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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Serialize, rkyv::Deserialize, rkyv::Archive)
)]
pub struct Flicks(i64);

impl Add<Flicks> for Flicks {
    type Output = Flicks;
    fn add(self, rhs: Self) -> Flicks {
        Flicks(self.0.saturating_add(rhs.0))
    }
}

impl Sub<Flicks> for Flicks {
    type Output = Flicks;
    fn sub(self, rhs: Self) -> Flicks {
        Flicks(self.0.saturating_sub(rhs.0))
    }
}
impl AsRef<i64> for Flicks {
    fn as_ref(&self) -> &i64 {
        &self.0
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
    pub const MILLISECOND: Flicks = Flicks::new(FLICKS_PER_MILLIS);

    /// [`Flicks`] with a duration of one week.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::WEEK, Flicks::from_secs(604_800))
    /// ```
    pub const WEEK: Flicks = Flicks::new(FLICKS_PER_WEEK);

    /// [`Flicks`] with a duration of one day.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::DAY, Flicks::from_secs(86400))
    /// ```
    pub const DAY: Flicks = Flicks::new(FLICKS_PER_DAY);

    /// [`Flicks`] with a duration of one hour.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::HOUR, Flicks::from_secs(3600))
    /// ```
    pub const HOUR: Flicks = Flicks::new(FLICKS_PER_HOUR);

    /// [`Flicks`] with a duration of one minute.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::Flicks;
    ///
    /// assert_eq!(Flicks::MINUTE, Flicks::from_secs(60))
    /// ```
    pub const MINUTE: Flicks = Flicks::new(FLICKS_PER_MINUTE);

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

    /// Returns inner self i64
    pub fn get(self) -> i64 {
        self.0
    }

    /// Returns whole seconds represented by [`Flicks`]
    pub fn as_secs(&self) -> i64 {
        self.0.div_euclid(FLICKS_PER_SECOND)
    }

    /// Returns seconds as [`f64`] represented by [`Flicks`]
    pub fn as_secs_f64(&self) -> f64 {
        const MAX_EXACT: u64 = 1 << 53;
        const PER_SECOND_F64: f64 = FLICKS_PER_SECOND as f64;

        if self.0.unsigned_abs() <= MAX_EXACT {
            self.0 as f64 / PER_SECOND_F64
        } else {
            let secs = self.0 / FLICKS_PER_SECOND;
            let rem = self.0 % FLICKS_PER_SECOND;
            secs as f64 + rem as f64 / PER_SECOND_F64
        }
    }

    /// Returns whole milliseconds represented by [`Flicks`]
    pub fn as_millis(&self) -> i64 {
        self.0.div_euclid(FLICKS_PER_MILLIS)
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
        Flicks(millis * FLICKS_PER_MILLIS)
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
        Flicks(weeks * FLICKS_PER_WEEK)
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
        Flicks(days * FLICKS_PER_DAY)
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
        Flicks(hours * FLICKS_PER_HOUR)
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
        Flicks(mins * FLICKS_PER_MINUTE)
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
        let Some(flicks) = weeks.checked_mul(FLICKS_PER_WEEK) else {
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
        let Some(flicks) = days.checked_mul(FLICKS_PER_DAY) else {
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
        let Some(flicks) = hours.checked_mul(FLICKS_PER_HOUR) else {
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
        let Some(flicks) = mins.checked_mul(FLICKS_PER_MINUTE) else {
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

    /// Returns [`Flicks`] from [`f64`] seconds.
    ///
    /// Potential rounding errors may result in unexpected results.
    #[inline]
    pub fn from_secs_f64(secs: f64) -> Option<Self> {
        if !secs.is_finite() {
            return None;
        }

        let whole = secs.trunc() as i64;
        let frac = (secs.fract() * FLICKS_PER_SECOND as f64).round() as i64;

        whole
            .checked_mul(FLICKS_PER_SECOND)?
            .checked_add(frac)
            .map(Self)
    }

    /// Returns [`Flicks`] from [`f32`] seconds.
    ///
    /// Potential rounding errors may result in unexpected results.
    #[inline]
    pub fn from_secs_f32(secs: f32) -> Option<Self> {
        Flicks::from_secs_f64(f64::from(secs))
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

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn num_from_flick() {
        let flicks = Flicks::new(69);

        assert_eq!(u64::from(flicks), 69u64);
        assert_eq!(u128::from(flicks), 69u128);
        assert_eq!(usize::from(flicks), 69usize);
        assert_eq!(i64::from(flicks), 69i64);
        assert_eq!(i128::from(flicks), 69i128);
        assert_eq!(f32::from(flicks), 69.0f32);
        assert_eq!(f64::from(flicks), 69.0f64);
    }

    #[test]
    fn num_from_flick_ref() {
        let flicks = Flicks::new(69);

        assert_eq!(u64::from(&flicks), 69u64);
        assert_eq!(u128::from(&flicks), 69u128);
        assert_eq!(usize::from(&flicks), 69usize);
        assert_eq!(i64::from(&flicks), 69i64);
        assert_eq!(i128::from(&flicks), 69i128);
        assert_eq!(f32::from(&flicks), 69.0f32);
        assert_eq!(f64::from(&flicks), 69.0f64);
    }

    #[test]
    fn flick_from_num() {
        assert_eq!(Flicks::from(69u8), Flicks::new(69));
        assert_eq!(Flicks::from(69u16), Flicks::new(69));
        assert_eq!(Flicks::from(69u32), Flicks::new(69));
        assert_eq!(Flicks::from(69i8), Flicks::new(69));
        assert_eq!(Flicks::from(69i16), Flicks::new(69));
        assert_eq!(Flicks::from(69i32), Flicks::new(69));
        assert_eq!(Flicks::from(69i64), Flicks::new(69));
    }

    #[test]
    fn try_from_duration() {
        let dur = Duration::from_secs(69);
        let dur_long = Duration::from_hours(4_000_000); // should overflow

        assert!(Flicks::try_from(dur).is_ok());
        assert!(Flicks::try_from(dur_long).is_err());
    }

    #[test]
    fn flicks_from_weeks_checked() {
        assert_eq!(
            Flicks::from_weeks_checked(7),
            Some(Flicks::new(FLICKS_PER_WEEK * 7))
        );
        assert_eq!(Flicks::from_weeks_checked(i64::MAX), None)
    }

    #[test]
    fn flicks_from_days_checked() {
        assert_eq!(
            Flicks::from_days_checked(7),
            Some(Flicks::new(FLICKS_PER_DAY * 7))
        );
        assert_eq!(Flicks::from_days_checked(i64::MAX), None)
    }

    #[test]
    fn flicks_from_hours_checked() {
        assert_eq!(
            Flicks::from_hours_checked(7),
            Some(Flicks::new(FLICKS_PER_HOUR * 7))
        );
        assert_eq!(Flicks::from_hours_checked(i64::MAX), None)
    }

    #[test]
    fn flicks_from_mins_checked() {
        assert_eq!(
            Flicks::from_mins_checked(7),
            Some(Flicks::new(FLICKS_PER_MINUTE * 7))
        );
        assert_eq!(Flicks::from_mins_checked(i64::MAX), None)
    }

    #[test]
    fn flicks_from_secs_checked() {
        assert_eq!(
            Flicks::from_secs_checked(7),
            Some(Flicks::new(FLICKS_PER_SECOND * 7))
        );
        assert_eq!(Flicks::from_secs_checked(i64::MAX), None)
    }

    #[test]
    fn flicks_from_secs_f64() {
        assert_eq!(
            Flicks::from_secs_f64(1.5f64),
            Some(Flicks::new(1_058_400_000))
        )
    }

    #[test]
    fn add_flicks() {
        assert_eq!(Flicks::new(10) + Flicks::new(25), Flicks::new(35))
    }

    #[test]
    fn minus_flicks() {
        assert_eq!(Flicks::new(10) - Flicks::new(25), Flicks::new(-15))
    }

    #[test]
    fn adding_flicks_is_saturating() {
        assert_eq!(
            Flicks::new(i64::MAX) + Flicks::new(10),
            Flicks::new(i64::MAX)
        )
    }

    #[test]
    fn sub_flicks_is_saturating() {
        assert_eq!(
            Flicks::new(i64::MIN) - Flicks::new(10),
            Flicks::new(i64::MIN)
        )
    }

    #[test]
    fn take_flicks_as_ref_i64() {
        let flicks = Flicks::new(69);
        let myref = flicks.as_ref();
        assert_eq!(myref, &69i64)
    }

    #[test]
    fn flicks_as_secs_f64() {
        let flicks = Flicks::new(1_058_400_000); // 1.5 seconds
        assert_eq!(flicks.as_secs_f64(), 1.5f64);
    }

    #[test]
    fn flicks_as_secs() {
        assert_eq!(Flicks::from_secs(69).as_secs(), 69i64)
    }

    #[test]
    fn secs_float_round_trip() {
        for n in [
            0,
            1,
            -1,
            29_400_000,
            29_429_400,
            -23_543_520,
            86_400 * FLICKS_PER_SECOND + 1,
        ] {
            let f = Flicks::new(n);
            assert_eq!(Flicks::from_secs_f64(f.as_secs_f64()), Some(f));
        }
    }

    #[test]
    fn secs_from_f64_reject_unrepresentable_secs() {
        for s in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e11] {
            assert_eq!(Flicks::from_secs_f64(s), None);
        }
    }
}
