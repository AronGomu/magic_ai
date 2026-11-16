#!/usr/bin/env python3
"""Archive primary-source archetype membership rosters for the frozen window.
This acquires roster evidence, not inaccessible deck contents. No access challenge
is bypassed; any HTTP failure stops the run and the cached response is preserved.
"""
from datetime import date
import json
import re
import time
from pathlib import Path
from urllib.parse import urljoin

from collect_deckscout import Archive, digest
from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]
BASE = 'https://www.mtggoldfish.com'


def parse_page(soup):
    tables = [t for t in soup.select('table') if [th.get_text(' ', strip=True) for th in t.select('tr th')][:4] == ['Date', 'Deck', 'Author', 'Event']]
    if len(tables) != 1:
        raise ValueError('Missing or ambiguous roster table')
    rows = []
    for row in tables[0].select('tr'):
        cells = row.find_all('td', recursive=False)
        if not cells:
            continue
        if len(cells) != 7:
            raise ValueError('Unexpected roster column count')
        day = date.fromisoformat(cells[0].get_text(strip=True)).isoformat()
        deck, player, event = [cells[i].find('a', href=True) for i in (1, 2, 3)]
        if deck is None or player is None or event is None:
            raise ValueError('Missing deck/player/event link')
        deck_id = re.fullmatch(r'/deck/(\d+)', deck['href'])
        event_id = re.fullmatch(r'/tournaments?/(\d+)', event['href'])
        if deck_id is None or event_id is None:
            raise ValueError('Unexpected roster identifier')
        rows.append({'deck_id': deck_id[1], 'source': BASE + deck['href'],
                     'event_id': event_id[1], 'event_source': BASE + '/tournament/' + event_id[1],
                     'event_date': day, 'event': event.get_text(' ', strip=True),
                     'player': player.get_text(' ', strip=True), 'source_label': deck.get_text(' ', strip=True),
                     'place': cells[4].get_text(' ', strip=True)})
    if not rows:
        raise ValueError('Empty roster page')
    next_links = [a['href'] for a in soup.select('.pagination a[href]') if a.get_text(strip=True) == '>']
    if len(next_links) > 1:
        raise ValueError('Ambiguous next page')
    return rows, urljoin(BASE, next_links[0]) if next_links else None


def main():
    ranking_path = ROOT / 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/archetypes.json'
    ranking = json.loads(ranking_path.read_text())
    start, end = ranking['intended_start'], ranking['intended_end']
    output = ROOT / 'data/corpus/goldfish'
    archive = Archive(output / 'sources')
    result = {'schema': 1, 'start': start, 'end': end, 'ranking_sha256': digest(ranking_path.read_bytes()),
              'deck_contents_complete': False, 'as_of_original_capture_verified': False,
              'boundary_policy': 'Follow chronological roster pages through the first row before start; reject non-descending dates. Newly acquired rows retain their acquisition dates, not a claimed historical publication time.',
              'archetypes': {}, 'failures': []}
    def save():
        atomic_json(output / 'roster.json', result)
    for archetype in ranking['archetypes']:
        url = BASE + archetype['path'] + '/decks'
        record = {'name': archetype['archetype'], 'rank': archetype['rank'],
                  'ranking_displayed_count': archetype['displayed_deck_count'],
                  'pages': [], 'decks': {}, 'enumeration_reached_start_boundary': False, 'index_exhausted': False}
        result['archetypes'][archetype['path']] = record
        seen = set()
        previous_date = '9999-12-31'
        try:
            while url:
                if url in seen or len(seen) >= 100:
                    raise ValueError('Pagination cycle or guard reached')
                seen.add(url)
                # Archive.get also waits before new network requests. Keep this
                # public-source traversal deliberately sequential and paced.
                if not (archive.root / (digest(url.encode()) + '.json')).exists():
                    time.sleep(.8)
                soup, meta = archive.get(url)
                rows, next_url = parse_page(soup)
                record['pages'].append(meta)
                for row in rows:
                    if row['event_date'] > previous_date:
                        raise ValueError('Non-descending date assumption violated')
                    previous_date = row['event_date']
                    if start <= row['event_date'] <= end:
                        row['roster_source_sha256'] = meta['sha256']
                        if row['deck_id'] in record['decks']:
                            raise ValueError('Duplicate deck ID across roster pages')
                        record['decks'][row['deck_id']] = row
                record['index_exhausted'] = next_url is None
                if rows[-1]['event_date'] < start:
                    record['enumeration_reached_start_boundary'] = True
                    break
                url = next_url
                save()
            save()
            print(archetype['archetype'], len(record['decks']), 'roster rows', flush=True)
        except Exception as exc:
            result['failures'].append({'url': url, 'error': str(exc)})
            save()
            raise
    save()
    print(json.dumps({'archetypes': len(result['archetypes']),
                      'roster_rows': sum(len(a['decks']) for a in result['archetypes'].values()),
                      'failures': len(result['failures'])}))


if __name__ == '__main__':
    main()
