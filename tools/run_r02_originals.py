"""Run retained original classes unchanged, serially, after explicit BUILD grant.

Originals are mechanic/AI companion evidence, not translations of R02 fixtures.
Failures, disabled and skipped JUnit cases are retained without qualification.
"""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import xml.etree.ElementTree as ET
from prepare_r02_native import HISTORY, SPECS, inventory, check_snapshot
from r02_provenance import environment, freeze
from r02 import ROOT, inputs, read, require, save, sha


def run(base, output, granted):
    require(granted, 'M01 owns BUILD; explicit slot grant required')
    output.mkdir(parents=True, exist_ok=False)
    prep = read(base/'preparation.json')
    require(prep['inputs'] == inputs(), 'stale preparation')
    manifest = read(ROOT/'data/r02/originals/manifest.json')
    cache = output/'m2'
    subprocess.run(['cp','-a','--reflink=auto',str(HISTORY/'.tmp/m2'),str(cache)], check=True)
    for case in manifest['cases']:
        engine = case['engine']; source = base/engine
        require(check_snapshot(source, prep['sources'][engine]['files']), 'source drift')
        require(sha(source/case['source']) == case['sha256'], 'original source drift')
        name = Path(case['source']).stem; out = output/engine/name; out.mkdir(parents=True)
        module, _ = SPECS[engine]
        command = [str(HISTORY/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'), '-B','-ntp',
                   '-Dmaven.repo.local='+str(cache), '-pl',module,'-am','-Dtest='+name,
                   '-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','test']
        # Remove only prior generated reports in this ticket-local snapshot so
        # a failure cannot inherit old JUnit success. Historical trees untouched.
        reports = source/module/'target/surefire-reports'
        if reports.exists(): shutil.rmtree(reports)
        context = {'command':command,'cwd':str(source),'revision':case['revision'],
                   'original_source_sha256':case['sha256'], 'inputs':inputs(),
                   'preparation_sha256':sha(base/'preparation.json')}
        save(out/'context.json',context)
        with (out/'maven.log').open('x') as log:
            r = subprocess.run(command,cwd=source,env=environment(),stdout=log,stderr=subprocess.STDOUT)
        dispositions=[]
        for report in reports.glob('TEST-*.xml') if reports.exists() else []:
            shutil.copy2(report,out/report.name)
            for test in ET.parse(report).getroot().iter('testcase'):
                dispositions.append({'class':test.get('classname'),'method':test.get('name'),
                                     'status':'failed' if test.find('failure') is not None or test.find('error') is not None else 'disabled-or-skipped' if test.find('skipped') is not None else 'passed'})
        compiled=freeze(source,out)
        save(out/'receipt.json',{**context,'exit_code':r.returncode,'dispositions':dispositions,
             'source_unchanged':check_snapshot(source,prep['sources'][engine]['files']),
             'files':{p.name:sha(p) for p in out.iterdir() if p.is_file()},
             'compiled':compiled, 'equivalent_to_r02':False})


if __name__ == '__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('base',type=Path);p.add_argument('output',type=Path);p.add_argument('--build-slot-granted',action='store_true');a=p.parse_args()
    run(a.base.resolve(),a.output.resolve(),a.build_slot_granted)
