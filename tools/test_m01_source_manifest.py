"""Non-native guard: every core/card runtime source must affect replay identity."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
REPLAY = ROOT / 'crates/mtg-replay/src/rules.rs'


def runtime_sources():
    # These crates keep unit-test-only modules in tests.rs or *_tests.rs.
    # Integration tests live outside src. Include every other Rust source,
    # rather than maintaining a second hand-written module allowlist.
    return {p.resolve() for crate in ('mtg-core', 'mtg-cards')
            for p in (ROOT / 'crates' / crate / 'src').rglob('*.rs')
            if p.name != 'tests.rs' and not p.name.endswith('_tests.rs')}


def missing_sources(text):
    includes = {(REPLAY.parent / path).resolve()
                for path in re.findall(r'include_str!\("([^"]+)"\)', text)}
    return runtime_sources() - includes


class SourceManifestTests(unittest.TestCase):
    def test_all_runtime_core_and_card_sources_are_bound(self):
        self.assertEqual(missing_sources(REPLAY.read_text()), set())

    def test_omitting_targeting_or_any_other_runtime_module_is_detected(self):
        text = REPLAY.read_text()
        for source in runtime_sources():
            relative = '../../' + str(source.relative_to(ROOT / 'crates'))
            with self.subTest(source=relative):
                mutated = text.replace(f'include_str!("{relative}"),', '')
                self.assertIn(source, missing_sources(mutated))

    def test_recording_schema_is_explicitly_42_and_case_input_stays_5(self):
        import json
        self.assertIn('pub const SCHEMA_VERSION: u32 = 42;', REPLAY.read_text())
        case = json.loads((ROOT / 'fixtures/m01/hexproofResponse.json').read_text())
        self.assertEqual(case['schema'], 5)
