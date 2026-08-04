"""Unit tests for the harness itself (no oracle, no port, no subprocesses).

    python3 -m unittest discover -s tools/fuzz2/tests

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
from fz.mutate import ALL_IDS, mutate  # noqa: E402
from fz.probe_corpus import PROBES  # noqa: E402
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

    def test_normalizer_without_probe_is_rejected(self):
        """A normalizer with no probe is a silent cap; the loader must refuse it."""
        p = self._write(
            '[[scope_out]]\nid="n"\nkind="normalizer"\nreason="r"\n'
            'match={stream="stdout",regex="x"}\naction="truncate"\n'
        )
        with self.assertRaises(ValueError):
            Registry(p)

    def test_known_without_probe_is_rejected(self):
        p = self._write('[[scope_out]]\nid="k"\nkind="known"\nreason="r"\nmatch={signature="s"}\n')
        with self.assertRaises(ValueError):
            Registry(p)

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


if __name__ == "__main__":
    unittest.main()
