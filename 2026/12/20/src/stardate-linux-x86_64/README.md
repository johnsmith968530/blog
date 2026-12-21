# stardate for Linux AMD64

The bundled executable is in the same directory as this README. Install from here with

    install -Dm755 ./stardate "$HOME/.local/bin/stardate"
    ./stardate --help

Make sure ~/.local/bin is in PATH. No Rust installation is needed to run the executable.
Rebuild on Linux using Rust 1.85 or newer and Cargo with the included lockfile.

    cargo test --locked --release
    cargo build --locked --release
    ./target/release/stardate --version

The CLI version is the output of the previous stardate program just before the last source edit.
It is embedded in src/main.rs so rebuilding does not change it. The Cargo package version is separate.
The reusable conversion and interval code is in src/lib.rs.

## Examples

    stardate --nl
    stardate --date 2026-06-10T14:30:00.123456789-07:00 --digits 18 --nl
    stardate --epoch -0.125 --digits 18 --nl
    stardate --to-epoch 2026.5 --nl
    stardate --localtime --tz local 2026_5
    stardate --iso8601 --tz America/Los_Angeles 2026.5
    stardate --rfc2822 --tz +0530 2026.5
    stardate --dts 2026-5
    stardate --femtoyears 2026.5 --nl
    stardate --digits 8 --separator , 2026.5 --nl
    stardate --diff --signed --unit days 2026.5 2026
    stardate --interval --digits 5 2026-01-01 2026-07-02T12:00Z
    stardate --mtime photo.jpg --nl
    stardate --ctime photo.jpg --nl
    stardate --filename photo.jpg
    stardate --filename photo.jpg --use-ctime
    stardate --filename photo.jpg 2026.5

Use --rename in place of --filename to actually rename a regular file. The default timestamp
is mtime. Linux ctime tracks inode status changes, including renames. Preview before renaming.
The program inserts a 15-place stardate before the last extension and refuses to overwrite.
Only the explicit --rename option modifies files.

## Conventions

* A stardate measures progress through the actual UTC year, including leap days.
  Time zones affect calendar input and display. The default is TZ, then UTC.
  An explicit offset in the input overrides the input zone. Specify a numeric offset
  for ambiguous or nonexistent wall times at daylight-saving transitions.
  Date-only input means midnight. --interactive --round defaults to noon.
* Unix times use decimal seconds, including negative values, with nanosecond precision.
  Stardates use 18 fixed decimal places internally. The default 15 places give about
  31.6 ns per last digit. Use --digits 18 for lossless nanosecond round trips.
  Higher requested stardate precision pads with zeros. --femtoyears truncates.
  ISO and RFC outputs round to the nearest second. DTS and descriptive output
  drop fractional seconds, allowing a 16 ns tolerance below a second for canonical input.
* Like the Racket library, interval units use 365.2425 days per year, 12 equal months
  and 80 years per lifespan. These are approximate elapsed durations. For exact elapsed
  seconds, subtract the two Unix times instead. Unit conversion uses floating point.
  --diff is absolute unless --signed is given. --interval includes signed stop minus start.
  Automatic units skip fortnights and use scientific seconds below one millisecond.
* One numeric result has no trailing newline unless --nl is supplied. Calendar, path,
  version, interval and multiple results are line-oriented.
