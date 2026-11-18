"""Package exact append-only receipts; executables stay frozen ticket-local.

Source blobs are content-addressed to retain every failed source version without
duplicating whole workspaces. This command must follow all serial BUILD checks.
"""
import gzip
import hashlib
import io
import json
from pathlib import Path
import shutil
import tarfile

from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save

BASE = ROOT / 'artifacts/m06-integration'
DOC = ROOT / 'docs/m06-integration'


def compressed(path, content):
    if path.exists():
        assert gzip.decompress(path.read_bytes()) == content
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(gzip.compress(content, mtime=0))
    return str(path.relative_to(DOC))


def copy(p, dest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    if dest.exists():
        assert sha(p) == sha(dest)
    else:
        shutil.copy2(p, dest)


def main():
    for name in ['final-libraries-v11', 'final-runtime-v11', 'final-clippy-v11', 'final-format-check-v11', 'host-stability-v11', 'runtime-compare-v11', 'runtime-negative-v11', 'mirror-comparison-v11', 'mirror-negative-v11']:
        assert json.loads((BASE / name / 'receipt.json').read_text())['exit_code'] == 0, name
    attempts = []
    blobs = {}
    binaries = {}
    for attempt in sorted(BASE.iterdir()):
        manifest = attempt / 'sources.json'
        if not manifest.exists():
            continue
        row = dict(attempt=attempt.name, source_manifest_sha256=sha(manifest),
                   source_manifest=compressed(DOC / 'manifests' / (sha(manifest) + '.json.gz'), manifest.read_bytes()))
        destination = DOC / 'attempts' / attempt.name
        for p in sorted(attempt.glob('*')):
            if p.is_file() and p != manifest:
                copy(p, destination / p.name)
        receipt = attempt / 'receipt.json'
        if receipt.exists():
            recorded = json.loads(receipt.read_text())
            assert recorded['source_manifest_sha256'] == sha(manifest)
            assert recorded['log_sha256'] == sha(attempt / 'output.log')
            assert all(sha(ROOT / p) == digest for p, digest in recorded['binaries'].items())
        row['machine_exit_code'] = json.loads(receipt.read_text())['exit_code'] if receipt.exists() else None
        row['command_and_exit_receipt'] = str((destination / 'receipt.json').relative_to(DOC)) if receipt.exists() else None
        inputs = json.loads(manifest.read_text())
        for p in (attempt / 'source').rglob('*'):
            if p.is_file():
                digest = sha(p)
                expected = inputs.get(str(p.relative_to(attempt / 'source')))
                assert expected == digest, str(p)
                blobs.setdefault(digest, p)
        for p in (attempt / 'binaries').rglob('*'):
            if p.is_file():
                p.chmod(0o555)
                binaries[str(p.relative_to(ROOT))] = sha(p)
        attempts.append(row)
    # Preserve the content-addressed compilation inputs from every early/final attempt.
    archive = DOC / 'source-blobs.tar.gz'
    with archive.open('xb') as raw:
        with gzip.GzipFile(filename='', fileobj=raw, mode='wb', mtime=0) as gz:
            with tarfile.open(fileobj=gz, mode='w') as tar:
                for digest, p in sorted(blobs.items()):
                    content = p.read_bytes()
                    assert hashlib.sha256(content).hexdigest() == digest
                    info = tarfile.TarInfo(digest)
                    info.size = len(content)
                    info.mode = 0o444
                    tar.addfile(info, io.BytesIO(content))
    save(DOC / 'attempts.json', attempts)
    save(DOC / 'frozen-executables.json', binaries)
    for p in (BASE / 'rust-results-v11').glob('*.json'):
        compressed(DOC / 'runtime' / (p.name + '.gz'), p.read_bytes())
    for name in ('rust-results-v11-receipt.json', 'comparison-v11.json'):
        copy(BASE / name, DOC / 'runtime' / name)
    for seat in ('One', 'Two'):
        copy(BASE / 'native/runs/xmage/m06-runtime-01/results' / ('trace-' + seat + '.json'),
             DOC / 'runtime' / ('native-trace-' + seat + '.json'))
    native = BASE / 'mirrors'
    for p in (native / 'oracle').glob('*.json'):
        copy(p, DOC / 'mirrors/oracle' / p.name)
    copy(native / 'preparation.json', DOC / 'mirrors/preparation.json')
    copy(native / 'comparison-v11.json', DOC / 'mirrors/comparison.json')
    for family in ('control', 'talent', 'cutter'):
        source = native / 'runs' / family
        for p in source.glob('*.json'):
            if p.name in ('sources.json', 'receipt.json'):
                compressed(DOC / 'mirrors' / family / (p.name + '.gz'), p.read_bytes())
            else:
                copy(p, DOC / 'mirrors' / family / p.name)
        for name in ('maven.log', 'junit.xml'):
            copy(source / name, DOC / 'mirrors' / family / name)
        for directory in ('inputs', 'results'):
            for p in (source / directory).glob('*.json'):
                copy(p, DOC / 'mirrors' / family / directory / p.name)
        for p in (native / 'rust-v11' / family).glob('*.json'):
            compressed(DOC / 'mirrors/rust' / family / (p.name + '.gz'), p.read_bytes())
    for name in ('context.json', 'receipt.json', 'execution.jsonl'):
        copy(native / 'rust-v11' / name, DOC / 'mirrors/rust' / name)
    old = json.loads((BASE / 'host-contracts-final/sources.json').read_text())
    final = json.loads((BASE / 'final-libraries-v11/sources.json').read_text())
    delta = {p: dict(host_v7=old.get(p), final_v11=final.get(p))
             for p in set(old) | set(final)
             if (p.endswith(('.rs', '.toml')) or p == 'Cargo.lock') and old.get(p) != final.get(p)}
    save(DOC / 'receipt.json', dict(
        evidence_root=str(BASE),
        base='59e4ea475deabb315eb7ad9d2b14751ed00c8a23', accepted_main='dd9ad16b9d64b74ce1a3f791d9331e6aed274293',
        recording_schema=43, final_source_manifest_sha256=sha(BASE / 'final-libraries-v11/sources.json'),
        final_checks=['final-libraries-v11', 'final-runtime-v11', 'final-clippy-v11', 'final-format-check-v11',
                      'host-stability-v11', 'runtime-compare-v11', 'runtime-negative-v11',
                      'mirror-rust-v11', 'mirror-control', 'mirror-talent', 'mirror-cutter',
                      'mirror-comparison-v11', 'mirror-negative-v11'],
        prior_focused_host_check='host-runtime-v10', prior_full_host_check='host-contracts-final', prior_full_host_source_delta=delta,
        retained_early_receipt_limit='attempt-01..15 lack machine command/exit receipts; raw logs and exact source versions retained. attempt-10 failed executable unavailable. attempt-15 executable retained.',
        isolation='Headless default Rust features; native Java headless; no DISPLAY/WAYLAND_DISPLAY/WAYLAND_SOCKET, no global input or workspace interaction.',
        qualification_credit=0, parent_review='pending',
        package_files={str(p.relative_to(DOC)): sha(p) for p in sorted(DOC.rglob('*')) if p.is_file()}))


if __name__ == '__main__':
    main()
