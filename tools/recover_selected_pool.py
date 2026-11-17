#!/usr/bin/env python3
"""Capture S02 primary evidence using identified, rate-limited requests.

Append-only within a fresh output directory. Offline builders consume receipts;
this command alone performs acquisition. Every body/status is retained.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import time
from urllib.parse import urlencode, urlsplit

import requests

HEADERS = {'User-Agent': 'MagicAI-S02-CorpusAudit/1.0 (research corpus and reference verification)',
           'Accept': 'application/json'}


def printing_identity(card):
    if card.get('oracle_id'):
        return card['oracle_id']
    # Reversible art printings may store the same identity on both faces.
    ids = {f.get('oracle_id') for f in card.get('card_faces', [])}
    return next(iter(ids)) if len(ids) == 1 and None not in ids else None


class Capture:
    def __init__(self, output, reuse=None):
        self.output = Path(output)
        self.output.mkdir(parents=True, exist_ok=False)
        self.rows = []
        self.cache = {}
        self.session = requests.Session()
        self.session.headers.update(HEADERS)
        if reuse:
            reuse = Path(reuse)
            for row in json.loads((reuse / 'manifest.json').read_text()):
                data = (reuse / row['path']).read_bytes()
                if hashlib.sha256(data).hexdigest() != row['sha256']:
                    raise ValueError('Changed reused response')
                if row.get('status') == 200:
                    (self.output / row['path']).write_bytes(data)
                    self.rows.append(dict(row, reused_from=str(reuse / row['path'])))
                    self.cache[row['url']] = json.loads(data)
            (self.output / 'manifest.json').write_text(json.dumps(self.rows, indent=2) + '\n')


    def get(self, url):
        if url in self.cache:
            return self.cache[url]
        if urlsplit(url).scheme != 'https' or urlsplit(url).hostname not in ('api.scryfall.com', 'magic.wizards.com', 'www.mtgo.com'):
            raise ValueError('Untrusted primary URL: ' + url)
        time.sleep(.12)
        row = {'url': url, 'captured_at': datetime.now(timezone.utc).isoformat(), 'request_headers': HEADERS}
        try:
            response = self.session.get(url, timeout=45)
            data = response.content
            filename = hashlib.sha256(url.encode()).hexdigest() + '.json'
            (self.output / filename).write_bytes(data)
            row.update(status=response.status_code, path=filename, sha256=hashlib.sha256(data).hexdigest(),
                       final_url=response.url)
            try:
                result = response.json()
            except ValueError:
                result = None
        except requests.RequestException as exc:
            row['transport_error'] = str(exc)
            result = None
        self.rows.append(row)
        (self.output / 'manifest.json').write_text(json.dumps(self.rows, indent=2) + '\n')
        if row.get('status') != 200:
            raise RuntimeError('Acquisition failed; retained receipt: ' + url + ' ' + str(row.get('status')))
        self.cache[url] = result
        return result

    def pages(self, url):
        """Follow returned next_page URLs without guessing UUIDs or page counts."""
        seen = set()
        while url:
            if url in seen:
                raise ValueError('Pagination cycle')
            seen.add(url)
            data = self.get(url)
            if data.get('object') != 'list' or 'data' not in data:
                raise ValueError('Expected paginated primary list')
            yield from data['data']
            url = data.get('next_page') if data.get('has_more') else None
            if data.get('has_more') and not url:
                raise ValueError('Missing next_page')


def recover(pool_path, output, reuse=None):
    pool = json.loads(Path(pool_path).read_text())
    capture = Capture(output, reuse)
    pending = sorted({r['printing_id'] for r in pool['dependencies']['missing'] if 'printing_id' in r})
    seen = set()
    # Named rules objects have no UUID in some root all_parts records.
    for name in ('Undercity', 'The Ring', 'Dungeon of the Mad Mage', 'Lost Mine of Phandelver', 'Tomb of Annihilation'):
        c = capture.get('https://api.scryfall.com/cards/named?' + urlencode({'exact': name}))
        pending.append(c['id'])
    while pending:
        uuid = pending.pop(0)
        if uuid in seen:
            continue
        seen.add(uuid)
        c = capture.get('https://api.scryfall.com/cards/' + uuid)
        if c.get('object') != 'card' or c['id'] != uuid:
            raise ValueError('Exact reference identity mismatch')
        # Tokens/emblems/helper markers list producer backlinks; not dependencies.
        generated = c.get('layout') in ('token', 'double_faced_token', 'emblem')
        text = '\n'.join(f.get('oracle_text', '') for f in c.get('card_faces') or [c]).casefold()
        for part in c.get('all_parts', []):
            follow = (part.get('component') in ('token', 'meld_part', 'meld_result') or part['name'].casefold() in text)
            if generated:
                follow = part.get('component') == 'token' and part['name'].casefold() in text
            if follow:
                if part['id'] != uuid:
                    pending.append(part['id'])
    return capture


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--pool', type=Path, default=Path('data/selected-pool/proposed/pool.json'))
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--prints', type=Path, help='JSON list of exact Oracle UUIDs; acquire every printing page')
    parser.add_argument('--reuse', type=Path, help='Reuse hash-verified successful receipts in a fresh output')
    args = parser.parse_args()
    if args.prints:
        c = Capture(args.output, args.reuse)
        summaries = {}
        for uuid in json.loads(args.prints.read_text()):
            cards = list(c.pages('https://api.scryfall.com/cards/search?' + urlencode({
                'q': 'oracleid:' + uuid, 'order': 'released', 'dir': 'asc', 'unique': 'prints', 'include_extras': 'true'})))
            excluded = [card for card in cards if card.get('layout') == 'art_series' and not card.get('oracle_id')]
            cards = [card for card in cards if card not in excluded]
            if not cards or any(printing_identity(card) != uuid for card in cards):
                raise ValueError('Oracle printing search returned a different identity')
            if excluded:
                excluded_path = args.output / 'excluded-art-series.json'
                prior = json.loads(excluded_path.read_text()) if excluded_path.exists() else {}
                prior[uuid] = [card['id'] for card in excluded]
                excluded_path.write_text(json.dumps(prior, indent=2) + '\n')
            summaries[uuid] = {game: min((card['released_at'] for card in cards if game in card.get('games', [])), default=None)
                               for game in ('paper', 'mtgo')}
            (args.output / 'first-releases.json').write_text(json.dumps(summaries, indent=2, sort_keys=True) + '\n')
    else:
        c = recover(args.pool, args.output, args.reuse)
    print(json.dumps({'responses': len(c.rows), 'statuses': sorted({r.get('status') for r in c.rows})}))


if __name__ == '__main__':
    main()
