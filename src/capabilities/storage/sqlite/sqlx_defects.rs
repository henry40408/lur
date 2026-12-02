//! Two statements that sqlx-sqlite cannot run, and that a script's SQL text can write:
//!
//! - `$0`: sqlx maps the placeholder `$N` to argument `N`, counting from 1, and `N - 1`
//!   underflows while binding. The panic ends the connection's worker thread, and the script's
//!   call can still come back as a success with no rows.
//! - a NUL byte: `SQLite` stops reading the text there and hands back a tail that has not moved,
//!   so sqlx prepares the same empty tail forever and the worker thread spins.
//!
//! [`refuse_sqlx_defects`] turns both into an error before the statement reaches sqlx. It reads
//! the SQL text, because `SQLite` itself accepts `$0` as a named parameter. It is not a security
//! check (that is `lockdown`): it skips what `SQLite`'s tokenizer skips, so valid SQL is left
//! alone. A spelling of `$0` it misses keeps the old panic; it cannot give a wrong answer. `?0`
//! needs no check: `SQLite` rejects it while preparing the statement.

use mlua::Error;

pub(super) fn refuse_sqlx_defects(sql: &str) -> mlua::Result<()> {
    if sql.contains('\0') {
        return Err(Error::runtime(
            "lur.db: SQL text must not contain a NUL byte",
        ));
    }
    if uses_zero_parameter(sql.as_bytes()) {
        return Err(Error::runtime(
            "lur.db: parameter $0 is not supported; numbered parameters start at $1 (or use ?)",
        ));
    }
    Ok(())
}

fn uses_zero_parameter(sql: &[u8]) -> bool {
    let mut i = 0;
    while i < sql.len() {
        i = match sql[i] {
            quote @ (b'\'' | b'"' | b'`') => end_of_quoted(sql, i + 1, quote),
            b'[' => end_of(sql, i + 1, b"]"),
            b'-' if sql[i + 1..].starts_with(b"-") => end_of(sql, i + 2, b"\n"),
            b'/' if sql[i + 1..].starts_with(b"*") => end_of(sql, i + 2, b"*/"),
            // A name is read whole below, so a `$` met here starts a variable.
            b'$' if names_zero(&sql[i + 1..]) => return true,
            b'$' | b'@' | b':' | b'#' => end_of_variable(sql, i),
            _ if sql[i..].starts_with(BYTE_ORDER_MARK) => i + BYTE_ORDER_MARK.len(),
            byte if is_name_character(byte) => end_of_name(sql, i),
            _ => i + 1,
        };
    }
    false
}

/// The index after the first `end` at or after `from`, or the end of the text.
fn end_of(sql: &[u8], from: usize, end: &[u8]) -> usize {
    sql[from..]
        .windows(end.len())
        .position(|window| window == end)
        .map_or(sql.len(), |at| from + at + end.len())
}

/// The index after the closing `quote`; a doubled quote is part of the text.
fn end_of_quoted(sql: &[u8], mut from: usize, quote: u8) -> usize {
    while let Some(at) = sql[from..].iter().position(|&b| b == quote) {
        let at = from + at;
        if sql.get(at + 1) != Some(&quote) {
            return at + 1;
        }
        from = at + 2;
    }
    sql.len()
}

/// The index after the variable that starts at `start`, read as `SQLite`'s tokenizer reads it: name
/// characters, `::`, and, after at least one name character, a TCL-style `(…)` index. The index
/// may hold quotes and comment markers, so it must be skipped whole.
fn end_of_variable(sql: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    let mut name_characters = 0;
    while let Some(&byte) = sql.get(i) {
        if is_name_character(byte) {
            name_characters += 1;
            i += 1;
        } else if byte == b'(' && name_characters > 0 {
            return end_of_tcl_index(sql, i + 1);
        } else if sql[i..].starts_with(b"::") {
            i += 2;
        } else {
            break;
        }
    }
    i
}

/// The index after a TCL-style index body, which runs to whitespace or `)`.
fn end_of_tcl_index(sql: &[u8], from: usize) -> usize {
    let stop = sql[from..]
        .iter()
        .position(|&b| b == b')' || is_space(b))
        .map_or(sql.len(), |at| from + at);
    if sql.get(stop) == Some(&b')') {
        stop + 1
    } else {
        stop
    }
}

/// `SQLite` reads these three bytes as white space where a token starts, and as part of the name
/// inside one. So `$0` after a mark is a variable, and `a<mark>$0` is one identifier.
const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// The index after the identifier or number that starts at `start`. `SQLite` allows `$` after the
/// first character of an identifier.
fn end_of_name(sql: &[u8], start: usize) -> usize {
    sql[start..]
        .iter()
        .position(|&byte| !is_name_character(byte))
        .map_or(sql.len(), |at| start + at)
}

fn is_name_character(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$') || !byte.is_ascii()
}

/// Not `u8::is_ascii_whitespace`, which leaves out the vertical tab.
fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// Whether the digits at the start of `name` are there and all zero, which is
/// what sqlx reads as argument 0 (`$0`, `$00`, `$0abc`).
fn names_zero(name: &[u8]) -> bool {
    let digits = name.iter().take_while(|b| b.is_ascii_digit());
    let mut count = 0;
    for &digit in digits {
        if digit != b'0' {
            return false;
        }
        count += 1;
    }
    count > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_a_zero_numbered_parameter_wherever_it_stands() {
        for sql in [
            "SELECT $0",
            "SELECT $00",
            "SELECT $0abc",
            "SELECT $0(x)",
            "SELECT 1+$0",
            "SELECT '' || $0",
            "SELECT 'a' /* b */, $0",
            "SELECT 1 -- note\n, $0",
            "SELECT \"a\"\"b\", $0",
            "SELECT [a], $0",
            // A TCL-style index runs to `)` or whitespace, so a quote or a comment
            // marker inside it opens nothing.
            "SELECT $1(--), $0",
            "SELECT $1('), $0 --'",
            "SELECT $1(\"), $0 --\"",
            "SELECT $1([), $0 --]",
            "SELECT $1(/*), $0 --*/",
            "SELECT :a('), $0 --'",
            "SELECT @a('), $0 --'",
            "SELECT $a::b('), $0 --'",
            // A byte order mark where a token starts is white space.
            "SELECT \u{FEFF}$0",
            "SELECT (\u{FEFF}\u{FEFF}$0)",
            "SELECT 1, \u{FEFF}$0 AS x",
            "SELECT 'a'\u{FEFF}$0",
        ] {
            assert!(uses_zero_parameter(sql.as_bytes()), "{sql}");
        }
    }

    #[test]
    fn leaves_other_text_alone() {
        for sql in [
            "SELECT $1",
            "SELECT $10",
            "SELECT $name",
            "SELECT $1($0)",
            "SELECT $$0",
            "SELECT ?",
            "SELECT '$0'",
            "SELECT 'it''s $0'",
            "SELECT \"$0\", `$0`, [$0]",
            "SELECT 1 -- $0",
            "SELECT 1 /* $0 */",
            "SELECT a$0 FROM t",
            "SELECT é$0 FROM t",
            "SELECT '$0",
            "SELECT 1 /* $0",
            "SELECT $",
            "SELECT $1(",
            "SELECT \u{FEFF}$1($0) AS v",
            "SELECT a\u{FEFF}$0 FROM t",
        ] {
            assert!(!uses_zero_parameter(sql.as_bytes()), "{sql}");
        }
    }

    #[test]
    fn refuses_a_nul_byte_anywhere() {
        for sql in ["SELECT 1;\0", "SELECT '\0'", "\0"] {
            assert!(refuse_sqlx_defects(sql).is_err(), "{sql:?}");
        }
    }
}
