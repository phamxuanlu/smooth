//! The Vietnamese lunar calendar: months begin on the day of the new moon in Hanoi (UTC+7), and the winter solstice is always
//! in the eleventh. That is why it now and then differs from the Chinese one, which counts days in Beijing.
//! The astronomy is the usual short form of Meeus' series, as in the well-known algorithm by Hồ Ngọc Đức.
use crate::date::Date;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lunar {
    pub y: i32,
    pub m: u8,
    pub d: u8,
    /// The second of two months with the same number.
    pub leap: bool,
}

/// Julian day of 1970-01-01.
const EPOCH: i64 = 2_440_588;
const HANOI: f64 = 7.0 / 24.0;
const MONTH: f64 = 29.530588853;

/// The day in Hanoi on which the new moon number `k` since 1900 falls.
fn new_moon(k: i64) -> i64 {
    let k = k as f64;
    let t = k / 1236.85;
    let (t2, t3) = (t * t, t * t * t);
    let r = PI / 180.0;
    let mean = 2415020.75933 + 29.53058868 * k + 0.0001178 * t2 - 0.000000155 * t3 + 0.00033 * ((166.56 + 132.87 * t - 0.009173 * t2) * r).sin();
    let sun = (359.2242 + 29.10535608 * k - 0.0000333 * t2 - 0.00000347 * t3) * r;
    let moon = (306.0253 + 385.81691806 * k + 0.0107306 * t2 + 0.00001236 * t3) * r;
    let node = (21.2964 + 390.67050646 * k - 0.0016528 * t2 - 0.00000239 * t3) * r;
    let c = (0.1734 - 0.000393 * t) * sun.sin() + 0.0021 * (2.0 * sun).sin() - 0.4068 * moon.sin() + 0.0161 * (2.0 * moon).sin() - 0.0004 * (3.0 * moon).sin() + 0.0104 * (2.0 * node).sin()
        - 0.0051 * (sun + moon).sin()
        - 0.0074 * (sun - moon).sin()
        + 0.0004 * (2.0 * node + sun).sin()
        - 0.0004 * (2.0 * node - sun).sin()
        - 0.0006 * (2.0 * node + moon).sin()
        + 0.0010 * (2.0 * node - moon).sin()
        + 0.0005 * (2.0 * moon + sun).sin();
    let delta = if t < -11.0 { 0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3 } else { -0.000278 + 0.000265 * t + 0.000262 * t2 };
    (mean + c - delta + 0.5 + HANOI).floor() as i64
}

/// Which twelfth of its way the sun is in when that day begins in Hanoi, from the spring equinox.
fn sun(jdn: i64) -> i64 {
    let t = (jdn as f64 - 2451545.5 - HANOI) / 36525.0;
    let r = PI / 180.0;
    let m = (357.52910 + 35999.05030 * t - 0.0001559 * t * t - 0.00000048 * t * t * t) * r;
    let l0 = 280.46645 + 36000.76983 * t + 0.0003032 * t * t;
    let dl = (1.914600 - 0.004817 * t - 0.000014 * t * t) * m.sin() + (0.019993 - 0.000101 * t) * (2.0 * m).sin() + 0.000290 * (3.0 * m).sin();
    ((l0 + dl).rem_euclid(360.0) / 30.0) as i64
}

/// The first day of the eleventh month, the one with the winter solstice of year `y`.
fn eleventh(y: i32) -> i64 {
    let k = ((Date::new(y, 12, 31).days() + EPOCH - 2_415_021) as f64 / MONTH).floor() as i64;
    let start = new_moon(k);
    if sun(start) >= 9 {
        new_moon(k - 1)
    } else {
        start
    }
}
/// The number of the new moon that begins on this day, or nearest to it.
fn number(start: i64) -> i64 {
    ((start as f64 - 2415021.076998695) / MONTH + 0.5).floor() as i64
}
/// In a year of thirteen months, the first in which the sun does not reach another twelfth repeats the number of the one before.
fn leap(start: i64) -> i64 {
    let k = number(start);
    (1..14).find(|i| sun(new_moon(k + i)) == sun(new_moon(k + i + 1))).unwrap_or(14)
}

impl Lunar {
    pub fn of(date: Date) -> Self {
        let day = date.days() + EPOCH;
        let mut k = ((day - 2_415_021) as f64 / MONTH).floor() as i64 + 1;
        while new_moon(k) > day {
            k -= 1;
        }
        let start = new_moon(k);
        let mut a = eleventh(date.y);
        let mut b = a;
        let mut y = date.y;
        if a > start {
            a = eleventh(date.y - 1);
        } else {
            y += 1;
            b = eleventh(date.y + 1);
        }
        let n = ((start - a) as f64 / 29.0).floor() as i64;
        let (mut m, mut second) = (n + 11, false);
        if b - a > 365 {
            let l = leap(a);
            if n >= l {
                m = n + 10;
                second = n == l;
            }
        }
        if m > 12 {
            m -= 12;
        }
        if m >= 11 && n < 4 {
            y -= 1;
        }
        Lunar { y, m: m as u8, d: (day - start + 1) as u8, leap: second }
    }
    /// The name of the year, such as `Bính Ngọ`. A proper name: it is the same in every language.
    pub fn year(&self) -> String {
        const STEMS: [&str; 10] = ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"];
        const BRANCHES: [&str; 12] = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];
        format!("{} {}", STEMS[(self.y + 6).rem_euclid(10) as usize], BRANCHES[(self.y + 8).rem_euclid(12) as usize])
    }
    /// `19/11 Bính Ngọ`
    pub fn text(&self) -> String {
        format!("{}/{}{} {}", self.d, self.m, if self.leap { " nhuận" } else { "" }, self.year())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn on(y: i32, m: u8, d: u8) -> Lunar {
        Lunar::of(Date::new(y, m, d))
    }
    #[test]
    fn new_years_days() {
        // Those of 1985, 2007 and 2030 are not on the day of the Chinese one.
        for (y, m, d, name) in [
            (1968, 1, 29, "Mậu Thân"),
            (1985, 1, 21, "Ất Sửu"),
            (2000, 2, 5, "Canh Thìn"),
            (2007, 2, 17, "Đinh Hợi"),
            (2020, 1, 25, "Canh Tý"),
            (2023, 1, 22, "Quý Mão"),
            (2024, 2, 10, "Giáp Thìn"),
            (2025, 1, 29, "Ất Tỵ"),
            (2026, 2, 17, "Bính Ngọ"),
            (2027, 2, 6, "Đinh Mùi"),
            (2030, 2, 2, "Canh Tuất"),
        ] {
            let l = on(y, m, d);
            assert_eq!((l, l.year().as_str()), (Lunar { y, m: 1, d: 1, leap: false }, name));
            let eve = Lunar::of(Date::new(y, m, d).add(-1));
            assert_eq!((eve.y, eve.m), (y - 1, 12), "the day before {y}");
        }
    }
    #[test]
    fn months_that_come_twice() {
        for (y, m) in [(2017, 6), (2020, 4), (2023, 2), (2025, 6), (2028, 5)] {
            let days: Vec<_> = (0..366).map(|i| Lunar::of(Date::new(y, 1, 1).add(i))).filter(|l| l.leap).collect();
            assert!((29..=30).contains(&days.len()) && days.iter().all(|l| (l.y, l.m) == (y, m)), "{y}: {days:?}");
        }
        assert!((0..365).all(|i| !Lunar::of(Date::new(2026, 1, 1).add(i)).leap));
        assert_eq!(on(2025, 7, 25).text(), "1/6 nhuận Ất Tỵ");
    }
    #[test]
    fn every_day_follows_the_one_before() {
        let mut last = on(1900, 1, 1);
        for i in 1..73_000 {
            let l = Lunar::of(Date::new(1900, 1, 1).add(i));
            if l.d == 1 {
                assert!(last.d >= 29, "{last:?} {l:?}");
                let next = if last.m == 12 { (last.y + 1, 1) } else { (last.y, last.m + 1) };
                assert!((l.y, l.m) == next || l.leap && (l.y, l.m) == (last.y, last.m), "{last:?} {l:?}");
            } else {
                assert_eq!(l, Lunar { d: last.d + 1, ..last });
            }
            last = l;
        }
    }
}
