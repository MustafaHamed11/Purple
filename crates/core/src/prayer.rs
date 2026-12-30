//! Prayer times from where the computer is, worked out here: no network.
//! Umm al-Qura (Makkah) reckoning: Fajr at 18.5 degrees, Isha ninety
//! minutes after Maghrib, Asr when a shadow is its own length again.

use crate::date::Date;

pub const NAMES: [&str; 6] = ["Fajr", "Sunrise", "Dhuhr", "Asr", "Maghrib", "Isha"];
pub const NAMES_AR: [&str; 6] = ["الفجر", "الشروق", "الظهر", "العصر", "المغرب", "العشاء"];

/// Minutes after local midnight for each of the six, on `date` at
/// (`lat`, `lon`) in a zone `tz` hours east of UTC.
pub fn times(date: Date, lat: f64, lon: f64, tz: f64) -> [i64; 6] {
    let rad = |d: f64| d.to_radians();
    // Day of the year and the sun's declination and equation of time.
    let n = (date.days() - Date::new(date.y, 1, 1).days() + 1) as f64;
    let g = rad(357.529 + 0.985_600_28 * n);
    let q = 280.459 + 0.985_647_36 * n;
    let l = rad((q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).rem_euclid(360.0));
    let e = rad(23.439 - 0.000_000_36 * n);
    let decl = (e.sin() * l.sin()).asin();
    let ra = ((e.cos() * l.sin()).atan2(l.cos()).to_degrees() / 15.0).rem_euclid(24.0);
    let eqt = (q / 15.0 - ra + 12.0).rem_euclid(24.0) - 12.0;
    let noon = 12.0 + tz - lon / 15.0 - eqt;
    // Hours from solar noon until the sun stands `angle` below (or above,
    // for Asr) the horizon.
    let hour = |angle: f64| {
        let cos = (-rad(angle).sin() - rad(lat).sin() * decl.sin()) / (rad(lat).cos() * decl.cos());
        (cos.clamp(-1.0, 1.0).acos().to_degrees()) / 15.0
    };
    let asr_angle = -((1.0 / (1.0 + (rad(lat) - decl).tan().abs())).atan().to_degrees());
    let fajr = noon - hour(18.5);
    let sunrise = noon - hour(0.833);
    let asr = noon + hour(asr_angle);
    let maghrib = noon + hour(0.833);
    let isha = maghrib + 1.5;
    [fajr, sunrise, noon, asr, maghrib, isha].map(|h| (h * 60.0).round() as i64)
}

/// The next prayer after `minutes` today, or tomorrow's Fajr.
pub fn next(date: Date, lat: f64, lon: f64, tz: f64, minutes: i64) -> (usize, i64, bool) {
    let today = times(date, lat, lon, tz);
    for (i, t) in today.iter().enumerate() {
        if *t > minutes {
            return (i, *t, false);
        }
    }
    (0, times(date.add(1), lat, lon, tz)[0], true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zulfi_times_are_sane() {
        // Az Zulfi, 30 Dec 2026, UTC+3. Fajr about 05:35, Maghrib about 17:15.
        let t = times(Date::new(2026, 12, 30), 26.30, 44.81, 3.0);
        assert!((320..=355).contains(&t[0]), "fajr {}", t[0]);
        assert!((690..=730).contains(&t[2]), "dhuhr {}", t[2]);
        assert!((1015..=1055).contains(&t[4]), "maghrib {}", t[4]);
        assert_eq!(t[5] - t[4], 90);
        assert!(t.windows(2).all(|w| w[0] < w[1]));
        let (i, _, tomorrow) = next(Date::new(2026, 12, 30), 26.30, 44.81, 3.0, 23 * 60);
        assert_eq!((i, tomorrow), (0, true));
    }
}
