use chrono::{Datelike, SecondsFormat, Timelike, Utc};
use clap::{ArgGroup, Parser};
use dialoguer::Input;
use stardate::{Interval, Result, Stardate, Zone};
use std::{
    ffi::CString,
    io::{self, Write},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

const VERSION: &str = "2026.969349727295821";

#[derive(Parser)]
#[command(about="Convert between decimal UTC years, calendar dates and Unix time.",
 group(ArgGroup::new("input").args(["date","epoch","mtime","ctime","interactive"])),
 group(ArgGroup::new("output").args(["localtime","iso8601","rfc2822","dts","to_epoch","femtoyears","filename","rename","interval"])),
 group(ArgGroup::new("precision").args(["short","medium","digits"])),
 group(ArgGroup::new("sep").args(["hyphen","underscore","separator"])),
 after_help="With no input, use the current instant. Positional values accept stardates or ISO dates.\nExamples:\n  stardate --date 2026-06-10T14:30:00.5-0700 --nl\n  stardate --iso8601 --tz America/Los_Angeles 2026.5\n  stardate --diff --signed --unit days 2026.5 2026\n  stardate --filename photo.jpg --use-ctime")]
struct Cli {
    /// Print the original executable's stardate at the final edit
    #[arg(long, short = 'V', exclusive = true)]
    version: bool,
    /// ISO date or datetime (midnight if time is omitted)
    #[arg(long)]
    date: Option<String>,
    /// Unix seconds with up to nine fractional digits
    #[arg(long, allow_hyphen_values = true)]
    epoch: Option<String>,
    /// Prompt for date and time fields
    #[arg(long)]
    interactive: bool,
    /// Default interactive time to noon
    #[arg(long, requires = "interactive")]
    round: bool,
    /// Read file modification time
    #[arg(long)]
    mtime: Option<PathBuf>,
    /// Read inode status change time
    #[arg(long)]
    ctime: Option<PathBuf>,
    /// IANA name, local, Z, or ±HH:MM / ±HHMM (default TZ or UTC)
    #[arg(long, allow_hyphen_values = true)]
    tz: Option<String>,
    /// Show a descriptive calendar time in the selected zone
    #[arg(long)]
    localtime: bool,
    /// ISO 8601, rounded to nearest second
    #[arg(long)]
    iso8601: bool,
    /// RFC 2822, rounded to nearest second
    #[arg(long)]
    rfc2822: bool,
    /// Compact UTC timestamp YYYYMMDD_HHMMSSZ
    #[arg(long)]
    dts: bool,
    /// Output Unix seconds
    #[arg(long)]
    to_epoch: bool,
    /// Output integer femtoyears (truncate toward zero)
    #[arg(long)]
    femtoyears: bool,
    /// Use 3 decimal places
    #[arg(long)]
    short: bool,
    /// Use 6 decimal places
    #[arg(long)]
    medium: bool,
    /// Decimal places (0–1000, 18 stored stardate places)
    #[arg(long,value_parser=clap::value_parser!(u16).range(0..=1000))]
    digits: Option<u16>,
    /// Replace the decimal point with a hyphen
    #[arg(long)]
    hyphen: bool,
    /// Replace the decimal point with an underscore
    #[arg(long)]
    underscore: bool,
    /// Custom decimal separator
    #[arg(long, allow_hyphen_values = true)]
    separator: Option<char>,
    /// Terminate scalar output with a newline
    #[arg(long)]
    nl: bool,
    /// Show absolute difference of two values
    #[arg(long, conflicts_with_all = ["localtime","iso8601","rfc2822","dts","to_epoch","femtoyears","filename","rename"])]
    diff: bool,
    /// Show both endpoints and signed span (default 3 places)
    #[arg(long)]
    interval: bool,
    /// Keep the sign of stop minus start
    #[arg(long)]
    signed: bool,
    /// Force lifespans, years, months, fortnights, weeks, days, hours, minutes, seconds or milliseconds
    #[arg(long)]
    unit: Option<String>,
    /// Preview timestamped path (default mtime, accepts explicit input)
    #[arg(long, value_name = "PATH")]
    filename: Option<PathBuf>,
    /// Rename a regular file without overwriting (default mtime)
    #[arg(long, value_name = "PATH")]
    rename: Option<PathBuf>,
    /// Use status change time for --filename or --rename
    #[arg(long)]
    use_ctime: bool,
    /// One or more stardates or ISO dates, two for intervals
    #[arg(
        value_name = "VALUE",
        conflicts_with = "input",
        allow_negative_numbers = true
    )]
    args: Vec<String>,
}

fn prompt(label: &str, default: String) -> Result<String> {
    Input::<String>::new()
        .with_prompt(label)
        .default(default)
        .interact_text()
        .map_err(|e| e.to_string())
}
fn interactive(name: &mut String, z: &mut Zone, noon: bool) -> Result<Stardate> {
    loop {
        *name = prompt("Time zone", name.clone())?;
        *z = Zone::parse(name)?;
        let d = z.at(Utc::now());
        let mut values = vec![];
        for (label, v) in [
            ("Year", d.year() as u32),
            ("Month", d.month()),
            ("Day", d.day()),
            ("Hour", if noon { 12 } else { d.hour() }),
            ("Minute", if noon { 0 } else { d.minute() }),
            ("Second", if noon { 0 } else { d.second() }),
        ] {
            values.push(prompt(label, v.to_string())?);
        }
        let s = format!(
            "{}-{}-{} {}:{}:{}",
            values[0], values[1], values[2], values[3], values[4], values[5]
        );
        match z.date(&s) {
            Ok(t) => {
                println!("{}", describe(t, z, name)?);
                return Ok(t);
            }
            Err(e) => eprintln!("{e}, please try again"),
        }
    }
}
fn describe(sd: Stardate, z: &Zone, name: &str) -> Result<String> {
    let t = z.at(sd.datetime(false)?);
    Ok(format!(
        "{} in {} {})",
        t.format("%Y-%m-%d %H:%M:%S (%A, %B %-d, %Y"),
        name,
        t.format("%:z")
    ))
}
fn parse(s: &str, z: &Zone) -> Result<Stardate> {
    if s.as_bytes().get(4) == Some(&b'-') && s.as_bytes().get(7) == Some(&b'-') {
        z.date(s)
    } else {
        Stardate::parse(s)
    }
}
fn rename(src: &Path, dst: &Path) -> Result<()> {
    if !src.symlink_metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("can only rename regular files".into());
    }
    let a = CString::new(src.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
    let b = CString::new(dst.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
    // SAFETY: both NUL-terminated paths remain alive for the syscall.
    let rc = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if rc != 0 {
        return Err(format!(
            "cannot rename {} to {}: {}",
            src.display(),
            dst.display(),
            io::Error::last_os_error()
        ));
    }
    Ok(())
}
fn run(c: Cli) -> Result<()> {
    if c.version {
        println!("{VERSION}");
        return Ok(());
    }
    let mut name =
        c.tz.clone()
            .or_else(|| std::env::var("TZ").ok())
            .unwrap_or("UTC".into());
    let mut z = Zone::parse(&name)?;
    let digits = if c.short {
        Some(3)
    } else if c.medium {
        Some(6)
    } else {
        c.digits.map(usize::from)
    };
    let sep = if c.hyphen {
        '-'
    } else if c.underscore {
        '_'
    } else {
        c.separator.unwrap_or('.')
    };
    let path = c.filename.as_ref().or(c.rename.as_ref());
    if c.use_ctime && path.is_none() {
        return Err("--use-ctime requires --filename or --rename".into());
    }
    if c.diff || c.interval {
        if c.args.len() != 2 {
            return Err("expected two endpoints: START STOP".into());
        }
        let iv = Interval(parse(&c.args[0], &z)?, parse(&c.args[1], &z)?);
        let span = iv.human(
            c.signed || c.interval,
            c.unit.as_deref(),
            digits.or(c.interval.then_some(3)),
        )?;
        if c.interval {
            println!(
                "[{} - {}] ({span})",
                iv.0.format(15, sep),
                iv.1.format(15, sep)
            )
        } else {
            println!("{span}")
        }
        return Ok(());
    }
    if c.signed || c.unit.is_some() {
        return Err("--signed and --unit require --diff or --interval".into());
    }
    let mut items = vec![];
    if let Some(s) = &c.date {
        items.push(z.date(s)?)
    } else if let Some(s) = &c.epoch {
        items.push(Stardate::from_epoch(s)?)
    } else if let Some(p) = c.mtime.as_ref().or(c.ctime.as_ref()) {
        items.push(Stardate::from_file(p, c.ctime.is_some())?)
    } else if c.interactive {
        items.push(interactive(&mut name, &mut z, c.round)?)
    } else {
        for s in &c.args {
            items.push(parse(s, &z)?)
        }
    }
    if let Some(p) = path {
        if items.len() > 1 || (!items.is_empty() && c.use_ctime) {
            return Err("specify one timestamp or use file metadata".into());
        }
        let sd = match items.first() {
            Some(t) => *t,
            None => Stardate::from_file(p, c.use_ctime)?,
        };
        let dst = sd.filename(p)?;
        if c.rename.is_some() {
            rename(p, &dst)?
        }
        let mut out = io::stdout().lock();
        out.write_all(dst.as_os_str().as_bytes())
            .and_then(|_| out.write_all(b"\n"))
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if items.is_empty() {
        items.push(Stardate::from_datetime(Utc::now())?)
    }
    let nl = c.nl || items.len() > 1 || c.localtime || c.iso8601 || c.rfc2822 || c.dts;
    for sd in items {
        let s = if c.to_epoch {
            sd.epoch()?
        } else if c.femtoyears {
            sd.femtoyears().to_string()
        } else if c.localtime {
            describe(sd, &z, &name)?
        } else if c.iso8601 {
            z.at(sd.datetime(true)?)
                .to_rfc3339_opts(SecondsFormat::Secs, true)
        } else if c.rfc2822 {
            z.at(sd.datetime(true)?)
                .format("%a, %-d %b %Y %T %z")
                .to_string()
        } else if c.dts {
            sd.datetime(false)?.format("%Y%m%d_%H%M%SZ").to_string()
        } else {
            sd.format(digits.unwrap_or(15), sep)
        };
        if nl {
            println!("{s}")
        } else {
            print!("{s}")
        }
    }
    Ok(())
}
fn main() {
    if let Err(e) = run(Cli::parse()) {
        eprintln!("stardate: {e}");
        std::process::exit(1)
    }
}
