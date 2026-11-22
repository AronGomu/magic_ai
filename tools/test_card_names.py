import gzip
import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from build_card_names import LAND_NAMES, ROOT, SOURCE, build, land_only_names, read_pinned


class CardNamesTests(unittest.TestCase):
    def test_face_names_and_token_collisions_do_not_admit_display_or_token_only_names(self):
        result = build([
            {'name': 'Fire // Ice', 'layout': 'split', 'card_faces': [{'name': 'Fire'}, {'name': 'Ice'}]},
            {'name': 'Front // Back', 'layout': 'transform', 'card_faces': [{'name': 'Front'}, {'name': 'Back'}]},
            {'name': 'Creature // Adventure', 'layout': 'adventure', 'card_faces': [{'name': 'Creature'}, {'name': 'Adventure'}]},
            {'name': 'Real Card', 'layout': 'normal'},
            {'name': 'Real Card', 'layout': 'token'},
            {'name': 'Token Only', 'layout': 'token'},
            {'name': 'Insert Only', 'layout': 'art_series'},
            {'name': 'Theme Only', 'layout': 'front_card'},
            {'name': 'Emblem Only', 'layout': 'emblem'},
        ])
        self.assertEqual(result['names'], ['Adventure', 'Back', 'Creature', 'Fire', 'Front', 'Ice', 'Real Card'])
        self.assertFalse(result['playable_support_granted'])

    def test_missing_face_name_and_corrupt_source_fail_closed(self):
        with self.assertRaises(ValueError):
            build([{'layout': 'normal', 'name': ''}])
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / 'source.gz'
            path.write_bytes(gzip.compress(b'{"name":"A","layout":"normal"}\n'))
            manifest = {'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
            self.assertEqual(len(list(read_pinned(path, manifest))), 1)
            path.write_bytes(path.read_bytes() + b'corrupt')
            with self.assertRaisesRegex(ValueError, 'checksum mismatch'):
                list(read_pinned(path, manifest))

    def test_full_pinned_catalogue_rebuilds_exactly_without_adding_playable_cards(self):
        source = ROOT / SOURCE
        manifest = json.loads(source.with_suffix(source.suffix + '.manifest.json').read_text())
        recorded = json.loads((ROOT / 'data/oracle/nameable-card-names.json').read_text())
        cards = list(read_pinned(source, manifest))
        self.assertEqual(build(cards), {k: v for k, v in recorded.items() if k != 'source'})
        self.assertEqual(recorded['card_records'], 39295)
        names = set(recorded['names'])
        self.assertTrue({'Disruptor Flute', 'Black Lotus', 'Insectile Aberration', 'Fire', 'Ice', 'Have a Bite'}.issubset(names))
        self.assertNotIn('Fire // Ice', names)
        self.assertNotIn('Delver of Secrets // Insectile Aberration', names)
        self.assertGreater(len(names), 30000)

        land_names = json.loads((ROOT / LAND_NAMES).read_text())
        self.assertEqual(land_names['source'], recorded['source'])
        self.assertEqual(land_names['land_only_names'], land_only_names(cards))
        lands = set(land_names['land_only_names'])
        self.assertTrue({'Island', 'Dryad Arbor', 'Soporific Springs'}.issubset(lands))
        self.assertTrue({'Sink into Stupor', 'Tumble', 'Black Lotus'}.issubset(names - lands))


if __name__ == '__main__':
    unittest.main()
