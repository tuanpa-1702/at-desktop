//! The Vietnamese lunar calendar (UTC+7), by the algorithm of Hồ Ngọc Đức.
use crate::date::Date;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lunar {
    pub d: u8,
    pub m: u8,
    pub y: i32,
    /// The second of two months with the same number.
    pub leap: bool,
}

const ZONE: f64 = 7.0;
/// The Julian day of 1970-01-01.
const EPOCH: i64 = 2_440_588;

fn s(degrees: f64) -> f64 {
    degrees.to_radians().sin()
}

/// The day on which the `k`th new moon since 1900 falls.
fn new_moon(k: i64) -> i64 {
    let k = k as f64;
    let t = k / 1236.85;
    let (t2, t3) = (t * t, t * t * t);
    let day = 2_415_020.759_33 + 29.530_588_68 * k + 0.000_117_8 * t2 - 0.000_000_155 * t3 + 0.000_33 * s(166.56 + 132.87 * t - 0.009_173 * t2);
    let m = 359.2242 + 29.105_356_08 * k - 0.000_033_3 * t2 - 0.000_003_47 * t3;
    let p = 306.0253 + 385.816_918_06 * k + 0.010_730_6 * t2 + 0.000_012_36 * t3;
    let f = 21.2964 + 390.670_506_46 * k - 0.001_652_8 * t2 - 0.000_002_39 * t3;
    let c = (0.1734 - 0.000_393 * t) * s(m) + 0.0021 * s(2.0 * m) - 0.4068 * s(p) + 0.0161 * s(2.0 * p) - 0.0004 * s(3.0 * p) + 0.0104 * s(2.0 * f)
        - 0.0051 * s(m + p)
        - 0.0074 * s(m - p)
        + 0.0004 * s(2.0 * f + m)
        - 0.0004 * s(2.0 * f - m)
        - 0.0006 * s(2.0 * f + p)
        + 0.0010 * s(2.0 * f - p)
        + 0.0005 * s(2.0 * p + m);
    let shift = -0.000_278 + 0.000_265 * t + 0.000_262 * t2;
    (day + c - shift + 0.5 + ZONE / 24.0).floor() as i64
}

/// Which twelfth of its way the sun is in, 0–11.
fn sun(day: i64) -> i64 {
    let t = (day as f64 - 2_451_545.5 - ZONE / 24.0) / 36_525.0;
    let t2 = t * t;
    let m = 357.5291 + 35_999.0503 * t - 0.000_155_9 * t2 - 0.000_000_48 * t * t2;
    let l = 280.466_45 + 36_000.769_83 * t + 0.000_303_2 * t2 + (1.9146 - 0.004_817 * t - 0.000_014 * t2) * s(m) + (0.019_993 - 0.000_101 * t) * s(2.0 * m) + 0.000_29 * s(3.0 * m);
    (l.rem_euclid(360.0) / 30.0).floor() as i64
}

fn month_11(y: i32) -> i64 {
    let k = ((Date::new(y, 12, 31).days() + EPOCH - 2_415_021) as f64 / 29.530_588_853).floor() as i64;
    let day = new_moon(k);
    if sun(day) >= 9 {
        new_moon(k - 1)
    } else {
        day
    }
}

fn leap_offset(a11: i64) -> i64 {
    let k = ((a11 as f64 - 2_415_021.076_998_695) / 29.530_588_853 + 0.5).floor() as i64;
    let mut i = 1;
    let mut arc = sun(new_moon(k + i));
    loop {
        let last = arc;
        i += 1;
        arc = sun(new_moon(k + i));
        if arc == last || i >= 14 {
            return i - 1;
        }
    }
}

pub fn lunar(d: Date) -> Lunar {
    let day = d.days() + EPOCH;
    let k = ((day as f64 - 2_415_021.076_998_695) / 29.530_588_853).floor() as i64;
    let mut start = new_moon(k + 1);
    if start > day {
        start = new_moon(k);
    }
    let own = month_11(d.y);
    let (a, b, mut y) = if own >= start { (month_11(d.y - 1), own, d.y) } else { (own, month_11(d.y + 1), d.y + 1) };
    let n = (start - a) / 29;
    let (mut m, mut leap) = (n + 11, false);
    if b - a > 365 {
        let at = leap_offset(a);
        if n >= at {
            m = n + 10;
            leap = n == at;
        }
    }
    if m > 12 {
        m -= 12;
    }
    if m >= 11 && n < 4 {
        y -= 1;
    }
    Lunar { d: (day - start + 1) as u8, m: m as u8, y, leap }
}

/// What a lunar year is called: `Năm Bính Ngọ`, `Year of the Horse`, or its number in other languages.
/// Vietnam has a cat where China has a rabbit.
pub fn year_name(y: i32, language: &str) -> String {
    let (ten, twelve) = ((y + 6).rem_euclid(10) as usize, (y + 8).rem_euclid(12) as usize);
    match language {
        "vi" => {
            let can = ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"][ten];
            let chi = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"][twelve];
            format!("Năm {can} {chi}")
        }
        "en" => format!("Year of the {}", ["Rat", "Ox", "Tiger", "Cat", "Dragon", "Snake", "Horse", "Goat", "Monkey", "Rooster", "Dog", "Pig"][twelve]),
        _ => y.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_years_and_a_leap_month() {
        let at = |y, m, d| {
            let l = lunar(Date::new(y, m, d));
            (l.d, l.m, l.y, l.leap)
        };
        assert_eq!(at(2025, 1, 29), (1, 1, 2025, false));
        assert_eq!(at(2026, 2, 17), (1, 1, 2026, false));
        // A day before China.
        assert_eq!(at(2007, 2, 17), (1, 1, 2007, false));
        assert_eq!(at(2025, 7, 25), (1, 6, 2025, true));
        assert_eq!(at(2026, 12, 28), (20, 11, 2026, false));
        assert_eq!(["vi", "en", "pl"].map(|l| year_name(2026, l)), ["Năm Bính Ngọ", "Year of the Horse", "2026"]);
    }
    #[test]
    fn days_follow_each_other() {
        let mut was = lunar(Date::new(2019, 12, 31));
        for i in 0..4000 {
            let now = lunar(Date::new(2020, 1, 1).add(i));
            assert!(now.d == was.d + 1 || now.d == 1 && was.d >= 29, "{was:?} {now:?}");
            assert!((1..=12).contains(&now.m) && now.d <= 30);
            was = now;
        }
    }
}
