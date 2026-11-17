#!/usr/bin/env python3
"""Read-only source/rules/Oracle inventory; never builds or runs native tests.
Every output directory must be new. Historical artifacts and references are read-only.
"""
import argparse
import gzip
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def receipt(reference_root):
    rules_path = ROOT / 'data/rules/MagicCompRules-20261106.txt'
    rules = rules_path.read_text().splitlines()
    prefixes = ['115.4.', '120.3c ', '120.3e ', '120.3h ', '306.5', '310.4', '310.7.', '310.8.', '606.', '704.5i ', '704.5v ', '704.5w ']
    oracle_path = ROOT / 'data/oracle/oracle-cards-20261114220204.jsonl.gz'
    names = {'Lightning Bolt', 'Unholy Heat', 'Boomerang Basics', 'Liliana Vess', 'Gideon Jura', 'Invasion of Belenon', 'Invasion of Kaladesh', 'Jace Beleren', 'Grizzly Bears', 'Explosive Impact', 'Stifle', 'Volcanic Island'}
    oracle = {}
    with gzip.open(oracle_path, 'rt') as stream:
        for line in stream:
            card = json.loads(line)
            for name in names & {card['name'], *(face['name'] for face in card.get('card_faces', []))}:
                oracle[name] = card
    assert set(oracle) == names
    refs = []
    for relative, methods, disposition in [
        ('Mage.Tests/src/test/java/org/mage/test/cards/planeswalker/GideonTest.java', ['testGideonJuraNoPrevention'], 'pending: real Gideon activation/animation and Leyline prevention bypass; no primitive-only translation'),
        ('Mage.Tests/src/test/java/org/mage/test/cards/battle/BattleDuelTest.java', ['testDefeated', 'testDefeatedStifle'], 'pending: real Siege entry/protector, Impact damage, defeat trigger, transformed cast, Stifle and tokens; non-Siege fixture cannot replace these'),
        ('Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/HexproofTest.java', ['test_Human_CanTargetValid', 'test_Human_CantTargetInvalid', 'test_AI_MustTargetOnlyValid_1', 'test_AI_MustTargetOnlyValid_2'], 'VEIL owner: retain real Liliana Vess +1 discard and -2 library search companions; M03 supplies genuine planeswalker state and signed loyalty-cost primitive only'),
    ]:
        path = reference_root / 'xmage' / relative
        pinned_bytes = subprocess.check_output(['git', '-C', str(reference_root/'xmage'), 'show', '688ee53a9a2dc4646bf0588cd900f2ab91ca45e8:' + relative])
        assert path.read_bytes() == pinned_bytes, 'reference working bytes differ from pinned original: ' + relative
        text = pinned_bytes.decode()
        assert all('void ' + m + '(' in text for m in methods)
        refs.append(dict(engine='xmage', revision=subprocess.check_output(['git', '-C', str(reference_root/'xmage'), 'rev-parse', 'HEAD'], text=True).strip(), path=relative, sha256=sha(path), methods=methods, disposition=disposition, execution_receipts_separate=True))
    assert all(r['revision'] == '688ee53a9a2dc4646bf0588cd900f2ab91ca45e8' for r in refs)
    sources = sorted([*ROOT.glob('crates/mtg-core/src/**/*.rs'), ROOT/'crates/mtg-replay/src/rules.rs', ROOT/'crates/mtg-replay/tests/m03_damage.rs', ROOT/'crates/mtg-cards/tests/m03_damage.rs', ROOT/'crates/mtg-replay/tests/m03_originals.rs', ROOT/'fixtures/m03/damage.json', *ROOT.glob('fixtures/m03-native/*.json'), *ROOT.glob('tools/m03-adapters/*/*.java'), ROOT/'tools/m03_source_receipt.py'])
    return dict(status='source inspection only; no native execution or qualification', source_base=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(), build={'status':'parent granted M03 exclusive BUILD; execution receipts recorded separately', 'Cargo.lock_sha256':sha(ROOT/'Cargo.lock')}, source_sha256={str(p.relative_to(ROOT)):sha(p) for p in sources}, rules={'path':str(rules_path.relative_to(ROOT)), 'sha256':sha(rules_path), 'paragraphs':[line for line in rules if any(line.startswith(p) for p in prefixes)]}, oracle={'path':str(oracle_path.relative_to(ROOT)), 'sha256':sha(oracle_path), 'cards':oracle}, originals=refs, qualifications_granted=0, historical_evidence_modified=False)

if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('output', type=Path)
    parser.add_argument('--reference-root', type=Path, default=Path('/home/aron/Projects/Magic_AI/.tmp/references'))
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    try:
        result = receipt(args.reference_root)
    except Exception as error:
        (args.output/'failure.json').write_text(json.dumps({'error':repr(error)}, indent=2)+'\n')
        raise
    (args.output/'source.json').write_text(json.dumps(result, indent=2, sort_keys=True)+'\n')
