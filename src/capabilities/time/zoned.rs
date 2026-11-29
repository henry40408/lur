//! Timezone-aware formatting and lenient parsing for `lur.time`.

use jiff::civil::{DateTime, Time};
use jiff::fmt::strtime::{BrokenDownTime, Config, PosixCustom};
use jiff::fmt::temporal::DateTimePrinter;
use jiff::tz::{AmbiguousOffset, Offset, TimeZone};
use jiff::{Timestamp, ZonedDateTime};
use mlua::{Error, Lua, Table, Value};

use crate::capabilities::argcheck;
use crate::runtime::RunError;

/// A timezone: UTC, a fixed offset (`+08:00`), or an IANA name (`Asia/Taipei`).
fn parse_zone(text: &str) -> Result<TimeZone, String> {
    if text.eq_ignore_ascii_case("utc") || text == "Z" {
        return Ok(TimeZone::UTC);
    }
    if let Some(off) = parse_offset(text) {
        return Ok(TimeZone::fixed(off));
    }
    TimeZone::get(text)
        .map_err(|_e| format!("unknown timezone '{text}' (use an IANA name or +HH:MM)"))
}

fn at(zone: &TimeZone, ms: i64) -> Result<ZonedDateTime, String> {
    let ts = Timestamp::from_millisecond(ms).map_err(|e| format!("timestamp out of range: {e}"))?;
    Ok(ts.to_zoned_datetime(zone.clone()))
}

/// Interpret a wall-clock time in this zone; the earlier instant wins in a
/// DST overlap, and a nonexistent (gap) time is an error.
fn resolve(zone: &TimeZone, civil: DateTime) -> Result<i64, String> {
    let ambiguous = zone.to_ambiguous_timestamp(civil);
    if matches!(ambiguous.offset(), AmbiguousOffset::Gap { .. }) {
        return Err(format!(
            "local time '{civil}' does not exist in this timezone"
        ));
    }
    ambiguous
        .earlier()
        .map(Timestamp::as_millisecond)
        .map_err(|e| e.to_string())
}

/// `+08:00`, `-0500`, `+08`.
fn parse_offset(text: &str) -> Option<Offset> {
    let (sign, rest) = match text.as_bytes().first()? {
        b'+' => (1, &text[1..]),
        b'-' => (-1, &text[1..]),
        _ => return None,
    };
    let digits: String = rest.chars().filter(|c| *c != ':').collect();
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (h, m) = match digits.len() {
        2 => (digits.parse::<i32>().ok()?, 0),
        4 => (
            digits[..2].parse::<i32>().ok()?,
            digits[2..].parse::<i32>().ok()?,
        ),
        _ => return None,
    };
    if h >= 24 || m >= 60 {
        return None;
    }
    Offset::from_seconds(sign * (h * 3600 + m * 60)).ok()
}

fn str_arg(lua: &Lua, value: Value, fname: &str, n: usize) -> mlua::Result<String> {
    let s: mlua::LuaString = argcheck::arg(
        lua,
        value,
        argcheck::ArgSpec {
            fname,
            n,
            expected: "string",
        },
    )?;
    s.to_str()
        .map(|s| s.to_string())
        .map_err(|e| Error::runtime(format!("{fname}: {e}")))
}

/// Optional timezone argument; `nil` means UTC.
fn zone_arg(lua: &Lua, value: Value, fname: &str, n: usize) -> mlua::Result<TimeZone> {
    if matches!(value, Value::Nil) {
        return Ok(TimeZone::UTC);
    }
    let s = str_arg(lua, value, fname, n)?;
    parse_zone(&s).map_err(|e| Error::runtime(format!("{fname}: {e}")))
}

fn ms_arg(value: Value, fname: &str) -> mlua::Result<i64> {
    argcheck::integer_arg(value, fname, 1)?
        .ok_or_else(|| Error::runtime(format!("{fname}: argument #1 must be integer, got nil")))
}

/// Wall-clock layouts tried by `parse` without a format, in order; results are
/// interpreted in the caller's zone.
const NAIVE_DATETIME: &[&str] = &[
    "%Y-%m-%dT%H:%M:%S%.f",
    "%Y-%m-%d %H:%M:%S%.f",
    "%Y-%m-%dT%H:%M",
    "%Y-%m-%d %H:%M",
    "%Y/%m/%d %H:%M:%S",
    "%Y/%m/%d %H:%M",
];
const NAIVE_DATE: &[&str] = &["%Y-%m-%d", "%Y/%m/%d"];

/// `%c`/`%x` keep the C-locale output (`Tue Nov 14 22:13:20 2023`).
fn strftime(zdt: &ZonedDateTime, fmt: &str) -> Result<String, String> {
    let config = Config::new().custom(PosixCustom::new());
    BrokenDownTime::from(zdt)
        .to_string_with_config(&config, fmt)
        .map_err(|e| format!("invalid format '{fmt}': {e}"))
}

/// jiff only reports a bad directive while formatting or parsing, so format a
/// fixed instant to tell a script bug (bad `fmt`) from bad data.
fn check_format(fmt: &str) -> Result<(), String> {
    strftime(&Timestamp::UNIX_EPOCH.to_zoned_datetime(TimeZone::UTC), fmt).map(|_s| ())
}

/// Directives jiff can format but never parse.
const FORMAT_ONLY: &[char] = &['c', 'q', 'r', 'X', 'x', 'Z'];

/// The letter of each directive in `fmt`, past any flag, width, or colons.
fn directive_letters(fmt: &str) -> Vec<char> {
    fmt.replace("%%", "")
        .split('%')
        .skip(1)
        .filter_map(|rest| rest.chars().find(|c| !"-_^#:.0123456789".contains(*c)))
        .collect()
}

/// A `fmt` that can never match is a script bug, so `try_parse` raises on it too.
fn check_parse_format(fmt: &str) -> Result<(), String> {
    check_format(fmt)?;
    match directive_letters(fmt)
        .into_iter()
        .find(|letter| FORMAT_ONLY.contains(letter))
    {
        Some(letter) => Err(format!(
            "invalid format '{fmt}': %{letter} can format a date but cannot parse one"
        )),
        None => Ok(()),
    }
}

/// jiff's `%z` takes `+0800` only; scraped dates often carry `+08:00`, so a
/// failed parse is retried with `%:z`.
fn parse_fields(text: &str, fmt: &str) -> Result<BrokenDownTime, jiff::Error> {
    BrokenDownTime::parse(fmt, text).or_else(|first_error| {
        let with_colon: Vec<String> = fmt
            .split("%%")
            .map(|part| part.replace("%z", "%:z"))
            .collect();
        BrokenDownTime::parse(with_colon.join("%%"), text).map_err(|_e| first_error)
    })
}

/// The wall-clock time in `tm`; a date alone is midnight.
fn civil_time(tm: &BrokenDownTime) -> Result<DateTime, jiff::Error> {
    tm.to_datetime()
        .or_else(|_e| Ok(tm.to_date()?.to_datetime(Time::midnight())))
}

fn parse_with_format(text: &str, fmt: &str, zone: &TimeZone) -> Result<i64, String> {
    check_parse_format(fmt)?;
    let no_match = |e: jiff::Error| format!("'{text}' does not match format '{fmt}': {e}");
    let tm = parse_fields(text, fmt).map_err(no_match)?;
    if let Ok(ts) = tm.to_timestamp() {
        return Ok(ts.as_millisecond());
    }
    let civil = civil_time(&tm).map_err(no_match)?;
    match tm.iana_time_zone() {
        Some(name) => resolve(&parse_zone(name)?, civil),
        None => resolve(zone, civil),
    }
}

/// Zone names RFC 2822 defines, plus `UTC`. Single letters (its military zones)
/// are left to jiff.
const RFC2822_ZONES: &[&str] = &[
    "UT", "UTC", "GMT", "EST", "EDT", "CST", "CDT", "MST", "MDT", "PST", "PDT",
];

/// The alphabetic zone ending an RFC 2822 date once `(…)` comments are dropped,
/// upper-cased; empty for a numeric zone.
fn rfc2822_zone_name(text: &str) -> String {
    let mut bare = String::new();
    let mut depth = 0_u32;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            '\\' if depth > 0 => {
                chars.next();
            }
            _ if depth == 0 => bare.push(c),
            _ => {}
        }
    }
    let bare = bare.trim_end();
    let name_start = bare
        .trim_end_matches(|c: char| c.is_ascii_alphabetic())
        .len();
    bare[name_start..].to_ascii_uppercase()
}

/// jiff reads an unknown zone name (`CET`) as UTC, silently wrong by its
/// offset, so such a date is rejected.
fn rfc2822_ms(text: &str, parsed: &ZonedDateTime) -> Result<i64, String> {
    let zone = rfc2822_zone_name(text);
    if zone.len() > 1 && !RFC2822_ZONES.contains(&zone.as_str()) {
        return Err(format!(
            "unknown time zone '{zone}' in '{text}' (use a numeric offset such as +0100)"
        ));
    }
    Ok(parsed.timestamp().as_millisecond())
}

fn parse_lenient(text: &str, zone: &TimeZone) -> Result<i64, String> {
    if let Ok(ts) = text.parse::<Timestamp>() {
        return Ok(ts.as_millisecond());
    }
    if let Ok(parsed) = jiff::fmt::rfc2822::parse(text) {
        return rfc2822_ms(text, &parsed);
    }
    if let Ok(t) = httpdate::parse_http_date(text)
        && let Ok(d) = t.duration_since(std::time::UNIX_EPOCH)
    {
        return Ok(d.as_millis() as i64);
    }
    for fmt in NAIVE_DATETIME.iter().chain(NAIVE_DATE) {
        if let Ok(civil) = BrokenDownTime::parse(fmt, text).and_then(|tm| civil_time(&tm)) {
            return resolve(zone, civil);
        }
    }
    Err(format!("unrecognized date '{text}'; pass a format"))
}

/// RFC 3339 with milliseconds, `Z` for a zero offset.
fn rfc3339_millis(zdt: &ZonedDateTime) -> String {
    let printer = DateTimePrinter::new().precision(Some(3));
    let ts = zdt.timestamp();
    if zdt.offset() == Offset::UTC {
        return printer.timestamp_to_string(&ts);
    }
    printer.timestamp_with_offset_to_string(&ts, zdt.offset())
}

pub fn install(lua: &Lua, time: &Table) -> Result<(), RunError> {
    build(lua, time).map_err(RunError::from)
}

fn build(lua: &Lua, time: &Table) -> mlua::Result<()> {
    time.set("format_rfc3339", format_rfc3339_fn(lua)?)?;
    time.set("format_rfc2822", format_rfc2822_fn(lua)?)?;
    time.set("format", format_fn(lua)?)?;
    time.set("parse_rfc2822", parse_rfc2822_fn(lua)?)?;
    time.set("parse", parse_fn(lua)?)?;
    time.set("try_parse", try_parse_fn(lua)?)?;
    Ok(())
}

fn format_rfc3339_fn(lua: &Lua) -> mlua::Result<mlua::Function> {
    lua.create_function(|lua, (ms, tz): (Value, Value)| {
        let f = "lur.time.format_rfc3339";
        let zone = zone_arg(lua, tz, f, 2)?;
        let zdt = at(&zone, ms_arg(ms, f)?).map_err(|e| Error::runtime(format!("{f}: {e}")))?;
        Ok(rfc3339_millis(&zdt))
    })
}

fn format_rfc2822_fn(lua: &Lua) -> mlua::Result<mlua::Function> {
    lua.create_function(|lua, (ms, tz): (Value, Value)| {
        let f = "lur.time.format_rfc2822";
        let zone = zone_arg(lua, tz, f, 2)?;
        let zdt = at(&zone, ms_arg(ms, f)?).map_err(|e| Error::runtime(format!("{f}: {e}")))?;
        jiff::fmt::rfc2822::to_string(&zdt).map_err(|e| Error::runtime(format!("{f}: {e}")))
    })
}

/// `format(ms, fmt, tz?)` — strftime.
fn format_fn(lua: &Lua) -> mlua::Result<mlua::Function> {
    lua.create_function(|lua, (ms, fmt, tz): (Value, Value, Value)| {
        let f = "lur.time.format";
        let fmt = str_arg(lua, fmt, f, 2)?;
        let zone = zone_arg(lua, tz, f, 3)?;
        check_format(&fmt).map_err(|e| Error::runtime(format!("{f}: {e}")))?;
        let zdt = at(&zone, ms_arg(ms, f)?).map_err(|e| Error::runtime(format!("{f}: {e}")))?;
        strftime(&zdt, &fmt).map_err(|e| Error::runtime(format!("{f}: {e}")))
    })
}

fn parse_rfc2822_fn(lua: &Lua) -> mlua::Result<mlua::Function> {
    lua.create_function(|lua, text: Value| {
        let f = "lur.time.parse_rfc2822";
        let text = str_arg(lua, text, f, 1)?;
        let text = text.trim();
        jiff::fmt::rfc2822::parse(text)
            .map_err(|e| e.to_string())
            .and_then(|parsed| rfc2822_ms(text, &parsed))
            .map_err(|e| Error::runtime(format!("{f}: {e}")))
    })
}

/// `parse(text, fmt?, tz?)` — with `fmt` it is strptime; without, the common
/// machine formats then a few scraped-site layouts. A wall-clock time with no
/// offset is read in `tz` (default UTC).
fn parse_fn(lua: &Lua) -> mlua::Result<mlua::Function> {
    lua.create_function(|lua, (text, fmt, tz): (Value, Value, Value)| {
        let f = "lur.time.parse";
        let text = str_arg(lua, text, f, 1)?;
        let text = text.trim();
        let zone = zone_arg(lua, tz, f, 3)?;
        let result = match fmt {
            Value::Nil => parse_lenient(text, &zone),
            other => parse_with_format(text, &str_arg(lua, other, f, 2)?, &zone),
        };
        result.map_err(|e| Error::runtime(format!("{f}: {e}")))
    })
}

/// `try_parse(text, fmt?, tz?)` — `parse`, but unparseable text (or a `nil`
/// text, as from a missing node) gives `nil`. A bad `fmt`/`tz` still raises.
fn try_parse_fn(lua: &Lua) -> mlua::Result<mlua::Function> {
    lua.create_function(|lua, (text, fmt, tz): (Value, Value, Value)| {
        let f = "lur.time.try_parse";
        let zone = zone_arg(lua, tz, f, 3)?;
        let fmt = match fmt {
            Value::Nil => None,
            other => {
                let fmt = str_arg(lua, other, f, 2)?;
                check_parse_format(&fmt).map_err(|e| Error::runtime(format!("{f}: {e}")))?;
                Some(fmt)
            }
        };
        if matches!(text, Value::Nil) {
            return Ok(None);
        }
        let text = str_arg(lua, text, f, 1)?;
        let text = text.trim();
        let result = match fmt {
            None => parse_lenient(text, &zone),
            Some(fmt) => parse_with_format(text, &fmt, &zone),
        };
        Ok(result.ok())
    })
}

#[cfg(test)]
mod tests {
    use super::parse_offset;

    #[test]
    fn offsets_parse_with_and_without_colon() {
        assert_eq!(parse_offset("+08:00").unwrap().seconds(), 8 * 3600);
        assert_eq!(parse_offset("-0530").unwrap().seconds(), -(5 * 3600 + 1800));
        assert_eq!(parse_offset("+08").unwrap().seconds(), 8 * 3600);
        assert!(parse_offset("+8").is_none());
        assert!(parse_offset("+08:60").is_none());
        assert!(parse_offset("Asia/Taipei").is_none());
    }
}
