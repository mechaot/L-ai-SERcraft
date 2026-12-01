// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Andreas Pösch

//! Raster image profiles: every value of the raster-image dock except position and size (brightness range,
//! gamma, lines per mm, direction, speed, power, laser mode). Saved by name, and recorded for the last
//! [`HISTORY_JOBS`] job starts. Both lists live in the preset database ([`crate::layer_presets::PresetDb`]).
//!
//! Not part of the C# app (intentional deviation). Power is stored in % of the machine's max S ($30), like the
//! layer presets, so a profile fits machines with another $30.

use lg_gcode::PowerMap;
use serde::{Deserialize, Serialize};

use crate::layer_presets::base_of;

/// Job starts kept in the history.
pub const HISTORY_JOBS: usize = 10;

/// Lines per mm range (upper end = "Raster Hi-Res").
const QUALITY_MIN: f64 = 0.1;
const QUALITY_MAX: f64 = 50.0;

/// Serde default of [`RasterSettings::gamma`]. Returns 1 (linear).
fn linear_gamma() -> f64 {
    1.0
}

/// Round to `n` decimals.
///
/// `v`: value. `n`: decimals. Returns the rounded value.
fn round_to(v: f64, n: i32) -> f64 {
    let f = 10f64.powi(n);
    (v * f).round() / f
}

/// The values of one raster image without position and size.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RasterSettings {
    /// Brightness that burns with S-MAX.
    pub start: u8,
    /// Brightness that burns with S-MIN.
    pub stop: u8,
    /// Curve between start and stop (1 = linear, see [`PowerMap`]).
    #[serde(default = "linear_gamma")]
    pub gamma: f64,
    /// Lines per mm.
    pub quality: f64,
    /// `Direction` variant name ("Horizontal", "Vertical", "Diagonal").
    pub direction: String,
    /// Engraving feed in mm/min.
    pub speed: i32,
    /// S-MIN in % of max S ($30).
    pub min_power_pct: f64,
    /// S-MAX in % of max S ($30).
    pub max_power_pct: f64,
    /// "M3" or "M4".
    pub laser_on: String,
}

impl RasterSettings {
    /// Values safe to store and apply.
    ///
    /// Returns gamma in range with 2 decimals, lines per mm 0.1..=50 with 3 decimals, speed >= 1, power 0..=100 %
    /// with 2 decimals, laser mode "M3" unless "M4". NaN falls back to gamma 1, 3 lines per mm, 0 % / 100 %.
    pub fn sanitized(mut self) -> Self {
        self.gamma = round_to(PowerMap::sanitize_gamma(self.gamma), 2);
        self.quality = if self.quality.is_finite() { round_to(self.quality.clamp(QUALITY_MIN, QUALITY_MAX), 3) } else { 3.0 };
        self.speed = self.speed.max(1);
        self.min_power_pct = if self.min_power_pct.is_finite() { round_to(self.min_power_pct.clamp(0.0, 100.0), 2) } else { 0.0 };
        self.max_power_pct = if self.max_power_pct.is_finite() { round_to(self.max_power_pct.clamp(0.0, 100.0), 2) } else { 100.0 };
        if self.laser_on != "M4" {
            self.laser_on = "M3".to_owned();
        }
        self
    }

    /// Percent of an S value.
    ///
    /// `s`: S value. `max_pwm`: firmware $30 (<= 0 uses 1000). Returns `s * 100 / base` rounded to 0.01.
    pub fn pct_from_s(s: i32, max_pwm: i32) -> f64 {
        round_to(f64::from(s) * 100.0 / f64::from(base_of(max_pwm)), 2)
    }

    /// S value of a percentage.
    ///
    /// `pct`: % of max S. `max_pwm`: firmware $30 (<= 0 uses 1000). Returns `round(pct * base / 100)` clamped to
    /// `0..=base` (NaN gives 0).
    pub fn s_from_pct(pct: f64, max_pwm: i32) -> i32 {
        let base = base_of(max_pwm);
        if pct.is_finite() { ((pct * f64::from(base) / 100.0).round() as i32).clamp(0, base) } else { 0 }
    }
}

/// A named raster profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RasterPreset {
    /// Unique name (case-insensitive).
    pub name: String,
    pub settings: RasterSettings,
}

/// Values of one raster image at a job start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RasterHistoryEntry {
    /// Job start number: the images of one start share it, higher is newer.
    pub job: u64,
    /// Start time, unix seconds.
    pub started_unix_secs: u64,
    /// Image file name (without folder).
    pub file: String,
    pub settings: RasterSettings,
}

/// Add the raster images of one job start to the history, keep the newest [`HISTORY_JOBS`] starts.
///
/// `history`: entries, newest first (kept that way). `images`: file name and values of each raster image of the
/// job, in job order. `now`: start time, unix seconds. Returns the job number, or None when `images` is empty
/// (nothing recorded, the history stays as it is).
pub fn push_job(history: &mut Vec<RasterHistoryEntry>, images: Vec<(String, RasterSettings)>, now: u64) -> Option<u64> {
    if images.is_empty() {
        return None;
    }
    let job = history.iter().map(|e| e.job).max().map_or(1, |j| j + 1);
    let new: Vec<RasterHistoryEntry> = images.into_iter().map(|(file, s)| RasterHistoryEntry { job, started_unix_secs: now, file, settings: s.sanitized() }).collect();
    history.splice(0..0, new);
    trim_history(history);
    Some(job)
}

/// Order newest first and keep the entries of the newest [`HISTORY_JOBS`] job starts.
///
/// `history`: entries in any order; the order inside one job start is kept.
pub fn trim_history(history: &mut Vec<RasterHistoryEntry>) {
    // stable sort: images of one start keep their job order
    history.sort_by_key(|e| std::cmp::Reverse(e.job));
    let mut jobs: Vec<u64> = history.iter().map(|e| e.job).collect();
    jobs.dedup();
    if let Some(&oldest_kept) = jobs.get(HISTORY_JOBS - 1) {
        history.retain(|e| e.job >= oldest_kept);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(start: u8) -> RasterSettings {
        RasterSettings { start, stop: 254, gamma: 1.0, quality: 10.0, direction: "Horizontal".into(), speed: 1000, min_power_pct: 0.0, max_power_pct: 100.0, laser_on: "M3".into() }
    }

    #[test]
    fn sanitized_clamps_and_rounds() {
        let mut v = s(0);
        (v.gamma, v.quality, v.speed, v.min_power_pct, v.max_power_pct, v.laser_on) = (0.0, 99.0, -5, -3.0, 150.0, "M7".into());
        let v = v.sanitized();
        assert_eq!((v.gamma, v.quality, v.speed, v.min_power_pct, v.max_power_pct, v.laser_on.as_str()), (0.1, 50.0, 1, 0.0, 100.0, "M3"));
        let mut v = s(0);
        (v.gamma, v.quality, v.min_power_pct, v.max_power_pct) = (f64::NAN, f64::NAN, f64::NAN, f64::INFINITY);
        let v = v.sanitized();
        assert_eq!((v.gamma, v.quality, v.min_power_pct, v.max_power_pct), (1.0, 3.0, 0.0, 100.0));
        let mut v = s(0);
        (v.gamma, v.quality, v.max_power_pct, v.laser_on) = (1.234, 2.34567, 45.678, "M4".into());
        let v = v.sanitized();
        assert_eq!((v.gamma, v.quality, v.max_power_pct, v.laser_on.as_str()), (1.23, 2.346, 45.68, "M4"));
    }

    #[test]
    fn power_percent_roundtrip() {
        // every S of the usual $30 values survives the trip
        for base in [255, 1000, 10000] {
            for sv in [0, 1, 7, base / 3, base - 1, base] {
                assert_eq!(RasterSettings::s_from_pct(RasterSettings::pct_from_s(sv, base), base), sv, "base {base} s {sv}");
            }
        }
        // unknown $30 uses 1000, other machine scales
        assert_eq!(RasterSettings::pct_from_s(450, 0), 45.0);
        assert_eq!(RasterSettings::s_from_pct(45.0, 255), 115);
        assert_eq!(RasterSettings::s_from_pct(150.0, 1000), 1000);
        assert_eq!(RasterSettings::s_from_pct(f64::NAN, 1000), 0);
    }

    #[test]
    fn missing_gamma_loads_linear() {
        let v: RasterSettings = serde_json::from_str(r#"{"start":0,"stop":254,"quality":3.0,"direction":"Horizontal","speed":1000,"min_power_pct":0.0,"max_power_pct":100.0,"laser_on":"M3"}"#).unwrap();
        assert_eq!(v.gamma, 1.0);
    }

    #[test]
    fn history_keeps_the_last_ten_job_starts() {
        let mut h = Vec::new();
        assert_eq!(push_job(&mut h, vec![], 5), None);
        assert!(h.is_empty());
        // job 1 has two images, jobs 2..=11 one each
        assert_eq!(push_job(&mut h, vec![("a.png".into(), s(1)), ("b.png".into(), s(2))], 100), Some(1));
        assert_eq!(h.iter().map(|e| e.file.as_str()).collect::<Vec<_>>(), ["a.png", "b.png"]);
        for j in 2..=10u8 {
            push_job(&mut h, vec![(format!("{j}.png"), s(j))], 100 + u64::from(j));
        }
        // ten starts, eleven entries, newest first, job 1 still in
        assert_eq!(h.len(), 11);
        assert_eq!((h[0].job, h[0].file.as_str(), h[0].started_unix_secs), (10, "10.png", 110));
        assert_eq!((h[9].file.as_str(), h[10].file.as_str()), ("a.png", "b.png"));
        // the 11th start drops both images of job 1
        assert_eq!(push_job(&mut h, vec![("11.png".into(), s(11))], 111), Some(11));
        assert_eq!(h.len(), 10);
        assert!(h.iter().all(|e| e.job >= 2));
        assert_eq!(h.first().unwrap().settings.start, 11);
        assert_eq!(h.last().unwrap().job, 2);
    }

    #[test]
    fn trim_orders_any_input() {
        let e = |job: u64, file: &str| RasterHistoryEntry { job, started_unix_secs: job, file: file.into(), settings: s(0) };
        let mut h: Vec<RasterHistoryEntry> = (1..=12).map(|j| e(j, "x")).collect();
        h.push(e(12, "y"));
        trim_history(&mut h);
        assert_eq!(h.len(), 11);
        assert_eq!((h[0].job, h[0].file.as_str(), h[1].file.as_str()), (12, "x", "y"));
        assert_eq!(h.last().unwrap().job, 3);
        // job numbers keep counting after a trim
        let mut h2 = h.clone();
        assert_eq!(push_job(&mut h2, vec![("z".into(), s(0))], 0), Some(13));
    }
}
