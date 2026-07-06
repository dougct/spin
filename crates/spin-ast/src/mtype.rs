//! `mtype` declarations and their value numbering (`setmtype`/`ismtype`,
//! `sym.c:388-449`). Lives in `spin-ast` — the shared crate — so both the symbol
//! table (`spin-sym`) and the parser's inline expander (which must render an
//! inline-substituted mtype constant by its NUMBER, mirroring C's `ismtyp=0` after
//! substitution) draw the numbering from ONE source of truth.

use crate::{Program, Unit};

/// One `mtype` declaration list (named, or the default `_unnamed_`). Members are
/// stored in value order (`members[0]` has value 1). Each parsed declaration
/// group is appended in reverse source order, so `mtype = {red, green, blue}`
/// gives `blue=1`, `green=2`, `red=3` (matching `setmtype`/`ismtype`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MtypeList {
    pub name: String,
    pub members: Vec<String>,
}

/// The set of all `mtype` lists. Multiple `mtype = {...}` declarations with the
/// same (or default) name concatenate (`setmtype` appends), so the numbering
/// continues across them within one list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MtypeTable {
    pub lists: Vec<MtypeList>,
}

impl MtypeTable {
    pub const UNNAMED: &'static str = "_unnamed_";

    /// Build the whole table from a program's `mtype` declarations, in source
    /// order (`spin-sym` pass 1 / the parser's inline expander both use this).
    pub fn from_program(prog: &Program) -> MtypeTable {
        let mut t = MtypeTable::default();
        for unit in &prog.0 {
            if let Unit::Mtype(m) = unit {
                t.add(m.name.as_deref(), &m.names);
            }
        }
        t
    }

    /// Append one declaration group to the list `name` (default `_unnamed_`),
    /// creating it if needed. Each group is reversed before appending, matching
    /// `setmtype`'s value assignment. A member name already present is skipped, so
    /// no duplicate value slot is created — C shares the first occurrence's Symbol
    /// (`sym.c:436-444`), so `name_of` must never map two values to one name (B4).
    ///
    /// KNOWN DEVIATION (erroneous-input only): C keeps a list *node* per source
    /// occurrence (`spin.y` `nlst`), so a duplicated name (`mtype = {a, b, a}`)
    /// yields an extra `printm` case for the dup — while C also emits a non-fatal
    /// "name appears twice" diagnostic. Here the dup is dropped from the list, so
    /// such a (malformed) model's `printm` would omit that case. No corpus model
    /// declares a duplicate mtype name; keeping list nodes would complicate the
    /// value/position numbering for well-formed lists, so this is left as-is.
    pub fn add(&mut self, name: Option<&str>, members: &[String]) {
        let list_name = name.unwrap_or(Self::UNNAMED);
        let list = match self.lists.iter_mut().find(|l| l.name == list_name) {
            Some(l) => l,
            None => {
                self.lists.push(MtypeList {
                    name: list_name.to_string(),
                    members: Vec::new(),
                });
                self.lists.last_mut().unwrap()
            }
        };
        for m in members.iter().rev() {
            if !list.members.contains(m) {
                list.members.push(m.clone());
            }
        }
        // C `setmtype` fatals when a list exceeds 255 entries (`sym.c:447-449`);
        // spin-ast has no diagnostic sink, so this records the limit in debug.
        debug_assert!(
            list.members.len() <= 255,
            "mtype list exceeds 255 (C fatals)"
        );
    }

    /// The 1-based value of an mtype constant (`sym.c::ismtype`). `None` if not an
    /// mtype constant. Lists are searched **newest-first** (C head-prepends to
    /// `Mtypes`, `sym.c:388-403`), so a name shared across lists resolves to the
    /// newest list (B6). Corpus lists have disjoint names, so order is moot there.
    pub fn value_of(&self, name: &str) -> Option<i32> {
        for list in self.lists.iter().rev() {
            if let Some(i) = list.members.iter().position(|m| m == name) {
                return Some(i as i32 + 1);
            }
        }
        None
    }

    /// The name of the mtype constant with value `v` in list `list_name`
    /// (`sym.c::which_mtype_val`, scoped to one list for `%e`/dumps).
    pub fn name_of(&self, list_name: &str, v: i32) -> Option<&str> {
        if v <= 0 {
            return None; // a valid mtype value is >= 1
        }
        let list = self.lists.iter().find(|l| l.name == list_name)?;
        list.members.get((v - 1) as usize).map(String::as_str)
    }

    /// The list name an mtype constant belongs to (`sym.c::which_mtype`).
    /// Newest-first on overlap, mirroring `value_of` (B6).
    pub fn list_of(&self, name: &str) -> Option<&str> {
        self.lists
            .iter()
            .rev()
            .find(|l| l.members.iter().any(|m| m == name))
            .map(|l| l.name.as_str())
    }
}
