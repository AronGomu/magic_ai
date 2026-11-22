"""Verify Bitter Triumph recordings through the stock headless replay readers."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess

SEATS = ('One', 'Two')
EXTENDED = {'funding-life-and-type-recheck', 'life-prohibited', 'mana-tax', 'regeneration'}
RUST_ONLY = EXTENDED | {
    'bot-discard', 'bot-life', 'bot-lethal-avoided', 'lethal-life',
    'free-cast-blocked', 'free-cast-life',
}


def verify(run, binaries):
    recordings = run / 'recordings'
    output = run / 'cli'
    output.mkdir()
    sample = json.loads((recordings / 'discard-creature-One.json').read_bytes())
    content, engine = sample['content_hash'], sample['engine_source_hash']

    def execute(program, *args):
        return subprocess.run([binaries / program, *map(str, args)], capture_output=True)

    def checked(program, *args):
        result = execute(program, *args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    def verify_recording(path):
        recording = json.loads(path.read_bytes())
        assert recording['engine_source_hash'] == engine
        checkpoints = recording['checkpoints']
        if recording['content_hash'] != content:
            assert path.stem.rsplit('-', 1)[0] in EXTENDED
            # Session tests run both strict verifier and executor with their fixture definitions.
            return path.name, len(checkpoints), []
        assert b'Rules replay verified' in checked('mtg-runner', 'rules-verify', path)
        frames = []
        for index, checkpoint in enumerate(checkpoints):
            for number, seat in enumerate(SEATS):
                raw = checked('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                replay = json.loads(raw)
                assert replay['verified'] and replay['inspection'] is None
                frame = replay['frame']['content']['Game']
                own, other = checkpoint['observations'][number], checkpoint['observations'][1 - number]
                assert frame['observation'] == own
                assert all(str(card['id']) not in own['characteristics'] for card in other['state']['own_hand'])
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for key in ('previous_decision', 'next_decision'):
                    decision = frame[key]
                    if decision is not None and decision['actor'] != seat:
                        assert decision['action'] is None
                frames.append({'index': index, 'seat': seat, 'sha256': sha256(raw).hexdigest()})
        raw = checked('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect')
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        return path.name, len(checkpoints), frames

    windows = json.loads((Path(__file__).resolve().parents[2] /
                          'fixtures/bitter-triumph/windows.json').read_bytes())
    names = {row['name'] for row in windows} | RUST_ONLY
    paths = sorted(recordings.glob('*.json'))
    assert {path.stem for path in paths} == {f'{name}-{seat}' for name in names for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        verified = list(workers.map(verify_recording, paths))
    stock = {name: frames for name, _, frames in verified if frames}
    fixture_only = {name: count for name, count, frames in verified if not frames}
    assert set(fixture_only) == {f'{name}-{seat}.json' for name in EXTENDED for seat in SEATS}

    rejected = []
    for path in sorted((run / 'rejected').glob('*.json')):
        for program, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path,))]:
            result = execute(program, *args)
            assert result.returncode != 0 and not result.stdout
            (output / f'{path.stem}-{program}.log').write_bytes(result.stderr)
        rejected.append(path.stem)
    assert rejected == ['opponent-discard', 'second-seat-life', 'switched-cost', 'wrong-target']

    (output / 'frames.json').write_text(json.dumps(stock, indent=2) + '\n')
    summary = {
        'engine_source_hash': engine,
        'definitions_content_hash': content,
        'strict_runner_recordings': len(stock),
        'strict_runner_checkpoints': sum(count for _, count, frames in verified if frames),
        'desktop_perspectives_verified': sum(map(len, stock.values())),
        'desktop_inspections_verified': len(stock),
        'fixture_only_strict_recordings': len(fixture_only),
        'fixture_only_strict_checkpoints': sum(fixture_only.values()),
        'tampered_payloads_rejected_by_both_readers': rejected,
    }
    (output / 'summary.json').write_text(json.dumps(summary, sort_keys=True, indent=2) + '\n')
    print(json.dumps(summary, sort_keys=True))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('run', type=Path)
    parser.add_argument('binaries', type=Path)
    args = parser.parse_args()
    verify(args.run, args.binaries.resolve())
