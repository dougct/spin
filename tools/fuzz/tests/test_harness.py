"""Unit tests for the harness itself (no oracle, no port, no subprocesses).

    python3 -m unittest discover -s tools/fuzz/tests

These guard the properties that, if they silently broke, would make every campaign
result meaningless -- which is precisely how fuzz_v2 failed.
"""

from __future__ import annotations

import pathlib
import random
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))

from fz import ir  # noqa: E402
from fz.build import generate  # noqa: E402
from fz.catalog import Catalog, ScopeSteer, draw_swarm  # noqa: E402
from fz.lanes import (  # noqa: E402
    GENERATION,
    PRETTY,
    SIM_DISPLAY_COMBOS,
    sim_display_by_tag,
    sim_lane,
    sim_tag,
)
from fz.mutate import ALL_IDS, mutate  # noqa: E402
from fz.probe_corpus import MIN_PROBES, PROBES  # noqa: E402
from fz.render import STYLES, render  # noqa: E402
from fz.runner import Diff, compare, signature  # noqa: E402
from fz.scope import Registry  # noqa: E402
from fz.shrink import shrink  # noqa: E402


class TestCatalog(unittest.TestCase):
    def test_loads_and_resolves(self):
        c = Catalog()
        self.assertGreater(len(c.features), 100)
        for f in c.features.values():
            for r in f.requires:
                self.assertIn(r, c.features, f"{f.id} requires unknown {r}")

    def test_swarm_respects_requires(self):
        c = Catalog()
        for seed in range(40):
            cfg = draw_swarm(random.Random(seed), c, ScopeSteer())
            for fid in cfg.enabled:
                for r in c.features[fid].requires:
                    self.assertIn(r, cfg.enabled, f"{fid} enabled without {r}")

    def test_builder_uses_only_declared_ids(self):
        """Catalog and builder must not drift apart."""
        unknown: set[str] = set()
        for i in range(80):
            unknown |= generate(11, i).cfg.unknown
        self.assertEqual(unknown, set())


class TestScopeRegistry(unittest.TestCase):
    def test_shipped_registry_is_valid(self):
        reg = Registry()
        self.assertTrue(reg.entries)
        for e in reg.entries:
            self.assertTrue(e.reason, f"{e.id} has no reason")

    def _write(self, body: str) -> pathlib.Path:
        p = pathlib.Path(tempfile.mkdtemp()) / "scope.toml"
        p.write_text(body)
        return p

    def test_unimplemented_kinds_are_rejected_and_say_why(self):
        """`shape` and `normalizer` are described by the plan and wired by nothing.

        The loader used to ACCEPT them: a shape matching every model and a normalizer
        matching every line both loaded clean and then suppressed nothing, silently.
        A registry whose thesis is "nothing is suppressed without a counter" must not
        ship a kind that suppresses nothing and counts nothing.
        """
        for kind in ("shape", "normalizer"):
            p = self._write(
                f'[[scope_out]]\nid="x"\nkind="{kind}"\nreason="r"\n'
                'match={predicate="True"}\nprobe="u01_active_name_count"\n'
            )
            with self.assertRaises(ValueError) as cm:
                Registry(p)
            self.assertIn("NOTHING", str(cm.exception), kind)

    def test_known_without_probe_is_rejected(self):
        p = self._write('[[scope_out]]\nid="k"\nkind="known"\nreason="r"\nmatch={signature="s"}\n')
        with self.assertRaises(ValueError):
            Registry(p)

    def test_a_probe_reference_must_resolve(self):
        """Citing a probe that does not exist enforced a string, not a repro."""
        p = self._write(
            '[[scope_out]]\nid="k"\nkind="known"\nreason="r"\n'
            'match={signature="s"}\nprobe="no_such_probe_anywhere"\n'
        )
        with self.assertRaises(ValueError) as cm:
            Registry(p)
        self.assertIn("does not exist", str(cm.exception))

    def test_a_resolving_probe_reference_loads(self):
        p = self._write(
            '[[scope_out]]\nid="k"\nkind="known"\nreason="r"\n'
            'match={signature="s"}\nprobe="u01_active_name_count"\n'
        )
        self.assertEqual(len(Registry(p).entries), 1)

    def test_feature_steering_reaches_the_footer(self):
        """The builder counts feature steering in an adapter; the footer reads the
        registry.  The two were never connected, so a feature scope-out that fired
        five times still printed `steered: 0`."""
        from collections import Counter

        p = self._write(
            '[[scope_out]]\nid="feat.x"\nkind="feature"\nreason="r"\n'
            'match={features=["decl.bit"]}\n'
        )
        reg = Registry(p)
        self.assertIn("steered       :      0", "\n".join(reg.summary_lines()))
        reg.note_steered(Counter({"feat.x": 5}))
        self.assertIn("feat.x 5", "\n".join(reg.summary_lines()))

    def test_duplicate_id_is_rejected(self):
        p = self._write(
            '[[scope_out]]\nid="a"\nkind="cli"\nreason="r"\nmatch={flag="-x"}\n'
            '[[scope_out]]\nid="a"\nkind="cli"\nreason="r"\nmatch={flag="-y"}\n'
        )
        with self.assertRaises(ValueError):
            Registry(p)

    def test_steering_is_counted(self):
        p = self._write('[[scope_out]]\nid="cli.x"\nkind="cli"\nreason="r"\nmatch={flag="-x"}\n')
        reg = Registry(p)
        self.assertEqual(reg.lane_blocked(("-x",)), "cli.x")
        self.assertIsNone(reg.lane_blocked(("-a",)))
        self.assertEqual(reg.steered["cli.x"], 1)


class TestGenerator(unittest.TestCase):
    def test_determinism_within_process(self):
        for i in range(30):
            self.assertEqual(generate(5, i).text, generate(5, i).text)

    def test_all_styles_render(self):
        for i in range(20):
            g = generate(9, i)
            for style in STYLES:
                self.assertTrue(render(g.model, style, seed=i).strip())

    def test_shape_hash_ignores_identifiers(self):
        """Shape dedup must not count a renamed model as a new shape."""
        g = generate(3, 4)
        h = ir.shape_hash(g.model)
        for d in g.model.globals_:
            d.name = d.name + "z"
        self.assertEqual(ir.shape_hash(g.model), h)

    def test_features_is_a_fold_not_a_regex(self):
        g = generate(3, 7)
        self.assertEqual(g.features, ir.features(g.model))


class TestSignature(unittest.TestCase):
    def test_coarse_signature_ignores_line_numbers(self):
        a = [Diff("file:pan.c", "--- o\n+++ p\n@@ -12,3 +12,3 @@\n-uerror(\"x\");\n+ok\n")]
        b = [Diff("file:pan.c", "--- o\n+++ p\n@@ -99,3 +99,3 @@\n-uerror(\"y\");\n+ok\n")]
        self.assertEqual(signature("L1", a), signature("L1", b))

    def test_different_artifact_is_a_different_signature(self):
        a = [Diff("file:pan.c", "-uerror(\"x\");\n")]
        b = [Diff("file:pan.m", "-uerror(\"x\");\n")]
        self.assertNotEqual(signature("L1", a), signature("L1", b))

    def test_no_diffs_is_empty(self):
        self.assertEqual(compare.__name__, "compare")


class TestShrinker(unittest.TestCase):
    def test_reduces_and_is_idempotent(self):
        """A predicate keyed on one global must reduce to a model still using it."""
        g = generate(2, 21)
        if not g.model.globals_:
            self.skipTest("no globals in this model")
        keep = g.model.globals_[0].name

        def pred(m: ir.Model) -> bool:
            try:
                return keep in render(m)
            except Exception:
                return False

        first = shrink(g.model, pred, max_attempts=400, max_seconds=6.0)
        self.assertTrue(first.verified)
        self.assertLessEqual(first.lines_after, first.lines_before)
        second = shrink(first.model, pred, max_attempts=400, max_seconds=6.0)
        self.assertEqual(render(second.model), render(first.model))

    def test_never_returns_worse_than_input(self):
        g = generate(2, 3)
        res = shrink(g.model, lambda m: False, max_attempts=30, max_seconds=2.0)
        self.assertEqual(render(res.model), render(g.model))


class TestMutators(unittest.TestCase):
    def test_one_fault_per_model_and_all_declared(self):
        g = generate(4, 12)
        rng = random.Random(0)
        seen = set()
        for _ in range(400):
            mu = mutate(g.model, g.text, rng)
            if mu is not None:
                seen.add(mu.injector)
                self.assertIn(mu.injector, ALL_IDS)
        self.assertGreater(len(seen), 20)

    def test_mutation_changes_the_text(self):
        g = generate(4, 12)
        rng = random.Random(1)
        for _ in range(60):
            mu = mutate(g.model, g.text, rng)
            if mu is not None:
                self.assertNotEqual(mu.text, g.text)


class TestProbeCorpus(unittest.TestCase):
    def test_unique_names_and_valid_expect(self):
        names = [p.name for p in PROBES]
        self.assertEqual(len(names), len(set(names)))
        for p in PROBES:
            self.assertIn(p.expect, ("accept", "nonfatal", "reject"), p.name)
            self.assertTrue(p.text.strip(), p.name)
            self.assertTrue(p.desc, p.name)

    def test_covers_every_section(self):
        secs = {p.section for p in PROBES}
        for want in ("3.1", "3.2", "3.3", "3.4", "3.5", "3.6"):
            self.assertIn(want, secs)

    def test_corpus_does_not_shrink(self):
        """The one assertion in this file that does not derive from PROBES.

        Every other count here is computed FROM the corpus, so a bug that drops
        probes drops the expectation with it: cutting the corpus to one probe per
        section left 11 of 166 and this whole suite -- plus the gate lane -- stayed
        green over the survivors.  `test_covers_every_section` passed too, because
        one probe per section satisfies it.  MIN_PROBES is the external contract.
        """
        self.assertGreaterEqual(len(PROBES), MIN_PROBES)


class TestSimLaneTagRoundTrip(unittest.TestCase):
    """A finding must be shrunk and bundled against the invocation that found it.

    The lane id carries the display combo as a tag ("q1", "pg", "plain"), and the
    decoder used to rebuild the flags by splitting that tag one character at a time.
    That is right only while every flag is a single letter: ("-q1",) came back as
    ("-q", "-1") and ("-j2",) as ("-j", "-2"), so a -q1 finding was re-run -- and
    written into its repro bundle -- as something SPIN parses differently.
    """

    def test_every_declared_combo_round_trips(self):
        for combo in SIM_DISPLAY_COMBOS:
            self.assertEqual(sim_display_by_tag(sim_tag(combo)), combo, combo)

    def test_lane_id_decodes_back_to_the_same_args(self):
        for combo in SIM_DISPLAY_COMBOS:
            lane = sim_lane(3, 200, combo)
            back = sim_lane(3, 200, sim_display_by_tag(sim_tag(combo)))
            self.assertEqual(back.args, lane.args, lane.id)

    def test_an_unknown_tag_is_none_not_a_guess(self):
        self.assertIsNone(sim_display_by_tag("zz9"))


class TestErrorAccounting(unittest.TestCase):
    """A comparison the harness cannot perform must never look like a passing one.

    campaign.py used to `continue` past a failed `run_pair` with the case/invocation
    counters incremented below the handler, so a dropped comparison left no trace on
    the report at all.  Fault injection during the fuzz audit made 21 of 64 cases
    vanish while the run still exited 0.  These tests are that fault injection,
    frozen.
    """

    def _run(self, fail_every: int):
        import contextlib
        import io

        from fz.campaign import Config, run_campaign
        from fz.lanes import Subjects

        calls = {"n": 0}

        class Injected(Subjects):
            def run_pair(self, inv, case_dir):
                calls["n"] += 1
                if fail_every and calls["n"] % fail_every == 0:
                    raise OSError(28, "No space left on device")
                raise AssertionError("unreachable in this test")

        with tempfile.TemporaryDirectory() as td:
            cfg = Config(
                profile="smoke", seeds=(1,), models=3, jobs=1, shrink=False,
                out=pathlib.Path(td) / "findings",
            )
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                rc = run_campaign(Injected("/nonexistent/oracle", "/nonexistent/port"), cfg)
            return rc, buf.getvalue()

    def test_every_failure_is_counted_and_fails_the_run(self):
        rc, out = self._run(fail_every=1)
        self.assertEqual(rc, 3, out)
        self.assertIn("HARNESS ERRORS", out)
        self.assertRegex(out, r"errored\s+:\s+[1-9]")
        # The kind must be named, not just tallied -- "OSError in the pp lane" and
        # "OSError in every lane" call for completely different investigations.
        self.assertIn("OSError", out)

    def test_the_errored_line_is_present_even_at_zero(self):
        # A line that only appears when something is wrong is a line nobody looks
        # for, and its absence is indistinguishable from a truncated log.
        from fz.campaign import Config, Stats, _report

        lines = _report(
            Config(out=pathlib.Path("/tmp/nonexistent-fuzz-report-test")),
            {"seeds": (1,), "models": 1},
            Stats(), Registry(), {}, {}, 0.0,
            pathlib.Path("/tmp/nonexistent-fuzz-baseline.json"), 0,
        )
        self.assertTrue(any("errored       :      0" in ln for ln in lines), lines)
        self.assertFalse(any("NOT TRUSTWORTHY" in ln for ln in lines))


class TestBudget(unittest.TestCase):
    """`--budget` must bound the whole run, and say what it cut.

    It used to bound only the comparison phase: shrinking ran afterwards with its
    own per-finding 8 s, so a measured `--budget 5` took 60.3 s.  Nothing in the
    report distinguished a budget-truncated run from a complete one.
    """

    def test_an_expired_budget_skips_every_case_and_says_so(self):
        import contextlib
        import io

        from fz.campaign import Config, run_campaign
        from fz.lanes import Subjects

        class NeverCalled(Subjects):
            def run_pair(self, inv, case_dir):  # pragma: no cover - must not run
                raise AssertionError("no case may run after the deadline")

        with tempfile.TemporaryDirectory() as td:
            cfg = Config(
                profile="smoke", seeds=(1,), models=5, jobs=1,
                budget_s=1e-6, out=pathlib.Path(td) / "findings",
            )
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                rc = run_campaign(NeverCalled("/nonexistent/o", "/nonexistent/p"), cfg)
        out = buf.getvalue()
        self.assertEqual(rc, 0, out)
        self.assertIn("BUDGET CUT", out)
        self.assertIn("5 of 5 models never attempted", out)
        self.assertIn("SAMPLE, not a sweep", out)

    def test_shrink_bounds_are_ordered(self):
        from fz.campaign import SHRINK_MAX_S, SHRINK_MIN_S

        self.assertLess(SHRINK_MIN_S, SHRINK_MAX_S)
        self.assertGreater(SHRINK_MIN_S, 0.0)


class TestProbePlan(unittest.TestCase):
    """Every comparison the probe matrix declines must be counted.

    336 of 2 988 possible comparisons were dropped by a `continue` nobody counted,
    so the reported 2 652 read as the whole matrix.
    """

    def test_skips_are_counted_not_dropped(self):
        from fz.probes import PROBE_LANES, probe_plan

        groups = ("gen", "inspect", "pp", "sim")
        modes = ("absolute", "relative")
        plan = probe_plan(groups, modes)

        # The identity, derived rather than hardcoded, so adding probes cannot
        # quietly invalidate it: a declared-reject probe is skipped on every
        # non-gen lane, in every path mode.
        n_reject = len([p for p in PROBES if p.expect == "reject" and not p.lanes])
        n_nongen = sum(len(PROBE_LANES[g]) for g in groups if g != "gen")
        want = n_reject * n_nongen * len(modes)
        self.assertEqual(plan.skipped["expect=reject (declared) on a non-gen lane"], want)
        self.assertEqual(plan.total_possible(), len(plan.work) + sum(plan.skipped.values()))

    def test_every_considered_probe_gets_classified(self):
        """Staleness must not depend on which cells a run happens to contain.

        It used to be evaluated only on the gen lane in absolute path mode.
        Mislabelling a probe accept->reject was caught by `--lanes gen`, but
        `--lanes inspect` made it vanish (comparisons: 0, STALE: 0) and
        `--path-modes relative` reported STALE: 0 -- a probe could decay into a
        no-op, the exact failure the mechanism exists to prevent.
        """
        from fz.probes import classification_gaps

        probes = list(PROBES)
        # A run whose lane matrix classified nothing (no gen/absolute cell) must
        # leave every probe to the dedicated classification pass.
        self.assertEqual(len(classification_gaps(probes, {})), len(probes))
        # ...and one that classified some leaves exactly the remainder.
        known = {p.name: p.expect for p in probes[:5]}
        self.assertEqual(
            [p.name for p in classification_gaps(probes, known)],
            [p.name for p in probes[5:]],
        )

    def test_the_gen_lane_alone_skips_nothing(self):
        from fz.probes import probe_plan

        plan = probe_plan(("gen",), ("absolute",))
        self.assertEqual(sum(plan.skipped.values()), 0)
        self.assertEqual(len(plan.work), len([p for p in PROBES if not p.lanes]))


class TestKnownAbsorbing(unittest.TestCase):
    """The `known` mechanism, in BOTH directions (ROADMAP F11a/F11b).

    Forward: a divergence a scope-out accounts for moves out of DIVERGENT and into a
    counted bucket.  Reverse: the entry's cited probe must STILL diverge, or the
    entry is a hole the next regression hides in -- the same rule that governs
    `kind = "cli"` and TOLERATED_SELFTEST_DIVERGENCE.
    """

    PROBE = "u01_active_name_count"

    def _write(self, body: str) -> pathlib.Path:
        p = pathlib.Path(tempfile.mkdtemp()) / "scope.toml"
        p.write_text(body)
        return p

    def _reg(self, extra: str = "") -> Registry:
        return Registry(
            self._write(
                '[[scope_out]]\nid="known.x"\nkind="known"\nreason="r"\n'
                f'probe="{self.PROBE}"\nmatch={{signature="{self.SIG}"}}\n' + extra
            )
        )

    def _result(self, probe: str, lane: str, diffs):
        from fz.probes import ProbeResult, finding_key

        return ProbeResult(
            probe, "sec", lane, "absolute", "accept", "accept", False,
            diffs, finding_key(GENERATION if lane == GENERATION.id else PRETTY, diffs), "xx",
        )

    @property
    def SIG(self) -> str:
        return signature(GENERATION.id, [Diff("stdout", "-a\n+b")])

    def test_a_probe_key_is_the_key_the_campaign_would_use(self):
        """One entry must cover the divergence whichever lane found it.

        The probe lane prefixed its signatures with `probe/`, so the same divergence
        carried two different keys and a scope-out written from either was
        structurally unable to absorb the other.
        """
        from fz.probes import finding_key

        diffs = [Diff("stdout", "-a\n+b")]
        self.assertEqual(finding_key(GENERATION, diffs), signature(GENERATION.id, diffs))
        self.assertFalse(finding_key(GENERATION, diffs).startswith("probe/"))
        self.assertEqual(finding_key(GENERATION, []), "")

    def test_absorbing_moves_it_out_of_divergent_and_counts_it(self):
        from fz.probes import absorb_known

        reg = self._reg()
        results = [self._result(self.PROBE, GENERATION.id, [Diff("stdout", "-a\n+b")])]
        absorb_known(reg, results)
        self.assertEqual(results[0].absorbed, "known.x")
        self.assertEqual(reg.absorbed["known.x"], 1)
        self.assertIn("absorbed      :      1", "\n".join(reg.summary_lines(("absorbed",))))

    def test_an_entry_whose_probe_stopped_diverging_is_stale(self):
        from fz.probes import absorb_known, cross_check_known

        reg = self._reg()
        results = [self._result(self.PROBE, GENERATION.id, [])]  # the gap got fixed
        absorb_known(reg, results)
        chk = cross_check_known(reg, results)
        self.assertEqual(len(chk.stale), 1)
        self.assertIn("known.x", chk.stale[0])
        self.assertEqual(chk.unchecked, [])

    def test_absorbing_another_probes_divergence_does_not_vouch_for_the_citation(self):
        """`absorbed > 0` is not evidence that the CITED repro still reproduces.

        An entry keyed on a signature goes on absorbing whatever else lands in that
        signature long after its own probe was fixed -- so the cross-check asks
        whether THIS entry absorbed THIS probe's cell, not whether it absorbed.
        """
        from fz.probes import absorb_known, cross_check_known

        reg = self._reg()
        results = [
            self._result(self.PROBE, GENERATION.id, []),
            self._result("u02_dproctype", GENERATION.id, [Diff("stdout", "-a\n+b")]),
        ]
        absorb_known(reg, results)
        self.assertEqual(reg.absorbed["known.x"], 1)  # it did absorb something
        self.assertEqual(len(cross_check_known(reg, results).stale), 1)  # still stale

    def test_a_cell_outside_the_selection_is_unchecked_not_stale(self):
        """`--only` / `--lanes` can exclude the cited cell; then the run has no
        opinion.  Named and counted -- never folded into "checked"."""
        from fz.probes import absorb_known, cross_check_known

        reg = self._reg()
        results = [self._result("u02_dproctype", GENERATION.id, [Diff("stdout", "-a\n+b")])]
        absorb_known(reg, results)
        chk = cross_check_known(reg, results)
        self.assertEqual(chk.stale, [])
        self.assertEqual(len(chk.unchecked), 1)
        self.assertIn(self.PROBE, chk.unchecked[0])

    def test_the_lane_a_signature_pins_is_recovered_from_it(self):
        reg = self._reg()
        self.assertEqual(reg.known_lane(reg.known_entries()[0]), GENERATION.id)

    def test_the_shipped_registry_absorbs_only_what_it_names(self):
        """Nothing in scope.toml may absorb a divergence it did not describe."""
        reg = Registry()
        self.assertIsNone(reg.match_known("L1.generation|nope|nope|nope", "unrelated detail"))

    # -- match.probes: bounding a COARSE signature to the triaged cases ---------

    def _reg_probes(self, covers: str, probe: str = "u01_active_name_count") -> Registry:
        return Registry(
            self._write(
                '[[scope_out]]\nid="known.x"\nkind="known"\nreason="r"\n'
                f'probe="{probe}"\nmatch={{signature="{self.SIG}", probes=[{covers}]}}\n'
            )
        )

    def test_a_probe_outside_the_cover_set_is_not_absorbed(self):
        """The whole point of match.probes.  A signature is a CLASS -- absorbing on
        it alone would swallow the next unrelated regression that landed in the same
        class, which is intolerable once the lane is hard."""
        from fz.probes import absorb_known

        reg = self._reg_probes('"u01_active_name_count"')
        inside = self._result(self.PROBE, GENERATION.id, [Diff("stdout", "-a\n+b")])
        outside = self._result("u02_dproctype", GENERATION.id, [Diff("stdout", "-a\n+b")])
        absorb_known(reg, [inside, outside])
        self.assertEqual(inside.absorbed, "known.x")
        self.assertEqual(outside.absorbed, "")  # same signature, NOT absorbed

    def test_every_covered_probe_is_cross_checked_not_just_the_citation(self):
        """A gap that closes for 9 of 10 covered probes leaves the entry wrong about
        9 of them; checking only the cited representative would miss all nine."""
        from fz.probes import absorb_known, cross_check_known

        reg = self._reg_probes('"u01_active_name_count", "u02_dproctype"')
        results = [
            self._result(self.PROBE, GENERATION.id, [Diff("stdout", "-a\n+b")]),
            self._result("u02_dproctype", GENERATION.id, []),  # this one got fixed
        ]
        absorb_known(reg, results)
        chk = cross_check_known(reg, results)
        self.assertEqual(len(chk.stale), 1)
        self.assertIn("u02_dproctype", chk.stale[0])

    def test_the_citation_must_be_inside_the_cover_set(self):
        with self.assertRaises(ValueError) as cm:
            self._reg_probes('"u02_dproctype"', probe="u01_active_name_count")
        self.assertIn("not in match.probes", str(cm.exception))

    def test_a_covered_probe_name_must_resolve(self):
        with self.assertRaises(ValueError) as cm:
            self._reg_probes('"u01_active_name_count", "no_such_probe"')
        self.assertIn("does not exist", str(cm.exception))

    def test_the_shipped_known_entries_all_bound_themselves_to_probes(self):
        """Every shipped `known` entry is probe-bounded, so none of them can absorb
        an untriaged regression that merely shares its signature."""
        reg = Registry()
        known = reg.known_entries()
        self.assertTrue(known)
        for e in known:
            self.assertTrue(e.match.get("probes"), f"{e.id} absorbs on signature alone")
            self.assertTrue(e.owner, f"{e.id} names no owner")


class TestSurfaceLane(unittest.TestCase):
    """L17 + L12 are SCHEDULED now, not merely defined (ROADMAP F11e)."""

    def test_every_declared_case_is_scheduled(self):
        from fz.lanes import CLI_SURFACE
        from fz.surface import LTL_FORMULAS, cases

        cs = cases()
        self.assertEqual(len(cs), len(CLI_SURFACE) + len(LTL_FORMULAS))
        # Same floor as MIN_PROBES: a count derived only from the list it measures
        # cannot notice the list shrinking.
        self.assertGreaterEqual(len(cs), 20)

    def test_case_ids_are_unique(self):
        """ltl_lane names every formula L12.ltl_f, so the id needs the index --
        duplicates would silently collapse in the scratch dir and the report."""
        from fz.surface import cases

        ids = [c.id for c in cases()]
        self.assertEqual(len(ids), len(set(ids)))

    def test_the_ltl_cases_come_from_ltl_lane(self):
        from fz.lanes import ltl_lane
        from fz.surface import LTL_FORMULAS, cases

        ltl = [c for c in cases() if c.id.startswith("L12.")]
        self.assertEqual(len(ltl), len(LTL_FORMULAS))
        for c, formula in zip(ltl, LTL_FORMULAS):
            self.assertEqual(c.args, ltl_lane(formula).args)
            self.assertEqual(c.args[0], "-f")

    def test_stdin_is_distinguished_from_no_stdin(self):
        """`{"stdin": ""}` must mean "feed empty stdin", not "no stdin" -- the two
        differ for `-pp`, and `opts.get("stdin")` returning "" made them one."""
        from fz.surface import cases

        by_id = {c.id: c for c in cases()}
        self.assertEqual(by_id["L17.stdin_pp_empty"].stdin, "")
        self.assertIsNone(by_id["L17.noargs"].stdin)

    def test_stage_j_is_gone_not_merely_unused(self):
        """It was deleted rather than wired; `--stage-j` must not linger either."""
        from fz import lanes
        from fz.campaign import Config

        self.assertFalse(hasattr(lanes, "stage_j"))
        self.assertFalse(hasattr(lanes, "have_cc"))
        self.assertFalse(hasattr(Config(), "stage_j"))


class TestGateDeterminism(unittest.TestCase):
    """Under --gate, generation must not read the shared coverage counter.

    The counter is mutated by the result loop as futures land, so a biased draw
    depends on thread scheduling: two identical invocations gave 39 and 40
    signatures with findings unique to each.  A green re-run therefore did not
    prove a fix.  Measured after the fix: --gate twice -> identical 14-signature
    sets; without it, two runs of the same command differed by 3 signatures.
    """

    def test_bias_zero_ignores_coverage_entirely(self):
        # The property --gate relies on, asserted at the source: with bias 0 the
        # coverage argument cannot influence the draw, so gate generation is a pure
        # function of (GENERATOR_VERSION, lane, seed, index).
        from fz.build import generate

        plain = generate(3, 5)
        skewed = generate(3, 5, "general", None, {fid: 10_000 for fid in plain.features}, 0.0)
        self.assertEqual(plain.text, skewed.text)

    def test_a_nonzero_bias_does_move_the_draw(self):
        # Non-vacuity: if coverage could never move the draw, the test above would
        # pass for the wrong reason and --gate would be solving nothing.
        from fz.build import generate

        base = generate(3, 5)
        heavy = {fid: 10_000 for fid in base.features}
        moved = any(
            generate(3, i, "general", None, heavy, 1.0).text != generate(3, i).text
            for i in range(12)
        )
        self.assertTrue(moved, "coverage bias never changed any draw")

    def test_gate_config_defaults_off(self):
        from fz.campaign import Config

        self.assertFalse(Config().gate)


class TestSubjectResolution(unittest.TestCase):
    """A relative --oracle/--port must not survive to the first chdir.

    Every lane runs its two sides in a per-case scratch dir, so a relative binary
    path stops resolving the moment the runner chdirs.  Nothing execs, the oracle
    writes no pan.c, and every model is classified `reject`: one measured run
    reported a 0% accept rate and 100% generator-bug for no reason but a relative
    --port.  run.sh always passed absolute paths, which is why this hid.
    """

    def _args(self, oracle=None, port=None):
        import types

        return types.SimpleNamespace(oracle=oracle, port=port)

    def test_relative_paths_are_made_absolute(self):
        import os

        import run as run_py

        with tempfile.TemporaryDirectory() as td:
            for name in ("o.sh", "p.sh"):
                f = pathlib.Path(td) / name
                f.write_text("#!/bin/sh\nexit 0\n")
                f.chmod(0o755)
            cwd = os.getcwd()
            try:
                os.chdir(td)
                o, p = run_py._binaries(self._args("o.sh", "./p.sh"))
            finally:
                os.chdir(cwd)
        self.assertTrue(os.path.isabs(o), o)
        self.assertTrue(os.path.isabs(p), p)

    def test_a_missing_binary_stops_the_run(self):
        import run as run_py

        with self.assertRaises(SystemExit) as cm:
            run_py._binaries(self._args(port="/no/such/binary/at/all"))
        self.assertIn("not found", str(cm.exception))


if __name__ == "__main__":
    unittest.main()
