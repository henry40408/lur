//! Recognises script SQL that would begin or end a transaction. A call carries one statement
//! (it goes over the extended protocol, which refuses a second), so its first words decide.

/// Whether `sql` begins or ends a transaction. Savepoint statements do neither.
pub(super) fn controls_transaction(sql: &str) -> bool {
    let mut rest = sql;
    match next_word(&mut rest).as_str() {
        "abort" | "begin" | "commit" | "end" | "start" => true,
        "prepare" => next_word(&mut rest) == "transaction",
        "rollback" => !targets_savepoint(rest),
        _ => false,
    }
}

/// Whether what follows `ROLLBACK` is `[WORK | TRANSACTION] TO ...`.
fn targets_savepoint(mut rest: &str) -> bool {
    let mut word = next_word(&mut rest);
    if matches!(word.as_str(), "work" | "transaction") {
        word = next_word(&mut rest);
    }
    word == "to"
}

/// Take the next word off `rest`, in lower case; empty when something else comes first.
fn next_word(rest: &mut &str) -> String {
    let sql = skip_trivia(rest);
    let end = sql
        .find(|c: char| c.is_ascii() && !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(sql.len());
    let (word, tail) = sql.split_at(end);
    *rest = tail;
    word.to_ascii_lowercase()
}

/// `sql` without its leading white space, empty statements and comments.
fn skip_trivia(mut sql: &str) -> &str {
    loop {
        sql = sql.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c', ';']);
        if let Some(comment) = sql.strip_prefix("--") {
            sql = comment.find(['\n', '\r']).map_or("", |end| &comment[end..]);
        } else if sql.starts_with("/*") {
            sql = after_block_comment(sql);
        } else {
            return sql;
        }
    }
}

/// What follows the block comment that opens `sql`. Postgres nests them.
fn after_block_comment(sql: &str) -> &str {
    let bytes = sql.as_bytes();
    let mut depth = 0u32;
    let mut at = 0;
    while at + 1 < bytes.len() {
        match &bytes[at..at + 2] {
            b"/*" => {
                depth += 1;
                at += 2;
            }
            b"*/" => {
                depth -= 1;
                at += 2;
                if depth == 0 {
                    return &sql[at..];
                }
            }
            _ => at += 1,
        }
    }
    ""
}

#[cfg(test)]
mod tests {
    use super::controls_transaction;

    #[test]
    fn statements_that_begin_or_end_a_transaction() {
        for sql in [
            "BEGIN",
            "begin isolation level serializable",
            "Start Transaction",
            "COMMIT",
            "COMMIT AND CHAIN",
            "COMMIT PREPARED 'x'",
            "END",
            "abort;",
            "ROLLBACK",
            "ROLLBACK WORK",
            "ROLLBACK AND CHAIN",
            "ROLLBACK PREPARED 'x'",
            "PREPARE TRANSACTION 'x'",
            " ;\t;\x0b\x0c\r\nCOMMIT",
            "-- note\nCOMMIT",
            "-- note\rCOMMIT",
            "/* a /* nested */ comment */COMMIT",
            "commit/* ünicode */",
            "prepare/**/transaction 'x'",
        ] {
            assert!(controls_transaction(sql), "{sql:?}");
        }
    }

    #[test]
    fn other_statements() {
        for sql in [
            "",
            "  ",
            "SELECT 1",
            "SELECT 'commit'",
            "-- COMMIT",
            "/* COMMIT",
            "/* /* */ COMMIT",
            "SAVEPOINT s",
            "RELEASE SAVEPOINT s",
            "ROLLBACK TO s",
            "rollback work to savepoint s",
            "ROLLBACK /* c */ TRANSACTION -- c\n TO s",
            "PREPARE plan AS SELECT 1",
            "commit_log",
            "endé",
            "\"commit\"",
            "(SELECT 1)",
            "é COMMIT",
        ] {
            assert!(!controls_transaction(sql), "{sql:?}");
        }
    }
}
