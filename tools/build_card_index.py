#!/usr/bin/env python3
"""Build a deterministic compact binary Oracle card index from the pinned snapshot.

This never grants playable support. It extracts only the offline metadata fields
used by `crates/mtg-desktop/src/deck_document/index.rs`, deduplicates and
category-sorts all strings into a single UTF-8 string pool, pre-sorts lookup
tables and prefix/trigram search structures, and writes
`data/oracle/card-index.bin.gz` with `mtime=0` plus its provenance manifest.
"""
import collections
import gzip
import hashlib
import io
import json
import struct

from build_card_names import EXCLUDED_LAYOUTS, ROOT, SOURCE, read_pinned
from normalize_oracle import atomic_json

OUTPUT = 'data/oracle/card-index.bin.gz'
OUTPUT_MANIFEST = 'data/oracle/card-index.bin.gz.manifest.json'
NAMEABLE_NAMES = 'data/oracle/nameable-card-names.json'

MAGIC = b'MCX1'
FORMAT_VERSION = 1
NONE_ID = 0xFFFF_FFFF
FLAG_HAS_CMC = 1 << 0


class _CategorizedStringPool:
    """Deduplicated UTF-8 string table grouped and sorted by field category.

    Grouping similar strings (names, type lines, mana costs, oracle texts)
    keeps repetitive rules phrasing inside deflate's 32 KiB sliding window and
    makes sorted-name tables reference monotonically increasing string IDs.
    """

    CATEGORY_ORDER = (
        'small',       # layout, rarity, colors
        'mana_cost',
        'type_line',
        'name',        # card names, face names, searchable names
        'oracle_id',
        'oracle_text',
    )

    def __init__(self):
        self._buckets = {cat: set() for cat in self.CATEGORY_ORDER}
        self._assigned = {}

    def add(self, category, value):
        if value is None:
            return
        if not isinstance(value, str):
            raise ValueError(f'Expected string or None, got {type(value).__name__}')
        self._buckets[category].add(value)

    def finalize(self):
        """Return (string_id_map, offsets_bytes, strings_bytes, string_count)."""
        id_map = {}
        offsets = [0]
        buf = bytearray()

        for cat in self.CATEGORY_ORDER:
            for value in sorted(self._buckets[cat], key=lambda s: s.encode('utf-8')):
                if value in id_map:
                    continue
                str_id = len(id_map)
                if str_id >= NONE_ID:
                    raise ValueError('String table exceeds u32 capacity')
                encoded = value.encode('utf-8')
                if len(buf) + len(encoded) > 0xFFFF_FFFF:
                    raise ValueError('String arena exceeds 4 GiB limit')
                id_map[value] = str_id
                buf.extend(encoded)
                offsets.append(len(buf))

        offsets_bin = bytearray()
        for off in offsets:
            offsets_bin.extend(struct.pack('<I', off))
        self._assigned = id_map
        return id_map, bytes(offsets_bin), bytes(buf), len(id_map)

    def get(self, value):
        if value is None:
            return NONE_ID
        return self._assigned[value]


def _encode_varint(buf, value):
    while value >= 0x80:
        buf.append((value & 0x7F) | 0x80)
        value >>= 7
    buf.append(value)


def _record_name(mapping, name, oracle_id):
    if name not in mapping:
        mapping[name] = oracle_id
    elif mapping[name] != oracle_id:
        mapping[name] = None


def build_index_payload(cards, extra_names=None):
    """Build the uncompressed MCX1 binary payload and summary statistics.

    Matches `crates/mtg-desktop/src/deck_document/index.rs` semantics:
    - Excludes token/double_faced_token/emblem/art_series/front_card layouts.
    - Combines `extra_names` (nameable face names) with every non-excluded
      card's display name (and face names if `extra_names` is omitted).
    - Whole-card names override face-only names in `by_name`; ambiguous names
      are omitted from `by_name`.
    """
    names = set(extra_names) if extra_names is not None else set()
    published = {}
    faces_map = {}
    by_id = {}
    excluded = collections.Counter()
    source_records = 0

    for card in cards:
        source_records += 1
        layout = card.get('layout')
        if not isinstance(layout, str):
            raise ValueError('Missing or malformed card layout')
        if layout in EXCLUDED_LAYOUTS:
            excluded[layout] += 1
            continue

        oracle_id = card.get('oracle_id')
        name = card.get('name')
        if not isinstance(oracle_id, str) or not oracle_id:
            raise ValueError('Missing or malformed oracle_id')
        if not isinstance(name, str) or not name:
            raise ValueError('Missing or malformed card name')

        card_faces_raw = card.get('card_faces') or []
        faces = []
        for face in card_faces_raw:
            fname = face.get('name')
            if not isinstance(fname, str) or not fname:
                raise ValueError('Missing or malformed face name')
            faces.append({
                'name': fname,
                'type_line': face.get('type_line'),
                'mana_cost': face.get('mana_cost'),
                'oracle_text': face.get('oracle_text'),
            })
            _record_name(faces_map, fname, oracle_id)
            if extra_names is None:
                names.add(fname)

        names.add(name)
        _record_name(published, name, oracle_id)

        colors_raw = card.get('colors')
        if colors_raw is None:
            colors = None
        else:
            if not isinstance(colors_raw, list) or not all(isinstance(c, str) for c in colors_raw):
                raise ValueError(f'Malformed colors for {oracle_id}')
            colors = tuple(colors_raw)

        cmc_raw = card.get('cmc')
        if cmc_raw is None:
            cmc = None
        elif isinstance(cmc_raw, (int, float)) and not isinstance(cmc_raw, bool):
            cmc = float(cmc_raw)
        else:
            raise ValueError(f'Malformed cmc for {oracle_id}')

        by_id[oracle_id] = {
            'oracle_id': oracle_id,
            'layout': layout,
            'name': name,
            'type_line': card.get('type_line'),
            'mana_cost': card.get('mana_cost'),
            'oracle_text': card.get('oracle_text'),
            'rarity': card.get('rarity'),
            'colors': colors,
            'cmc': cmc,
            'card_faces': faces,
        }

    # Whole-card names override face names; ambiguous names are dropped.
    faces_map.update(published)

    sorted_ids = sorted(by_id.keys(), key=lambda s: s.encode('utf-8'))
    id_to_card_idx = {oid: idx for idx, oid in enumerate(sorted_ids)}
    by_name_entries = sorted(
        ((name, id_to_card_idx[oid]) for name, oid in faces_map.items() if oid is not None),
        key=lambda item: item[0].encode('utf-8'),
    )
    sorted_names = sorted(names, key=lambda s: s.encode('utf-8'))

    # Collect all strings into category-sorted pool.
    pool = _CategorizedStringPool()
    for oid in sorted_ids:
        c = by_id[oid]
        pool.add('oracle_id', c['oracle_id'])
        pool.add('small', c['layout'])
        pool.add('small', c['rarity'])
        pool.add('name', c['name'])
        pool.add('type_line', c['type_line'])
        pool.add('mana_cost', c['mana_cost'])
        pool.add('oracle_text', c['oracle_text'])
        if c['colors'] is not None:
            for col in c['colors']:
                pool.add('small', col)
        for face in c['card_faces']:
            pool.add('name', face['name'])
            pool.add('type_line', face['type_line'])
            pool.add('mana_cost', face['mana_cost'])
            pool.add('oracle_text', face['oracle_text'])
    for name, _ in by_name_entries:
        pool.add('name', name)
    for display_name in sorted_names:
        pool.add('name', display_name)

    _, string_offsets_bin, strings_bytes, string_count = pool.finalize()

    # Build cards (44 bytes each), faces (16 bytes each), and deduplicated color sets.
    cards_bin = bytearray()
    faces_bin = bytearray()
    color_sets = []
    color_set_map = {}
    color_items = []
    face_count = 0

    for oid in sorted_ids:
        c = by_id[oid]
        if c['cmc'] is None:
            cmc_bits = 0
            flags = 0
        else:
            cmc_bits = struct.unpack('<I', struct.pack('<f', c['cmc']))[0]
            flags = FLAG_HAS_CMC

        colors = c['colors']
        if colors is None:
            color_set_idx = NONE_ID
        else:
            color_set_idx = color_set_map.get(colors)
            if color_set_idx is None:
                color_set_idx = len(color_sets)
                start = len(color_items)
                for col in colors:
                    color_items.append(pool.get(col))
                color_sets.append((start, len(colors)))
                color_set_map[colors] = color_set_idx

        face_start = face_count
        c_faces = c['card_faces']
        if len(c_faces) > 0xFFFF:
            raise ValueError(f'Too many faces on {oid}')
        for face in c_faces:
            faces_bin.extend(struct.pack(
                '<4I',
                pool.get(face['name']),
                pool.get(face['type_line']),
                pool.get(face['mana_cost']),
                pool.get(face['oracle_text']),
            ))
            face_count += 1

        cards_bin.extend(struct.pack(
            '<10I2H',
            pool.get(c['oracle_id']),
            pool.get(c['layout']),
            pool.get(c['name']),
            pool.get(c['type_line']),
            pool.get(c['mana_cost']),
            pool.get(c['oracle_text']),
            pool.get(c['rarity']),
            cmc_bits,
            color_set_idx,
            face_start,
            len(c_faces),
            flags,
        ))

    color_sets_bin = bytearray()
    for start, count in color_sets:
        color_sets_bin.extend(struct.pack('<2I', start, count))

    color_items_bin = bytearray()
    for str_id in color_items:
        color_items_bin.extend(struct.pack('<I', str_id))

    by_name_bin = bytearray()
    for name, card_idx in by_name_entries:
        by_name_bin.extend(struct.pack('<2I', pool.get(name), card_idx))

    names_bin = bytearray()
    for display_name in sorted_names:
        names_bin.extend(struct.pack('<I', pool.get(display_name)))

    # Build prefix_order: display_idx sorted by (folded UTF-8 bytes, display_idx).
    folded_list = [name.lower() for name in sorted_names]
    prefix_indices = sorted(
        range(len(sorted_names)),
        key=lambda i: (folded_list[i].encode('utf-8'), i),
    )
    prefix_order_bin = bytearray()
    for idx in prefix_indices:
        prefix_order_bin.extend(struct.pack('<I', idx))

    # Build byte-trigram inverted index over folded UTF-8 bytes (ascending display_idx).
    trigram_postings = collections.defaultdict(list)
    for display_idx, folded in enumerate(folded_list):
        fb = folded.encode('utf-8')
        if len(fb) < 3:
            continue
        seen = set()
        for pos in range(len(fb) - 2):
            key = (fb[pos] << 16) | (fb[pos + 1] << 8) | fb[pos + 2]
            if key not in seen:
                seen.add(key)
                trigram_postings[key].append(display_idx)

    trigrams_bin = bytearray()
    postings_bin = bytearray()
    for key in sorted(trigram_postings.keys()):
        plist = trigram_postings[key]
        postings_off = len(postings_bin)
        prev = None
        for idx in plist:
            delta = idx if prev is None else (idx - prev - 1)
            _encode_varint(postings_bin, delta)
            prev = idx
        trigrams_bin.extend(struct.pack('<3I', key, postings_off, len(plist)))

    # Header: 64 bytes (magic + 15 little-endian u32s)
    header = struct.pack(
        '<4s15I',
        MAGIC,
        FORMAT_VERSION,
        len(sorted_ids),
        face_count,
        len(color_sets),
        len(color_items),
        len(by_name_entries),
        len(sorted_names),
        len(trigram_postings),
        len(postings_bin),
        string_count,
        len(strings_bytes),
        0, 0, 0, 0,
    )
    assert len(header) == 64

    payload = b''.join([
        header,
        bytes(cards_bin),
        bytes(faces_bin),
        bytes(color_sets_bin),
        bytes(color_items_bin),
        bytes(by_name_bin),
        bytes(names_bin),
        bytes(prefix_order_bin),
        bytes(trigrams_bin),
        bytes(postings_bin),
        string_offsets_bin,
        strings_bytes,
    ])

    stats = {
        'source_card_records': source_records,
        'excluded_records_by_layout': dict(sorted(excluded.items())),
        'card_count': len(sorted_ids),
        'face_count': face_count,
        'color_set_count': len(color_sets),
        'by_name_count': len(by_name_entries),
        'name_count': len(sorted_names),
        'trigram_count': len(trigram_postings),
        'string_count': string_count,
        'posting_bytes': len(postings_bin),
        'strings_bytes': len(strings_bytes),
        'uncompressed_bytes': len(payload),
        'uncompressed_sha256': hashlib.sha256(payload).hexdigest(),
    }
    return payload, stats


def compress_deterministic(payload):
    """Gzip-compress payload with mtime=0 and empty filename for byte-for-byte determinism."""
    out = io.BytesIO()
    with gzip.GzipFile(filename='', fileobj=out, mode='wb', compresslevel=9, mtime=0) as gz:
        gz.write(payload)
    return out.getvalue()


def atomic_bytes(path, data):
    temporary = path.with_suffix(path.suffix + '.tmp')
    temporary.write_bytes(data)
    temporary.replace(path)


def main():
    source = ROOT / SOURCE
    manifest_path = source.with_suffix(source.suffix + '.manifest.json')
    manifest = json.loads(manifest_path.read_text(encoding='utf-8'))
    cards = list(read_pinned(source, manifest))
    if len(cards) != manifest['card_records']:
        raise ValueError('Oracle record count mismatch')

    nameable_path = ROOT / NAMEABLE_NAMES
    nameable = json.loads(nameable_path.read_text(encoding='utf-8'))
    source_provenance = {
        'path': SOURCE,
        'sha256': manifest['sha256'],
        'manifest_sha256': hashlib.sha256(manifest_path.read_bytes()).hexdigest(),
    }
    if nameable.get('source') != source_provenance:
        raise ValueError('nameable-card-names.json provenance does not match pinned Oracle snapshot')

    payload, stats = build_index_payload(cards, extra_names=nameable['names'])
    if stats['source_card_records'] != manifest['card_records']:
        raise ValueError('Oracle record count mismatch')

    compressed = compress_deterministic(payload)
    output_path = ROOT / OUTPUT
    atomic_bytes(output_path, compressed)

    index_manifest = {
        'schema': 1,
        'format': MAGIC.decode('ascii'),
        'format_version': FORMAT_VERSION,
        'source': source_provenance,
        'source_card_records': stats['source_card_records'],
        'excluded_records_by_layout': stats['excluded_records_by_layout'],
        'card_count': stats['card_count'],
        'face_count': stats['face_count'],
        'name_count': stats['name_count'],
        'by_name_count': stats['by_name_count'],
        'trigram_count': stats['trigram_count'],
        'string_count': stats['string_count'],
        'uncompressed_bytes': stats['uncompressed_bytes'],
        'uncompressed_sha256': stats['uncompressed_sha256'],
        'compressed_bytes': len(compressed),
        'sha256': hashlib.sha256(compressed).hexdigest(),
        'playable_support_granted': False,
    }
    atomic_json(ROOT / OUTPUT_MANIFEST, index_manifest)
    print(json.dumps({
        'output': OUTPUT,
        'cards': stats['card_count'],
        'faces': stats['face_count'],
        'names': stats['name_count'],
        'trigrams': stats['trigram_count'],
        'strings': stats['string_count'],
        'uncompressed_bytes': stats['uncompressed_bytes'],
        'compressed_bytes': len(compressed),
        'sha256': index_manifest['sha256'],
        'playable_support_granted': False,
    }))


if __name__ == '__main__':
    main()
