use crate::{FLICKS_PER_SECOND, FlickError, Flicks, Result};
use core::time::Duration;

/// Provides function for getting flicks per second.
pub trait Rate {
    /// Returns [`Flicks`] per rate increment. e.g. frames or samples.
    fn flicks(&self) -> Flicks;

    /// Whole frames/cycles in `elapsed`, rounded towards zero.
    /// `None` if the period is zero (or for i64::MIN / -1).
    fn count_in(&self, elapsed: Flicks) -> Option<i64> {
        elapsed.0.checked_div(self.flicks().0)
    }

    /// Whole rate increments in a `Duration`..
    fn count_in_duration(&self, d: &Duration) -> Option<i64> {
        let period = u128::try_from(self.flicks().0).ok().filter(|&p| p > 0)?;
        i64::try_from(d.as_nanos() * 441 / (625 * period)).ok()
    }
}

/// A custom rate in flicks.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct CustomRate {
    rate: Flicks,
}

impl CustomRate {
    /// Create a new [`CustomRate`] with a given [`Flicks`] per increment.
    pub const fn new(flicks: Flicks) -> Self {
        CustomRate { rate: flicks }
    }

    /// Create a new [`CustomRate`] from a ratio.
    ///
    /// `den` and `num` must be positive.
    ///
    /// # Examples
    ///
    /// ```
    /// use flick_time::{FramesPerSecond,CustomRate, Rate};
    ///
    /// assert_eq!(
    ///     CustomRate::from_ratio(24,1).unwrap().flicks(),
    ///     FramesPerSecond::Fps24.flicks()
    /// );
    /// ```
    pub const fn from_ratio(num: i64, den: i64) -> Result<Self> {
        // Reject zero or negative numbers as they make nonsense ratios.
        if num <= 0 || den <= 0 {
            return Err(FlickError::InvalidRatio);
        }

        // Protect against overflow of the i64
        let Some(top) = FLICKS_PER_SECOND.checked_mul(den) else {
            return Err(FlickError::Overflow);
        };

        let Some(rate) = top.checked_div(num) else {
            return Err(FlickError::Overflow);
        };

        // Reject ratios that do not divide evenly into `FLICKS_PER_SECOND`
        if top % num != 0 {
            return Err(FlickError::Remainder(num, den));
        }

        let rate = CustomRate { rate: Flicks(rate) };

        Ok(rate)
    }
}

impl Rate for CustomRate {
    fn flicks(&self) -> Flicks {
        self.rate
    }
}

/// Common frame rates and monitor refresh rates.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum FramesPerSecond {
    /// Animation on 3s
    Fps8,
    /// Animation on 2s
    Fps12,
    /// NTSC 24 Fps (24000/1001)
    Fps23_98,
    /// Film - 24 Fps
    Fps24,
    /// PAL 25 Fps,
    Fps25,
    /// NTSC 30 Fps (30_000/1_001)
    Fps29_97,
    /// 30 Fps
    Fps30,
    /// 48 Fps
    Fps48,
    /// PAL 50 Fps
    Fps50,
    /// NTSC 59.94 Fps (60_000/1_001)
    Fps59_94,
    /// 60 Fps/Hz
    Fps60,
    /// 90 Fps/Hz
    Fps90,
    /// 120 Fps/Hz
    Fps120,
    /// 144 Fps/Hz
    Fps144,
    /// 240 Fps/Hz
    Fps240,
}

impl Rate for FramesPerSecond {
    /// Returns [`Flicks`] representing one frame at the given rate.
    fn flicks(&self) -> Flicks {
        match self {
            Self::Fps8 => Flicks(88_200_000),
            Self::Fps12 => Flicks(58_800_000),
            Self::Fps23_98 => Flicks(29_429_400),
            Self::Fps24 => Flicks(29_400_000),
            Self::Fps25 => Flicks(28_224_000),
            Self::Fps29_97 => Flicks(23_543_520),
            Self::Fps30 => Flicks(23_520_000),
            Self::Fps48 => Flicks(14_700_000),
            Self::Fps50 => Flicks(14_112_000),
            Self::Fps59_94 => Flicks(11_771_760),
            Self::Fps60 => Flicks(11_760_000),
            Self::Fps90 => Flicks(7_840_000),
            Self::Fps120 => Flicks(5_880_000),
            Self::Fps144 => Flicks(4_900_000),
            Self::Fps240 => Flicks(2_940_000),
        }
    }
}

/// Common audio sample rates.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum SamplesPerSecond {
    /// 44.1 kHz
    Hz44_100,
    /// 48 kHz
    Hz48_000,
    /// 88.2 kHz
    Hz88_200,
    /// 96 kHz
    Hz96_000,
    /// 176.4 kHz
    Hz176_400,
    /// 192 kHz
    Hz192_000,
}

impl Rate for SamplesPerSecond {
    /// Returns [`Flicks`] representing one sample at the given rate.
    fn flicks(&self) -> Flicks {
        match self {
            Self::Hz44_100 => Flicks(16_000),
            Self::Hz48_000 => Flicks(14_700),
            Self::Hz88_200 => Flicks(8_000),
            Self::Hz96_000 => Flicks(7_350),
            Self::Hz176_400 => Flicks(4_000),
            Self::Hz192_000 => Flicks(3_675),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flicks_round_trip() {
        let flicks = Flicks(5 * FramesPerSecond::Fps24.flicks().0);

        assert_eq!(FramesPerSecond::Fps24.count_in(flicks).unwrap(), 5);
    }

    #[test]
    fn count_in_rounds_towards_zero() {
        let less = Flicks(FramesPerSecond::Fps24.flicks().0 - 1);
        let more = Flicks(FramesPerSecond::Fps24.flicks().0 * 5 - 1);
        assert_eq!(FramesPerSecond::Fps24.count_in(less).unwrap(), 0);
        assert_eq!(FramesPerSecond::Fps24.count_in(more).unwrap(), 4);
    }

    #[test]
    fn custom_rate() {
        let rate = CustomRate::from_ratio(30_000, 1_001).expect("does not divide cleanly");
        assert_eq!(FramesPerSecond::Fps29_97.flicks(), rate.flicks())
    }

    #[test]
    fn custom_rate_from_ratio_rejects_remainder() {
        let rate = CustomRate::from_ratio(FLICKS_PER_SECOND + 1, 1);
        assert!(rate.is_err());
        assert!(matches!(rate, Err(FlickError::Remainder(_, _))));
    }

    #[test]
    fn custom_rate_from_ratio_rejects_zero() {
        let rate = CustomRate::from_ratio(-1, 0);
        assert!(rate.is_err());
        assert!(matches!(rate, Err(FlickError::InvalidRatio)));
    }

    #[test]
    fn custom_rate_from_ratio_rejects_overflow() {
        let rate = CustomRate::from_ratio(1, i64::MAX);
        assert!(rate.is_err());
        assert!(matches!(rate, Err(FlickError::Overflow)));
    }

    #[test]
    fn count_in_duration_returns_expected_frames() {
        let duration = Duration::new(10, 0);
        assert_eq!(
            FramesPerSecond::Fps48.count_in_duration(&duration).unwrap(),
            480
        );
        assert_eq!(
            FramesPerSecond::Fps29_97
                .count_in_duration(&duration)
                .unwrap(),
            299
        );
        assert_eq!(
            FramesPerSecond::Fps24.count_in_duration(&duration).unwrap(),
            240
        );
    }
}
