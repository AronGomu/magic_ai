"""Exercise the frozen preservation audit against altered historical evidence."""
import copy
import json
import subprocess
from compare_damage_scenarios import ROOT, sha


def main():
    out = ROOT / 'artifacts/dauthi-audit-rejections'
    out.mkdir(exist_ok=False)
    helper = ROOT / 'artifacts/dauthi-verified-binaries/audit_dauthi_upgrade'
    source = ROOT / 'artifacts/gust-views/witchCycle/recording.json'
    old = json.loads(source.read_text())
    variants = [('valid', old)]
    for key, value in [('schema', 36), ('engine_source_hash', 'wrong'), ('content_hash', 'wrong')]:
        bad = copy.deepcopy(old)
        bad[key] = value
        variants.append((key, bad))
    bad = copy.deepcopy(old)
    bad['checkpoints'][-1]['state_hash'] = '0' * 64
    variants.append(('full-state-hash', bad))
    bad = copy.deepcopy(old)
    bad['checkpoints'][-1]['observations'][0]['state']['life'][0] += 1
    variants.append(('observation', bad))
    rows = []
    for name, value in variants:
        input_path, output_path = out / (name + '.input.json'), out / (name + '.output.json')
        input_path.write_text(json.dumps(value))
        run = subprocess.run([str(helper), str(input_path), str(output_path)], cwd=ROOT, capture_output=True, timeout=30)
        log = out / (name + '.log')
        log.write_bytes(run.stdout + run.stderr)
        if name == 'valid':
            assert run.returncode == 0 and output_path.exists()
        else:
            assert run.returncode != 0 and not output_path.exists(), name
        rows.append({'name': name, 'exit_code': run.returncode, 'input': str(input_path.relative_to(ROOT)),
                     'input_sha256': sha(input_path), 'log': str(log.relative_to(ROOT)), 'log_sha256': sha(log),
                     'output_created': output_path.exists()})
    report = {'source': str(source.relative_to(ROOT)), 'source_sha256': sha(source),
              'helper': str(helper.relative_to(ROOT)), 'helper_sha256': sha(helper),
              'valid_runs': 1, 'tampered_inputs_rejected': 5, 'commands': rows}
    (out / 'verification.json').write_text(json.dumps(report, indent=2) + '\n')
    print('Verified baseline and rejected five altered historical inputs without output')


if __name__ == '__main__':
    main()
