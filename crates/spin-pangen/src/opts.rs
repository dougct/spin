//! Command-line generation options (Tier 5, T5.0) — a faithful mirror of the C
//! globals SPIN's `main()` parses (`Src/main.c`) before `gensrc()` runs. Every
//! field is C's default *after* option parsing but *before* the model-driven
//! force-offs (`rem_var`/`provided`, `main.c:1449-1450`), which are applied by
//! ANDing in [`crate::facts::ModelFacts::analyze`] — never by overwriting, so the
//! "model wins" precedence (plan §2.2) holds.
//!
//! [`GenOpts::default`] reproduces `spin -a` EXACTLY. The default corpus path
//! ([`crate::generate`]) passes `&GenOpts::default()` to
//! [`crate::generate_with_opts`], so it is byte-identical to the pre-Tier-5 code.
//!
//! **A non-default flag is honored only once its milestone lands and proves it.**
//! Until then [`GenOpts::unsupported`] returns the flag name and
//! [`crate::generate_with_opts`] rejects it with [`crate::Error::Unsupported`] —
//! the surface never emits half-wired bytes (the four pillars: correctness first).

/// Generator flags; field names track the C globals. See the module docs for the
/// force-off precedence and the milestone gating.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenOpts {
    /// `-m` message-loss send codegen (`m_loss`, `main.c:930`; default 0). [T5.2]
    pub m_loss: bool,
    /// `-o4` rendezvous optimization (`rvopt`, `main.c:737`; default 0). [T5.3]
    pub rvopt: bool,
    /// `-S1`=1 / `-S2`=2 separate compilation (`separate`, `main.c:1001`; default 0). [T5.1]
    pub separate: u8,
    /// `-o3` toggles statement merging (`merger`, `main.c:55` default 1, toggled
    /// `:729`). This is the post-CLI BASE; [`crate::facts::ModelFacts::analyze`] ANDs
    /// the model force-offs — a `provided` clause (`main.c:1189-1190`) and a remote-var
    /// ref (`main.c:1450`) each force it off. [T5.4a]
    pub merger: bool,
    /// `-o1` toggles dead-variable dataflow resets (`dataflow`, `main.c:61` default 1,
    /// toggled `:715`); ANDed with the remote-var force-off (`main.c:1449`). [T5.4a]
    pub dataflow: bool,
    /// `-o2` toggles the deadvar auto-hide (`deadvar`, `main.c:55` default 1, `:722`). [T5.4b]
    pub deadvar: bool,
    /// `-o5` toggles case caching (`ccache`, `main.c:56` default 0, `:744`). SCOPED
    /// OUT (T5.4c): the ON path is a genuinely different, unported emitter. Permanently
    /// rejected as unsupported if set.
    pub ccache: bool,
    /// `-o6` pre-6.2 priority codegen (`old_priority_rules`, `main.c:750`; default 0).
    /// SCOPED OUT (T5.4c) — legacy compat, no forward value.
    pub old_priority_rules: bool,
    /// `-o7` clears the default-on implied-semicolon rule (`implied_semis`, `main.c:55`
    /// default 1, `:755`). SCOPED OUT (T5.4c) — a parse-layer change for legacy compat.
    pub implied_semis: bool,
}

impl Default for GenOpts {
    fn default() -> Self {
        // Exactly C's post-parse defaults (`main.c:44-61`): the analysis/optimization
        // flags on, the emit-mode flags off.
        GenOpts {
            m_loss: false,
            rvopt: false,
            separate: 0,
            merger: true,
            dataflow: true,
            deadvar: true,
            ccache: false,
            old_priority_rules: false,
            implied_semis: true,
        }
    }
}

impl GenOpts {
    /// The first flag set to a non-default value that the generator does not yet
    /// implement, or `None` when every non-default flag IS implemented.
    /// [`crate::generate_with_opts`] turns a `Some` into [`crate::Error::Unsupported`]
    /// so a half-wired flag can never emit plausible-but-wrong bytes.
    ///
    /// Each Tier-5 milestone deletes its own line here as it lands (with a probe
    /// proving byte-exactness). The `ccache`/`old_priority_rules`/`implied_semis`
    /// lines are PERMANENT (T5.4c scope-out). At T5.0 only `GenOpts::default()` — the
    /// byte-identical corpus path — is accepted; all six real flags are still gated.
    pub(crate) fn unsupported(&self) -> Option<&'static str> {
        let d = GenOpts::default();
        // `-m` message loss is implemented (T5.2): no gate.
        // `-o4` rvopt is implemented (T5.3): no gate.
        // `-o3` merger / `-o1` dataflow toggles are implemented (T5.4a): no gate.
        // `-o2` deadvar toggle is implemented (T5.4b): no gate.
        // `-S1` (separate compilation, MODEL side) is implemented (T5.1): no gate.
        if self.separate == 2 {
            return Some("-S2 (separate compilation, claim side)"); // T5.1 (S2 pending)
        }
        if self.separate > 2 {
            // Only `-S1`/`-S2` are valid modes (C's Cfile[] has 3 columns, 0/1/2).
            return Some("-S<n>: only -S1 and -S2 are valid");
        }
        if self.ccache != d.ccache {
            return Some("-o5 (case caching)"); // T5.4c — permanent
        }
        if self.old_priority_rules != d.old_priority_rules {
            return Some("-o6 (old priority rules)"); // T5.4c — permanent
        }
        if self.implied_semis != d.implied_semis {
            return Some("-o7 (implied semicolons)"); // T5.4c — permanent
        }
        None
    }
}
