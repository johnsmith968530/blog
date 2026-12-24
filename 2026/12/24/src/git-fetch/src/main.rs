use clap::{Arg, ArgAction, Command as Cli};
use std::env;
use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn short_hostname(name: &str) -> &str {
    name.split('.').next().unwrap_or_default()
}

fn capture(command: &mut Command) -> Result<String> {
    let output = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    if !output.status.success() {
        return Err(format!("{command:?} failed ({}): {}", output.status,
                           String::from_utf8_lossy(&output.stderr).trim()).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn remote_for<'a>(listing: &'a str, source: &str) -> Option<&'a str> {
    listing.lines().find_map(|line| {
        let (name, rest) = line.split_once('\t')?;
        let (url, _) = rest.rsplit_once(' ')?;
        (url == source).then_some(name)
    })
}

// Match Python json.dumps(ensure_ascii=True), including surrogate pairs.
fn quoted(value: &str) -> String {
    let mut out = String::new();
    for unit in serde_json::to_string(value).unwrap().encode_utf16() {
        if unit < 127 {
            out.push(unit as u8 as char);
        } else {
            write!(out, "\\u{unit:04x}").unwrap();
        }
    }
    out
}

fn record(host: &str, stamp: &str, source: &str, target: &str, notes: &[String],
          pretty: bool) -> String {
    let (start, sep, end) = if pretty {
        ("{\n  ", ",\n  ", "\n}")
    } else {
        ("{", ", ", "}")
    };
    let mut fields = [("hostname", host), ("stardate", stamp),
                      ("source_repo", source), ("target_repo", target)]
        .map(|(key, value)| format!("\"{key}\": {}", quoted(value))).to_vec();
    if !notes.is_empty() {
        let items: Vec<_> = notes.iter().map(|s| quoted(s)).collect();
        let array = if pretty {
            format!("[\n    {}\n  ]", items.join(",\n    "))
        } else {
            format!("[{}]", items.join(", "))
        };
        fields.push(format!("\"notes\": {array}"));
    }
    format!("{start}{}{end}", fields.join(sep))
}

fn run() -> Result<()> {
    let hostname = hostname::get()?;
    let host = short_hostname(hostname.to_str().ok_or("Hostname is not UTF-8")?);
    if host.is_empty() {
        return Err("Empty short hostname".into());
    }
    let log = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?)
        .join("Dropbox/2/Data/Logs/git/git-fetch.jsonl");
    if !log.exists() {
        return Err(format!("{} does not exist", log.display()).into());
    }

    let args = Cli::new("git-fetch")
        .about("Fetch from a configured Git remote and log successful fetches.")
        .args_override_self(true)
        .arg(Arg::new("version").long("version").action(ArgAction::SetTrue)
             .help("Print the version number and exit"))
        .arg(Arg::new("target").long("target").required(true).value_name("REPO")
             .help("Local repository to fetch into"))
        .arg(Arg::new("source").long("source").required(true).value_name("URL")
             .help("Exact remote URL or path shown by git remote -v"))
        .arg(Arg::new("note").long("note").action(ArgAction::Append).value_name("TEXT")
             .help("Note to record in the log (can be repeated)"))
        .get_matches();
    let target = args.get_one::<String>("target").unwrap();
    let source = args.get_one::<String>("source").unwrap();
    let notes: Vec<_> = args.get_many::<String>("note").into_iter().flatten().cloned().collect();

    if !std::path::Path::new(target).exists() {
        return Err(format!("Path does not exist: {target}").into());
    }
    let stamp = capture(&mut Command::new("stardate"))?;
    println!("{}", "-".repeat(40));
    let listing = capture(Command::new("git").current_dir(target).args(["remote", "-v"]))?;
    let remote = remote_for(&listing, source).ok_or_else(|| format!("No remote for {source}"))?;
    let status = Command::new("git").current_dir(target).args(["fetch", remote]).status()?;
    if !status.success() {
        println!("\n✗ Fetch failed");
        std::process::exit(1);
    }

    let render = |pretty| record(host, stamp.trim(), source, target, &notes, pretty);
    println!("{}", render(true));
    let line = render(false) + "\n";
    OpenOptions::new().append(true).create(true).open(&log)
        .and_then(|mut file| file.write_all(line.as_bytes()))
        .map_err(|e| format!("Fetch succeeded but logging to {} failed: {e}", log.display()))?;
    println!("\n✓ Fetch complete");
    Ok(())
}

fn main() -> ExitCode {
    if env::args_os().skip(1).any(|arg| arg == "--version") {
        println!("2026.980157432378736");
        return ExitCode::SUCCESS;
    }
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[test]
fn short_names() {
    assert_eq!(short_hostname("dev89"), "dev89");
    assert_eq!(short_hostname("dev90.example.org."), "dev90");
}
