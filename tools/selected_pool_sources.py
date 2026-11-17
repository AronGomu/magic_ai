"""Verify original S02 source bytes independently of mutable runtime sources.

Source roots are pinned committed snapshots. Current inventories report drift;
they never replace historical expected hashes or constitute qualification.
"""
import hashlib
import json
from pathlib import Path

BASE = 'data/selected-pool/source-baselines/'
MANIFEST_SHA256 = '18f7b4b1cf9152cd4d68963e468cd4528871af9960785cd292d4e2b2f840d21e'
FREEZE_INPUTS_SHA256 = 'adec3ae666ef1d251a78e57e729fd082916b274994e570c7c081265f49d20966'
COMMITS = {'recovery': '3c12f2e40548c081e729d65222eef41bb062bb86',
           'freeze': 'd063ebf58ee9780a41e7c0004d297d069e1ed185'}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def encoded(data):
    return (json.dumps(data, sort_keys=True, indent=2, ensure_ascii=False) + '\n').encode()


def is_source(path):
    return path.startswith(('crates/', 'tools/'))


def read_binding(root, logical, binding, expected):
    path = binding['snapshot']
    if path != BASE + 'sha256/' + expected or binding['sha256'] != expected:
        raise ValueError('Historical source binding differs: ' + logical)
    data = (root / path).read_bytes()  # never fall back to live source
    git_blob = hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()
    if sha(data) != expected or git_blob != binding['git_blob']:
        raise ValueError('Tampered historical source: ' + logical)
    return data


class HistoricalSources:
    def __init__(self, root):
        self.root = Path(root)
        raw = (self.root / BASE / 'manifest.json').read_bytes()
        if sha(raw) != MANIFEST_SHA256:
            raise ValueError('Historical source manifest changed')
        self.manifest = json.loads(raw)
        raw = (self.root / BASE / 'freeze-inputs.json').read_bytes()
        if sha(raw) != FREEZE_INPUTS_SHA256:
            raise ValueError('Historical freeze input identity changed')
        self.freeze = json.loads(raw)
        for name, context in self.manifest['contexts'].items():
            if context['commit'] != COMMITS[name]:
                raise ValueError('Unexpected historical source commit')
        if self.freeze['commit'] != COMMITS['freeze']:
            raise ValueError('Unexpected historical freeze commit')
        self.verified = {}

    def verify(self, context, inputs):
        bindings = self.manifest['contexts'][context]['source_bindings']
        expected_paths = {p for p in inputs if is_source(p)}
        if set(bindings) != expected_paths:
            raise ValueError('Incomplete historical source binding set: ' + context)
        for path in sorted(expected_paths):
            self.read(context, path, inputs[path])
        return len(bindings)

    def read(self, context, logical, expected=None):
        binding = self.manifest['contexts'][context]['source_bindings'][logical]
        data = read_binding(self.root, logical, binding, expected or binding['sha256'])
        self.verified[(context, logical)] = sha(data)
        return data


def runtime_inventory(root):
    paths = sorted({p for p in (root / 'crates').rglob('*.rs')} |
                   {p for p in (root / 'crates').rglob('Cargo.toml')} |
                   {p for p in [root / 'Cargo.toml', root / 'Cargo.lock'] if p.is_file()})
    return {str(p.relative_to(root)): sha(p.read_bytes()) for p in paths}


def current_audit(root, recovery):
    historical = HistoricalSources(root)
    verified = historical.verify('recovery', recovery['input_hashes'])
    historical.verify('freeze', historical.freeze['input_hashes'])
    if sha((root / historical.manifest['contexts']['recovery']['evidence_path']).read_bytes()) != historical.manifest['contexts']['recovery']['evidence_sha256']:
        raise ValueError('Historical recovery evidence changed')
    current = runtime_inventory(root)
    original = {p: h for p, h in recovery['input_hashes'].items() if p.startswith('crates/')}
    drift = [{'path': p, 'historical_sha256': h, 'current_sha256': current.get(p),
              'status': 'removed' if p not in current else 'changed'}
             for p, h in sorted(original.items()) if current.get(p) != h]
    added = {p: h for p, h in current.items() if p not in original}
    # This identity is deliberately NOT the runner's engine_source_hash.
    # No binaries are built or historical tests relabeled for this inventory.
    regenerators = {str(p.relative_to(root)): sha(p.read_bytes()) for p in [
        root / 'tools/freeze_selected_pool.py', root / 'tools/selected_pool_sources.py',
        root / 'tools/test_selected_pool_freeze.py', root / 'tools/test_selected_pool_sources.py']}
    return {'schema': 1, 'historical_sources_verified': verified,
            'historical_source_commits': COMMITS,
            'source_manifest_sha256': MANIFEST_SHA256,
            'historical_frozen_pool_sha256': historical.freeze['pool_sha256'],
            'current_runtime_source_inventory': current,
            'current_source_inventory_sha256': sha(encoded(current)),
            'current_regenerator_hashes': regenerators,
            'runtime_drift': drift, 'current_additional_sources': added,
            'evidence_scope': 'Saved matrix/test evidence remains historical. Runtime drift requires explicit downstream source applicability/validation; no current-source qualification inferred.',
            'qualification_promoted': False}
