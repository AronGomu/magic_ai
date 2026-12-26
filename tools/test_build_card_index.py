import gzip
import hashlib
import json
import struct
import unittest

from build_card_index import (
    FLAG_HAS_CMC,
    FORMAT_VERSION,
    MAGIC,
    NAMEABLE_NAMES,
    NONE_ID,
    OUTPUT,
    OUTPUT_MANIFEST,
    ROOT,
    SOURCE,
    build_index_payload,
    compress_deterministic,
)
from build_card_names import EXCLUDED_LAYOUTS, read_pinned


def _decode_varints(data):
    out = []
    pos = 0
    prev = None
    while pos < len(data):
        val = 0
        shift = 0
        while True:
            b = data[pos]
            pos += 1
            val |= (b & 0x7F) << shift
            if not (b & 0x80):
                break
            shift += 7
        idx = val if prev is None else prev + 1 + val
        out.append(idx)
        prev = idx
    return out


def _parse_mcx1(payload):
    (
        magic,
        version,
        card_count,
        face_count,
        color_set_count,
        color_item_count,
        by_name_count,
        name_count,
        trigram_count,
        posting_bytes_len,
        string_count,
        strings_len,
        r0,
        r1,
        r2,
        r3,
    ) = struct.unpack_from('<4s15I', payload, 0)
    assert magic == MAGIC
    assert version == FORMAT_VERSION
    assert (r0, r1, r2, r3) == (0, 0, 0, 0)

    off = 64
    cards_raw = payload[off : off + card_count * 44]
    off += card_count * 44
    faces_raw = payload[off : off + face_count * 16]
    off += face_count * 16
    csets_raw = payload[off : off + color_set_count * 8]
    off += color_set_count * 8
    citems_raw = payload[off : off + color_item_count * 4]
    off += color_item_count * 4
    by_name_raw = payload[off : off + by_name_count * 8]
    off += by_name_count * 8
    names_raw = payload[off : off + name_count * 4]
    off += name_count * 4
    prefix_raw = payload[off : off + name_count * 4]
    off += name_count * 4
    trigrams_raw = payload[off : off + trigram_count * 12]
    off += trigram_count * 12
    postings_raw = payload[off : off + posting_bytes_len]
    off += posting_bytes_len
    str_offs_raw = payload[off : off + (string_count + 1) * 4]
    off += (string_count + 1) * 4
    strings_raw = payload[off : off + strings_len]
    off += strings_len
    assert off == len(payload)

    str_offs = struct.unpack(f'<{string_count + 1}I', str_offs_raw)
    strings = [
        strings_raw[str_offs[i] : str_offs[i + 1]].decode('utf-8')
        for i in range(string_count)
    ]

    def get_str(sid):
        return None if sid == NONE_ID else strings[sid]

    color_items = list(struct.unpack(f'<{color_item_count}I', citems_raw)) if color_item_count else []
    color_sets = [
        [strings[color_items[start + j]] for j in range(count)]
        for start, count in struct.iter_unpack('<2I', csets_raw)
    ]
    faces = [
        {
            'name': get_str(fn),
            'type_line': get_str(ft),
            'mana_cost': get_str(fc),
            'oracle_text': get_str(fo),
        }
        for fn, ft, fc, fo in struct.iter_unpack('<4I', faces_raw)
    ]
    cards = []
    for (
        oid_id,
        layout_id,
        name_id,
        type_id,
        cost_id,
        text_id,
        rarity_id,
        cmc_bits,
        cset_idx,
        face_start,
        fcount,
        flags,
    ) in struct.iter_unpack('<10I2H', cards_raw):
        cmc = struct.unpack('<f', struct.pack('<I', cmc_bits))[0] if (flags & FLAG_HAS_CMC) else None
        colors = None if cset_idx == NONE_ID else color_sets[cset_idx]
        cards.append({
            'oracle_id': get_str(oid_id),
            'layout': get_str(layout_id),
            'name': get_str(name_id),
            'type_line': get_str(type_id),
            'mana_cost': get_str(cost_id),
            'oracle_text': get_str(text_id),
            'rarity': get_str(rarity_id),
            'colors': colors,
            'cmc': cmc,
            'card_faces': faces[face_start : face_start + fcount],
        })

    by_name = {
        strings[name_id]: cards[card_idx]['oracle_id']
        for name_id, card_idx in struct.iter_unpack('<2I', by_name_raw)
    }
    names = [strings[sid] for (sid,) in struct.iter_unpack('<I', names_raw)]
    prefix_order = [idx for (idx,) in struct.iter_unpack('<I', prefix_raw)]

    trigrams = {}
    tri_records = list(struct.iter_unpack('<3I', trigrams_raw))
    for i, (key, poff, count) in enumerate(tri_records):
        pend = tri_records[i + 1][1] if i + 1 < len(tri_records) else len(postings_raw)
        decoded = _decode_varints(postings_raw[poff:pend])
        assert len(decoded) == count
        trigrams[key] = decoded

    return {
        'cards': cards,
        'by_name': by_name,
        'names': names,
        'prefix_order': prefix_order,
        'trigrams': trigrams,
    }


class CardIndexBuilderTests(unittest.TestCase):
    def test_synthetic_cards_exclusions_precedence_ambiguity_and_determinism(self):
        cards = [
            {
                'oracle_id': '00000000-0000-0000-0000-000000000001',
                'layout': 'normal',
                'name': 'Lightning Bolt',
                'type_line': 'Instant',
                'mana_cost': '{R}',
                'oracle_text': 'Lightning Bolt deals 3 damage to any target.',
                'rarity': 'common',
                'colors': ['R'],
                'cmc': 1.0,
            },
            {
                'oracle_id': '00000000-0000-0000-0000-000000000002',
                'layout': 'split',
                'name': 'Emeritus // Lightning Bolt',
                'type_line': 'Instant // Instant',
                'mana_cost': '{U} // {R}',
                'oracle_text': None,
                'rarity': 'rare',
                'colors': ['R', 'U'],
                'cmc': 2.0,
                'card_faces': [
                    {'name': 'Emeritus', 'type_line': 'Instant', 'mana_cost': '{U}', 'oracle_text': 'Draw.'},
                    {'name': 'Lightning Bolt', 'type_line': 'Instant', 'mana_cost': '{R}', 'oracle_text': '3 dmg.'},
                ],
            },
            {
                'oracle_id': '00000000-0000-0000-0000-000000000003',
                'layout': 'split',
                'name': 'Fire // Ice',
                'type_line': 'Instant // Instant',
                'mana_cost': '{1}{R} // {1}{U}',
                'rarity': 'uncommon',
                'colors': [],
                'cmc': 0.5,
                'card_faces': [
                    {'name': 'Fire', 'type_line': 'Instant', 'mana_cost': '{1}{R}', 'oracle_text': '2 dmg.'},
                    {'name': 'Ice', 'type_line': 'Instant', 'mana_cost': '{1}{U}', 'oracle_text': 'Tap.'},
                ],
            },
            {
                'oracle_id': '00000000-0000-0000-0000-000000000004',
                'layout': 'modal_dfc',
                'name': 'Fire // Water',
                'type_line': 'Sorcery // Land',
                'mana_cost': '',
                'rarity': None,
                'colors': None,
                'cmc': None,
                'card_faces': [
                    {'name': 'Fire', 'type_line': 'Sorcery', 'mana_cost': '{R}', 'oracle_text': None},
                    {'name': 'Water', 'type_line': 'Land', 'mana_cost': '', 'oracle_text': '{T}: Add {U}.'},
                ],
            },
            {'oracle_id': 'excluded-1', 'layout': 'token', 'name': 'Goblin'},
            {'oracle_id': 'excluded-2', 'layout': 'double_faced_token', 'name': 'DFC Token'},
            {'oracle_id': 'excluded-3', 'layout': 'emblem', 'name': 'Elspeth Emblem'},
            {'oracle_id': 'excluded-4', 'layout': 'art_series', 'name': 'Art Card'},
            {'oracle_id': 'excluded-5', 'layout': 'front_card', 'name': 'Theme Front'},
        ]

        payload1, stats1 = build_index_payload(cards)
        payload2, stats2 = build_index_payload(cards)
        self.assertEqual(payload1, payload2)
        self.assertEqual(stats1, stats2)

        gz1 = compress_deterministic(payload1)
        gz2 = compress_deterministic(payload2)
        self.assertEqual(gz1, gz2)
        # Gzip header mtime bytes [4:8] must be 0 and FNAME flag (0x08) unset.
        self.assertEqual(gz1[4:8], b'\x00\x00\x00\x00')
        self.assertEqual(gz1[3] & 0x08, 0)

        parsed = _parse_mcx1(payload1)
        self.assertEqual(len(parsed['cards']), 4)
        self.assertEqual(stats1['excluded_records_by_layout'], {
            'art_series': 1,
            'double_faced_token': 1,
            'emblem': 1,
            'front_card': 1,
            'token': 1,
        })
        # Whole-card "Lightning Bolt" wins over split face "Lightning Bolt".
        self.assertEqual(parsed['by_name']['Lightning Bolt'], '00000000-0000-0000-0000-000000000001')
        # Ambiguous face "Fire" (in two different oracle_ids) is omitted.
        self.assertNotIn('Fire', parsed['by_name'])
        # Unambiguous face "Ice" and whole-card "Fire // Ice" resolve properly.
        self.assertEqual(parsed['by_name']['Ice'], '00000000-0000-0000-0000-000000000003')
        self.assertEqual(parsed['by_name']['Fire // Ice'], '00000000-0000-0000-0000-000000000003')

        by_id = {c['oracle_id']: c for c in parsed['cards']}
        self.assertEqual(by_id['00000000-0000-0000-0000-000000000003']['colors'], [])
        self.assertEqual(by_id['00000000-0000-0000-0000-000000000003']['cmc'], 0.5)
        self.assertIsNone(by_id['00000000-0000-0000-0000-000000000004']['colors'])
        self.assertIsNone(by_id['00000000-0000-0000-0000-000000000004']['cmc'])
        self.assertEqual(by_id['00000000-0000-0000-0000-000000000004']['mana_cost'], '')
        self.assertIsNone(by_id['00000000-0000-0000-0000-000000000004']['rarity'])

        # Malformed card fails closed.
        with self.assertRaises(ValueError):
            build_index_payload([{'layout': 'normal', 'oracle_id': '', 'name': 'Bad'}])

    def test_pinned_binary_index_matches_manifest_and_oracle_source_exactly(self):
        source_path = ROOT / SOURCE
        source_manifest_path = source_path.with_suffix(source_path.suffix + '.manifest.json')
        source_manifest = json.loads(source_manifest_path.read_text(encoding='utf-8'))
        nameable = json.loads((ROOT / NAMEABLE_NAMES).read_text(encoding='utf-8'))

        index_path = ROOT / OUTPUT
        index_manifest = json.loads((ROOT / OUTPUT_MANIFEST).read_text(encoding='utf-8'))
        recorded_gz = index_path.read_bytes()

        self.assertEqual(len(recorded_gz), index_manifest['compressed_bytes'])
        self.assertEqual(hashlib.sha256(recorded_gz).hexdigest(), index_manifest['sha256'])
        self.assertEqual(recorded_gz[4:8], b'\x00\x00\x00\x00')
        self.assertFalse(index_manifest['playable_support_granted'])
        self.assertEqual(index_manifest['source'], {
            'path': SOURCE,
            'sha256': source_manifest['sha256'],
            'manifest_sha256': hashlib.sha256(source_manifest_path.read_bytes()).hexdigest(),
        })

        cards = list(read_pinned(source_path, source_manifest))
        rebuilt_payload, stats = build_index_payload(cards, extra_names=nameable['names'])
        rebuilt_gz = compress_deterministic(rebuilt_payload)

        self.assertEqual(rebuilt_gz, recorded_gz)
        self.assertEqual(stats['uncompressed_sha256'], index_manifest['uncompressed_sha256'])
        self.assertEqual(stats['uncompressed_bytes'], index_manifest['uncompressed_bytes'])
        self.assertEqual(stats['card_count'], 35485)
        self.assertEqual(stats['face_count'], 1795)
        self.assertEqual(stats['name_count'], 37185)
        self.assertEqual(stats['by_name_count'], 37156)

        # Round-trip decode and assert 100% field parity across all 35,485 cards & 1,795 faces.
        parsed = _parse_mcx1(rebuilt_payload)
        parsed_by_id = {c['oracle_id']: c for c in parsed['cards']}
        expected_count = 0
        for raw in cards:
            if raw['layout'] in EXCLUDED_LAYOUTS:
                continue
            expected_count += 1
            got = parsed_by_id[raw['oracle_id']]
            self.assertEqual(got['layout'], raw['layout'])
            self.assertEqual(got['name'], raw['name'])
            self.assertEqual(got['type_line'], raw.get('type_line'))
            self.assertEqual(got['mana_cost'], raw.get('mana_cost'))
            self.assertEqual(got['oracle_text'], raw.get('oracle_text'))
            self.assertEqual(got['rarity'], raw.get('rarity'))
            self.assertEqual(got['colors'], raw.get('colors'))
            raw_cmc = raw.get('cmc')
            expected_cmc = None if raw_cmc is None else struct.unpack('<f', struct.pack('<f', float(raw_cmc)))[0]
            self.assertEqual(got['cmc'], expected_cmc)
            raw_faces = raw.get('card_faces') or []
            self.assertEqual(len(got['card_faces']), len(raw_faces))
            for gf, rf in zip(got['card_faces'], raw_faces):
                self.assertEqual(gf['name'], rf['name'])
                self.assertEqual(gf['type_line'], rf.get('type_line'))
                self.assertEqual(gf['mana_cost'], rf.get('mana_cost'))
                self.assertEqual(gf['oracle_text'], rf.get('oracle_text'))
        self.assertEqual(expected_count, len(parsed['cards']))

        # Verify prefix_order is sorted by (folded UTF-8, display_idx).
        folded = [n.lower().encode('utf-8') for n in parsed['names']]
        prev_key = None
        for idx in parsed['prefix_order']:
            key = (folded[idx], idx)
            if prev_key is not None:
                self.assertLess(prev_key, key)
            prev_key = key

    def test_package_linux_tracks_compact_index_with_legacy_fallback(self):
        import package_linux

        self.assertEqual(package_linux.CARD_INDEX, OUTPUT)
        self.assertEqual(package_linux.LEGACY_CARD_INDEX, SOURCE)


if __name__ == '__main__':
    unittest.main()
