//! `lur.json` — JSON encode/decode. The one place lur requires UTF-8
//! (base64 binary first). `lur.null` ↔ JSON `null`; `nil` means absent.
//!
//! ## Design notes
//!
//! **`null = "drop"` removes array elements and compacts** rather than leaving holes: a Lua
//! table with holes has an undefined `#`, so `{1, nil, 2}` would break `ipairs`/`#`. The
//! catch is that indices shift; use the default `"keep"` when positions matter. A bare
//! top-level `null` stays `lur.null` (no container to drop it from). Unknown values raise.
//! Compaction can turn `[null]` into an empty table, which `lur.json.encode` writes as `{}`.

use mlua::{Error, Lua, LuaString, Table, Value};
use serde_json::Value as Json;

use super::null;
use crate::capabilities::argcheck;
use crate::host_memory::{Meter, sum_per_byte};
use crate::runtime::{DeadlinePoll, RunError};

pub fn install(lua: &Lua, lur: &Table) -> Result<(), RunError> {
    let json = lua.create_table()?;

    let encode = lua.create_function(|lua, value: Value| {
        let json = lua_to_json(lua, &value)?;
        serde_json::to_string(&json).map_err(|e| Error::runtime(e.to_string()))
    })?;
    json.set("encode", encode)?;

    let decode = lua.create_function(|lua, (text, opts): (Value, Value)| {
        let text: mlua::LuaString = argcheck::arg(
            lua,
            text,
            argcheck::ArgSpec {
                fname: "lur.json.decode",
                n: 1,
                expected: "string",
            },
        )?;
        let drop_null = parse_decode_opts(lua, opts, "lur.json.decode", 2)?;
        let parsed: Json =
            serde_json::from_slice(&text.as_bytes()).map_err(|e| Error::runtime(e.to_string()))?;
        json_to_lua(lua, &parsed, drop_null)
    })?;
    json.set("decode", decode)?;

    lur.set("json", json)?;
    Ok(())
}

/// `opts.null`: `"keep"` (default, JSON `null` becomes `lur.null`) or `"drop"`.
/// Returns whether nulls are dropped. Shared by `lur.json.decode` and `res.json`.
pub(crate) fn parse_decode_opts(
    lua: &Lua,
    opts: Value,
    fname: &str,
    pos: usize,
) -> mlua::Result<bool> {
    let Some(opts) = argcheck::arg::<Option<Table>>(
        lua,
        opts,
        argcheck::ArgSpec {
            fname,
            n: pos,
            expected: "table",
        },
    )?
    else {
        return Ok(false);
    };
    match opts.get::<Value>("null")? {
        Value::Nil => Ok(false),
        Value::String(s) => match &*s.as_bytes() {
            b"keep" => Ok(false),
            b"drop" => Ok(true),
            _ => Err(Error::runtime(format!(
                "{fname}: opts.null must be \"keep\" or \"drop\""
            ))),
        },
        other => Err(Error::runtime(format!(
            "{fname}: opts.null must be \"keep\" or \"drop\", got {}",
            other.type_name()
        ))),
    }
}

/// With `drop_null`, object fields and array elements that are `null` are
/// omitted (arrays compact); a top-level `null` has no container, so it stays.
pub(crate) fn json_to_lua(lua: &Lua, value: &Json, drop_null: bool) -> mlua::Result<Value> {
    match value {
        Json::Null => null::value(lua),
        Json::Bool(b) => Ok(Value::Boolean(*b)),
        Json::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(Value::Integer(i))
            } else {
                // Beyond i64 or fractional.
                Ok(Value::Number(n.as_f64().expect("json number is f64")))
            }
        }
        Json::String(s) => Ok(Value::String(lua.create_string(s)?)),
        Json::Array(items) => {
            let t = lua.create_table()?;
            let mut n = 0i64;
            for item in items {
                if drop_null && item.is_null() {
                    continue;
                }
                n += 1;
                t.raw_set(n, json_to_lua(lua, item, drop_null)?)?;
            }
            Ok(Value::Table(t))
        }
        Json::Object(fields) => {
            let t = lua.create_table()?;
            for (k, v) in fields {
                if drop_null && v.is_null() {
                    continue;
                }
                t.raw_set(lua.create_string(k)?, json_to_lua(lua, v, drop_null)?)?;
            }
            Ok(Value::Table(t))
        }
    }
}

/// Nesting cap for encoding. A cyclic table would otherwise recurse until the
/// native stack overflows and kills the process, so a cycle simply hits this.
const MAX_ENCODE_DEPTH: usize = 128;

/// Ends at the deadline or the VM's host memory budget: a table referenced
/// from many places is written out at each of them, so a small value can
/// describe an enormous document.
pub(crate) fn lua_to_json(lua: &Lua, value: &Value) -> mlua::Result<Json> {
    let mut walk = Walk {
        poll: DeadlinePoll::new(lua),
        meter: Meter::new(lua),
    };
    encode_value(&mut walk, value, 0)
}

/// What copying a value costs, counted as it goes.
struct Walk<'a> {
    poll: DeadlinePoll<'a>,
    meter: Meter<'a>,
}

/// Estimates of what a copied value takes: any value, with its share of the
/// output, and an object's first tree node and each entry after.
const VALUE_BYTES: usize = 40;
const OBJECT_BYTES: usize = 640;
const ENTRY_BYTES: usize = 64;

/// Copies of a string alive at once: in the copied value and in the output.
const TEXT_COPIES: usize = 2;

fn encode_value(walk: &mut Walk<'_>, value: &Value, depth: usize) -> mlua::Result<Json> {
    walk.poll.step()?;
    walk.meter.add(VALUE_BYTES)?;
    match value {
        Value::Nil => Ok(Json::Null),
        Value::Boolean(b) => Ok(Json::Bool(*b)),
        Value::Integer(i) => Ok(Json::Number((*i).into())),
        Value::Number(f) => number_to_json(*f),
        Value::String(s) => copy_text(
            walk,
            s,
            "lur.json.encode: string is not valid UTF-8 (base64-encode binary first)",
        )
        .map(Json::String),
        Value::UserData(_) if null::is_null(value) => Ok(Json::Null),
        Value::Table(t) => {
            if depth >= MAX_ENCODE_DEPTH {
                return Err(Error::runtime(format!(
                    "lur.json.encode: value is cyclic or nested deeper than {MAX_ENCODE_DEPTH} levels"
                )));
            }
            table_to_json(walk, t, depth + 1)
        }
        other => Err(Error::runtime(format!(
            "lur.json.encode: cannot encode a {} value",
            other.type_name()
        ))),
    }
}

/// What escaping adds to `text` written as a JSON string.
#[expect(
    clippy::needless_bitwise_bool,
    reason = "`||` would branch on every byte"
)]
pub(crate) fn escaping(text: &[u8]) -> usize {
    sum_per_byte(text, |byte| {
        let quoted = (byte == b'"') | (byte == b'\\');
        let control = byte < b' ';
        // The controls written as two characters rather than six.
        let short =
            (byte == b'\n') | (byte == b'\r') | (byte == b'\t') | (byte == 0x08) | (byte == 0x0c);
        u8::from(quoted) + 5 * u8::from(control) - 4 * u8::from(short)
    })
}

/// `s` as owned text, or the error `invalid` when it is not UTF-8.
fn copy_text(walk: &mut Walk<'_>, s: &LuaString, invalid: &str) -> mlua::Result<String> {
    let bytes = s.as_bytes();
    walk.poll.check_before_long(bytes.len())?;
    walk.meter
        .add(TEXT_COPIES * bytes.len() + escaping(&bytes))?;
    match std::str::from_utf8(&bytes) {
        Ok(text) => Ok(text.to_owned()),
        Err(_) => Err(Error::runtime(invalid)),
    }
}

/// Whole-number floats encode as integers (`1`, not `1.0`).
fn number_to_json(f: f64) -> mlua::Result<Json> {
    if !f.is_finite() {
        return Err(Error::runtime(
            "lur.json.encode: cannot encode NaN or infinity",
        ));
    }
    if f.fract() == 0.0 && f >= i64::MIN as f64 && f < i64::MAX as f64 {
        return Ok(Json::Number((f as i64).into()));
    }
    serde_json::Number::from_f64(f)
        .map(Json::Number)
        .ok_or_else(|| Error::runtime("lur.json.encode: number is not representable in JSON"))
}

/// Array iff the keys are exactly `1..#t`; otherwise (and when empty) an object.
fn table_to_json(walk: &mut Walk<'_>, t: &Table, depth: usize) -> mlua::Result<Json> {
    if is_sequence(t)? {
        return encode_array(walk, t, depth);
    }
    encode_object(walk, t, depth)
}

/// True when the table is non-empty and its keys are exactly `1..#t`.
fn is_sequence(t: &Table) -> mlua::Result<bool> {
    let len = t.raw_len();
    let mut count = 0usize;
    let mut in_sequence = true;
    for pair in t.clone().pairs::<Value, Value>() {
        let (k, _) = pair?;
        count += 1;
        // Distinct keys, all in `1..=len`, and `count == len` ⇒ exactly `1..#t`.
        // A bare count check is fooled by a hole plus an out-of-range key.
        let idx = match k {
            Value::Integer(i) => Some(i as f64),
            Value::Number(n) => Some(n),
            _ => None,
        };
        if !idx.is_some_and(|n| n.fract() == 0.0 && n >= 1.0 && n <= len as f64) {
            in_sequence = false;
        }
    }

    Ok(len > 0 && in_sequence && count == len)
}

fn encode_array(walk: &mut Walk<'_>, t: &Table, depth: usize) -> mlua::Result<Json> {
    let len = t.raw_len();
    let mut arr = Vec::with_capacity(len);
    for i in 1..=len {
        arr.push(encode_value(walk, &t.raw_get::<Value>(i as i64)?, depth)?);
    }
    Ok(Json::Array(arr))
}

fn encode_object(walk: &mut Walk<'_>, t: &Table, depth: usize) -> mlua::Result<Json> {
    let mut map = serde_json::Map::new();
    for pair in t.clone().pairs::<Value, Value>() {
        let (k, v) = pair?;
        let key = match &k {
            Value::String(s) => copy_text(walk, s, "lur.json.encode: object key is not UTF-8")?,
            _ => {
                return Err(Error::runtime(
                    "lur.json.encode: object keys must be strings",
                ));
            }
        };
        walk.meter.add(if map.is_empty() {
            OBJECT_BYTES
        } else {
            ENTRY_BYTES
        })?;
        map.insert(key, encode_value(walk, &v, depth)?);
    }
    Ok(Json::Object(map))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::lua_past_deadline;

    #[test]
    fn escaping_is_what_writing_a_string_adds() {
        let text: String = (0..128u8).map(char::from).cycle().take(1000).collect();
        let written = serde_json::to_string(&text).unwrap();
        assert_eq!(escaping(text.as_bytes()), written.len() - 2 - text.len());
    }

    #[test]
    fn encoding_gives_up_past_the_deadline() {
        let lua = lua_past_deadline();
        let err = lua_to_json(&lua, &Value::Boolean(true)).unwrap_err();
        assert!(err.to_string().contains("deadline exceeded"), "{err}");
    }
}
