"""Index immutable attempt receipts for the bounded M05 handoff."""
import gzip,hashlib,json,re,shutil
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];BASE=ROOT/'artifacts/m05';OUT=ROOT/'docs/m05'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 attempts={}
 dest=OUT/'attempts';dest.mkdir(exist_ok=True)
 for p in sorted(BASE.glob('*/receipt.json')):
  name=p.parent.name;receipt=json.loads(p.read_text())
  if name=='native-03':pass # Already archived as native-receipt.json.gz.
  elif p.stat().st_size>100000:
   with gzip.open(dest/(name+'.json.gz'),'wb') as f:f.write(p.read_bytes())
  else:shutil.copy2(p,dest/(name+'.json'))
  log=p.parent/'output.log';matches=re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored',log.read_text() if log.exists() else '')
  attempts[name]=dict(receipt_sha256=sha(p),exit_code=receipt['exit_code'],passed=sum(int(x[1]) for x in matches),failed=sum(int(x[2]) for x in matches),ignored=sum(int(x[3]) for x in matches))
 p=BASE/'host-02/interruption.json';shutil.copy2(p,dest/'host-02-interruption.json')
 final=['core-03','regressions-01','host-01','interactions-final','native-clean-03','comparison-final','clippy-final','fmt-check-final','host-m01-final','host-m02-final','host-siege-final','host-loyalty-final','shared-final']
 assert all(attempts[n]['exit_code']==0 for n in final), 'missing/failing final checks'
 sources=json.loads((BASE/'interactions-final/sources.json').read_text())
 assert all(sha(ROOT/n)==h for n,h in sources.items() if n.startswith('crates/') and n.endswith('.rs')), 'Rust drift since final interaction evidence'
 with gzip.open(OUT/'rust-sources.json.gz','wb') as f:f.write((BASE/'interactions-final/sources.json').read_bytes())
 owned=[]
 for p in Path('/proc').glob('[0-9]*'):
  try:
   cwd=(p/'cwd').resolve();comm=(p/'comm').read_text().strip()
   if comm in ['cargo','rustc','java','mvn','qmake','qmake6','make'] or comm.startswith(('mtg-desktop','m01_live-','m02_live-','m03b_live-','m03b_session-','m01_session-','m02_session-','decision_contract-','veil_session-','veil_loyalty_','b01_live-')):
    if cwd.is_relative_to(ROOT):owned.append(dict(pid=p.name,comm=comm,cwd=str(cwd)))
  except (OSError,RuntimeError):pass
 assert not owned,owned
 result=dict(base='fda13febd7fa860b77c62436528968ba31565dc6',evidence_root=str(BASE),recording_schema=44,final_checks=final,attempts=attempts,interrupted_attempt=dict(name='host-02',receipt_sha256=sha(BASE/'host-02/interruption.json'),b01_passed=True),comparison_sha256=sha(OUT/'comparison.json'),pins_sha256=sha(OUT/'pins.json'),source_manifest_sha256=sha(BASE/'interactions-final/sources.json'),runtime_output_environment={'MAGIC_M05_OUTPUT':str(BASE/'runtime-final')},build_released=True,owned_processes=owned,no_agents=True,no_remote_or_merge=True,review='self-reviewed; parent review pending',full_ticket_closed=False,card_qualification_credit=0,original_translation_credit=0)
 (OUT/'receipt.json').write_text(json.dumps(result,indent=2)+'\n')
 print(json.dumps(dict(final_checks=final,build_released=True)))
if __name__=='__main__':main()
