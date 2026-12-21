//! Decimal UTC years. Fixed-point arithmetic keeps modern timestamps accurate to a nanosecond.
use chrono::{
    DateTime, Datelike, FixedOffset, Local, LocalResult, NaiveDate, NaiveDateTime, TimeZone, Utc,
};
use chrono_tz::Tz;
use std::{
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};
pub type Result<T> = std::result::Result<T, String>;
const YEAR: i128 = 1_000_000_000_000_000_000;
const NS: i128 = 1_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stardate(i128);

fn boundary(y: i32) -> Result<i128> {
    Utc.with_ymd_and_hms(y, 1, 1, 0, 0, 0)
        .single()
        .map(|d| i128::from(d.timestamp()) * NS)
        .ok_or("year out of range".into())
}

fn decimal(input: &str, places: u32) -> Result<i128> {
    let s = input.trim();
    let raw = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (a, b) = raw.split_once('.').unwrap_or((raw, ""));
    if raw.is_empty()
        || raw == "."
        || !a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit())
        || b.trim_end_matches('0').len() > places as usize
    {
        return Err(format!(
            "invalid decimal {s:?} (up to {places} decimal places)"
        ));
    }
    let frac = &b[..b.len().min(places as usize)];
    let f = frac.parse::<i128>().unwrap_or(0) * 10i128.pow(places - frac.len() as u32);
    let v = if a.is_empty() {
        Some(0)
    } else {
        a.parse::<i128>().ok()
    }
    .and_then(|n| n.checked_mul(10i128.pow(places)))
    .and_then(|n| n.checked_add(f))
    .ok_or("number out of range")?;
    Ok(if s.starts_with('-') { -v } else { v })
}

fn fixed(v: i128, places: usize, digits: usize, sep: char) -> String {
    let n = digits.min(places);
    let scale = 10i128.pow((places - n) as u32);
    let x = (v.abs() + scale / 2) / scale;
    let base = 10i128.pow(n as u32);
    let mut s = format!("{}{}", if v < 0 && x != 0 { "-" } else { "" }, x / base);
    if digits > 0 {
        s.push(sep);
        s.push_str(&format!("{:0n$}", x % base));
        s.push_str(&"0".repeat(digits - n));
    }
    s
}

impl Stardate {
    pub fn parse(s: &str) -> Result<Self> {
        let s = s.trim();
        let (sign, body) = if let Some(t) = s.strip_prefix('-') {
            ("-", t)
        } else {
            ("", s)
        };
        let sd = Self(decimal(
            &format!("{sign}{}", body.replace(['_', '-'], ".")),
            18,
        )?);
        sd.bounds()?;
        Ok(sd)
    }
    fn bounds(self) -> Result<(i128, i128)> {
        let y = i32::try_from(self.0.div_euclid(YEAR)).map_err(|_| "year out of range")?;
        let start = boundary(y)?;
        Ok((start, boundary(y + 1)? - start))
    }
    pub fn from_datetime(dt: DateTime<Utc>) -> Result<Self> {
        let y = dt.year();
        let start = boundary(y)?;
        let len = boundary(y + 1)? - start;
        let elapsed =
            i128::from(dt.timestamp()) * NS + i128::from(dt.timestamp_subsec_nanos()) - start;
        Ok(Self(
            i128::from(y) * YEAR + (elapsed * YEAR + len / 2) / len,
        ))
    }
    pub fn from_epoch(s: &str) -> Result<Self> {
        Self::from_datetime(datetime(decimal(s, 9)?)?)
    }
    pub fn from_file(path: &Path, ctime: bool) -> Result<Self> {
        let m = path
            .metadata()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let (s, n) = if ctime {
            (m.ctime(), m.ctime_nsec())
        } else {
            (m.mtime(), m.mtime_nsec())
        };
        Self::from_datetime(datetime(i128::from(s) * NS + i128::from(n))?)
    }
    pub fn epoch_ns(self) -> Result<i128> {
        let (start, len) = self.bounds()?;
        Ok(start + (self.0.rem_euclid(YEAR) * len + YEAR / 2) / YEAR)
    }
    pub fn epoch(self) -> Result<String> {
        let s = fixed(self.epoch_ns()?, 9, 9, '.');
        Ok(s.trim_end_matches('0').trim_end_matches('.').to_owned())
    }
    pub fn datetime(self, round: bool) -> Result<DateTime<Utc>> {
        let t = self.epoch_ns()?;
        // A canonical decimal can land up to 16 ns below a whole second.
        let t = if round {
            (t + NS / 2).div_euclid(NS) * NS
        } else if self.0 % 1000 == 0 && t.rem_euclid(NS) >= NS - 16 {
            t + NS - t.rem_euclid(NS)
        } else {
            t
        };
        datetime(t)
    }
    pub fn format(self, digits: usize, sep: char) -> String {
        fixed(self.0, 18, digits, sep)
    }
    pub fn femtoyears(self) -> i128 {
        self.0 / 1000
    }
    pub fn filename(self, path: &Path) -> Result<PathBuf> {
        let mut name = path.file_stem().ok_or("missing filename")?.to_owned();
        name.push(format!("-{}", self.format(15, '.')));
        if let Some(ext) = path.extension() {
            name.push(".");
            name.push(ext);
        }
        Ok(path.with_file_name(name))
    }
}
fn datetime(ns: i128) -> Result<DateTime<Utc>> {
    DateTime::from_timestamp(
        ns.div_euclid(NS)
            .try_into()
            .map_err(|_| "epoch out of range")?,
        ns.rem_euclid(NS) as u32,
    )
    .ok_or("epoch out of range".into())
}

pub enum Zone {
    Local,
    Named(Tz),
    Fixed(FixedOffset),
}
fn offset(s: &str) -> Result<FixedOffset> {
    let v = s.as_bytes();
    if !matches!(v.first(), Some(b'+' | b'-'))
        || !(v.len() == 5 || (v.len() == 6 && v[3] == b':'))
        || !s.is_ascii()
    {
        return Err(format!("invalid offset {s}"));
    }
    let parts = [&s[1..3], &s[s.len() - 2..]];
    if !parts.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit())) {
        return Err(format!("invalid offset {s}"));
    }
    let [h, m] = parts.map(|x| x.parse::<i32>().unwrap());
    if h > 23 || m > 59 {
        return Err(format!("invalid offset {s}"));
    }
    FixedOffset::east_opt((h * 3600 + m * 60) * if v[0] == b'-' { -1 } else { 1 })
        .ok_or("invalid offset".into())
}
impl Zone {
    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "local" => Ok(Self::Local),
            "Z" | "UTC" => Ok(Self::Named(chrono_tz::UTC)),
            _ if s.starts_with(['+', '-']) => Ok(Self::Fixed(offset(s)?)),
            _ => s
                .parse()
                .map(Self::Named)
                .map_err(|_| format!("unknown time zone {s:?}")),
        }
    }
    pub fn at(&self, t: DateTime<Utc>) -> DateTime<FixedOffset> {
        match self {
            Self::Local => t.with_timezone(&Local).fixed_offset(),
            Self::Named(z) => t.with_timezone(z).fixed_offset(),
            Self::Fixed(z) => t.with_timezone(z),
        }
    }
    pub fn wall(&self, t: NaiveDateTime) -> Result<Stardate> {
        let dt = match self {
            Self::Local => Local.from_local_datetime(&t).map(|d| d.to_utc()),
            Self::Named(z) => z.from_local_datetime(&t).map(|d| d.to_utc()),
            Self::Fixed(z) => z.from_local_datetime(&t).map(|d| d.to_utc()),
        };
        match dt {
            LocalResult::Single(t) => Stardate::from_datetime(t),
            LocalResult::None => Err("nonexistent local time".into()),
            LocalResult::Ambiguous(..) => {
                Err("ambiguous local time, specify a numeric offset".into())
            }
        }
    }
    pub fn date(&self, s: &str) -> Result<Stardate> {
        let s = s.trim();
        let (body, zone) = if let Some(v) = s.strip_suffix('Z') {
            (v, Self::parse("UTC")?)
        } else if let Some(i) = s.rfind(['+', '-']).filter(|i| *i >= 10) {
            (&s[..i], Self::Fixed(offset(&s[i..])?))
        } else {
            return self.wall(naive(s)?);
        };
        zone.wall(naive(body)?)
    }
}
fn naive(s: &str) -> Result<NaiveDateTime> {
    let s = s.replace('T', " ");
    if let Ok(d) = NaiveDate::parse_from_str(&s, "%Y-%m-%d") {
        return Ok(d.and_time(chrono::NaiveTime::MIN));
    }
    NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S%.f")
        .or_else(|_| NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M"))
        .map_err(|_| format!("invalid calendar date {s:?}"))
}

pub const UNITS: [(&str, f64); 10] = [
    ("lifespans", 80.),
    ("years", 1.),
    ("months", 1. / 12.),
    ("fortnights", 14. / 365.2425),
    ("weeks", 7. / 365.2425),
    ("days", 1. / 365.2425),
    ("hours", 1. / 8765.82),
    ("minutes", 1. / 525949.2),
    ("seconds", 1. / 31556952.),
    ("milliseconds", 1. / 31556952000.),
];
pub struct Interval(pub Stardate, pub Stardate);
impl Interval {
    pub fn negate(&self) -> Self {
        Self(self.1, self.0)
    }
    pub fn years(&self) -> f64 {
        (self.1 .0 - self.0 .0) as f64 / YEAR as f64
    }
    pub fn human(&self, signed: bool, unit: Option<&str>, digits: Option<usize>) -> Result<String> {
        let y = if signed {
            self.years()
        } else {
            self.years().abs()
        };
        for (label, scale) in UNITS {
            if unit.map_or(label != "fortnights" && y.abs() >= scale, |u| {
                u == label || u == label.trim_end_matches('s')
            }) {
                let x = y / scale;
                let val = match digits {
                    Some(n) => format!("{x:.n$}"),
                    None => x.to_string(),
                };
                return Ok(format!("{val} {label}"));
            }
        }
        if let Some(u) = unit {
            return Err(format!("unknown unit {u}"));
        }
        let s = format!("{:.*e}", digits.unwrap_or(3), y * 31556952.);
        let (m, e) = s.split_once('e').unwrap();
        Ok(format!("{m}e{:+03} seconds", e.parse::<i32>().unwrap()))
    }
}
