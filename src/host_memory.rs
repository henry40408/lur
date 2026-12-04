//! The cap on memory that native code holds for a VM outside the Luau heap,
//! where Luau's own cap does not see it: parsed HTML and XML documents, the
//! markup written from them, the tree `lur.html.sanitize` works on, and the
//! copies `lur.json.encode`, `lur.feed` and `lur.async` make of a script's
//! tables.
//!
//! ## Design notes
//!
//! - Each VM gets a second budget as large as `--memory` (`0`: none), beside
//!   the Luau heap's, so a VM holds at most about twice `--memory`. Rejected:
//!   taking host bytes out of the Luau cap, which would fail scripts that run
//!   close to it today.
//! - Sizes are estimates from counts and text lengths. Rejected: a tracking
//!   global allocator, which cannot tell which VM an allocation belongs to.
//! - Luau does not collect on account of host bytes: a userdata of a few words
//!   may stand for megabytes. So before refusing, the VM runs a full collection
//!   and gives up its HTML trees, which can be parsed again.
//! - A refusal is `mlua::Error::MemoryError`, which ends the run as the Luau
//!   cap does.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use mlua::Lua;

#[derive(Default)]
struct Ledger {
    /// 0 for none.
    limit: usize,
    used: AtomicUsize,
}

impl Ledger {
    fn try_take(&self, bytes: usize) -> bool {
        self.used
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                used.checked_add(bytes)
                    .filter(|total| self.limit == 0 || *total <= self.limit)
            })
            .is_ok()
    }
}

/// One VM's budget, kept in its app data.
struct HostBudget(Arc<Ledger>);

/// Give `lua` a budget of `limit` bytes; 0 for none.
pub(crate) fn install(lua: &Lua, limit: usize) {
    lua.set_app_data(HostBudget(Arc::new(Ledger {
        limit,
        used: AtomicUsize::new(0),
    })));
}

/// What `lua`'s budget has counted.
#[cfg(test)]
pub(crate) fn used(lua: &Lua) -> usize {
    let budget = lua.app_data_ref::<HostBudget>().expect("a budget");
    budget.0.used.load(Ordering::Relaxed)
}

/// So many bytes' additions still sum in one byte, which lets a processor take
/// them together.
const BYTES_PER_SUM: usize = 32;

/// The total of `added` over `text`, for estimating what escaping it adds.
/// `added` is at most 7, and free of branches to keep long text cheap.
pub(crate) fn sum_per_byte(text: &[u8], added: impl Fn(u8) -> u8) -> usize {
    text.chunks(BYTES_PER_SUM)
        .map(|chunk| usize::from(chunk.iter().map(|&byte| added(byte)).sum::<u8>()))
        .sum()
}

/// Bytes counted against a VM's budget until this is dropped.
pub(crate) struct Charge {
    /// `None` in a state without a budget.
    ledger: Option<Arc<Ledger>>,
    bytes: usize,
}

impl Drop for Charge {
    fn drop(&mut self) {
        if let Some(ledger) = &self.ledger {
            ledger.used.fetch_sub(self.bytes, Ordering::Relaxed);
        }
    }
}

/// A [`Charge`] that a native call builds up as it allocates.
pub(crate) struct Meter<'a> {
    lua: &'a Lua,
    charge: Charge,
}

impl<'a> Meter<'a> {
    pub(crate) fn new(lua: &'a Lua) -> Self {
        let ledger = lua
            .app_data_ref::<HostBudget>()
            .map(|budget| Arc::clone(&budget.0));
        Self {
            lua,
            charge: Charge { ledger, bytes: 0 },
        }
    }

    /// Count `bytes` more, or fail as out of memory. May run a full
    /// collection, so the caller holds no lock a finalizer could want.
    pub(crate) fn add(&mut self, bytes: usize) -> mlua::Result<()> {
        if let Some(ledger) = &self.charge.ledger
            && !ledger.try_take(bytes)
        {
            reclaim_host(self.lua);
            if !ledger.try_take(bytes) {
                return Err(exhausted());
            }
        }
        self.charge.bytes += bytes;
        Ok(())
    }

    /// Count up to `total` bytes in all; less than already counted is a no-op.
    pub(crate) fn grow_to(&mut self, total: usize) -> mlua::Result<()> {
        match total.checked_sub(self.charge.bytes) {
            Some(more) if more > 0 => self.add(more),
            _ => Ok(()),
        }
    }

    pub(crate) fn counted(&self) -> usize {
        self.charge.bytes
    }

    /// What was counted, to be kept as long as the allocations are.
    pub(crate) fn into_charge(self) -> Charge {
        self.charge
    }
}

/// Give back what nothing needs any more.
fn reclaim_host(lua: &Lua) {
    // Twice: what the first pass frees can have been all that kept more alive.
    let _ = lua.gc_collect();
    let _ = lua.gc_collect();
    crate::capabilities::html::forget_trees(lua);
}

fn exhausted() -> mlua::Error {
    mlua::Error::MemoryError("lur: memory limit exceeded outside the Lua heap".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget(limit: usize) -> Lua {
        let lua = Lua::new();
        install(&lua, limit);
        lua
    }

    #[test]
    fn a_dropped_charge_makes_room_again() {
        let lua = budget(100);
        let mut first = Meter::new(&lua);
        first.add(60).unwrap();
        assert!(Meter::new(&lua).add(41).is_err());
        drop(first);
        Meter::new(&lua).add(100).unwrap();
    }

    #[test]
    fn a_refusal_counts_nothing_and_ends_as_out_of_memory() {
        let lua = budget(100);
        let mut meter = Meter::new(&lua);
        meter.grow_to(80).unwrap();
        let err = meter.grow_to(101).unwrap_err();
        assert!(crate::runtime::is_memory_error(&err), "{err}");
        meter.grow_to(100).unwrap();
    }

    #[test]
    fn a_limit_of_zero_or_no_budget_counts_without_refusing() {
        for lua in [budget(0), Lua::new()] {
            Meter::new(&lua).add(usize::MAX / 2).unwrap();
        }
    }
}
