//! Format waktu UTC ISO-8601 deterministik berbasis `std::time::SystemTime` tanpa ketergantungan `chrono`.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Mengembalikan jumlah detik sejak Unix epoch (`1970-01-01T00:00:00Z`), tidak pernah negatif.
pub fn unix_seconds_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d: Duration| {
            i64::try_from(d.as_secs()).unwrap_or(i64::MAX)
        })
}

/// Algoritma civil-from-days (Howard Hinnant) — mengubah hari sejak epoch menjadi `(tahun, bulan, tanggal)`.
#[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    (year as i32, m as u32, d as u32)
}

/// Algoritma days-from-civil kebalikan `civil_from_days`.
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = i64::from(month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Tahun kalender Gregorian saat ini (UTC) — berguna untuk Smart Folder "Terbitan 5 Tahun Terakhir".
pub fn current_utc_year() -> i32 {
    let days = unix_seconds_now().div_euclid(86_400);
    civil_from_days(days).0
}

/// Mengubah timestamp detik Unix menjadi teks ISO-8601 UTC (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn iso8601_from_unix_seconds(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let sec_of_day = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let hh = sec_of_day / 3600;
    let mm = (sec_of_day % 3600) / 60;
    let ss = sec_of_day % 60;
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

/// Waktu sekarang dalam format ISO-8601 UTC.
pub fn now_iso8601() -> String {
    iso8601_from_unix_seconds(unix_seconds_now())
}

/// Menghitung selisih hari (approx) dari string `YYYY-MM-DD...` terhadap sekarang, bila valid.
pub fn days_since_iso_date(iso: &str) -> Option<i64> {
    let head = iso.get(0..10)?;
    let mut parts = head.split('-');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let target_days = days_from_civil(y, m, d);
    let now_days = unix_seconds_now().div_euclid(86_400);
    Some(now_days - target_days)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_known_dates_are_exact() {
        assert_eq!(iso8601_from_unix_seconds(0), "1970-01-01T00:00:00Z");
        assert_eq!(
            iso8601_from_unix_seconds(1_704_067_200),
            "2024-01-01T00:00:00Z"
        );
        assert_eq!(
            iso8601_from_unix_seconds(1_709_251_200),
            "2024-03-01T00:00:00Z"
        );
        assert_eq!(
            days_since_iso_date("2024-01-01T10:20:30Z"),
            Some(unix_seconds_now().div_euclid(86_400) - days_from_civil(2024, 1, 1))
        );
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(19_782), (2024, 2, 29)); // 2024 leap day
    }
}
