"""Mutate disposable evidence copies only; never rewrite a native/source receipt."""
import json,shutil,tempfile,unittest
from pathlib import Path
from verify_m06_runtime import ROOT_EVIDENCE,verify,rust,native
BASE=ROOT_EVIDENCE/'native';EXECUTION=ROOT_EVIDENCE/'final-runtime-v11';RESULTS=ROOT_EVIDENCE/'rust-results-v11'
class RuntimeGates(unittest.TestCase):
 def rust_copy(self,directory):
  result=Path(directory)/RESULTS.name;shutil.copytree(RESULTS,result);shutil.copy2(RESULTS.parent/(RESULTS.name+'-receipt.json'),result.parent/(result.name+'-receipt.json'));return result
 def native_copy(self,directory):
  base=Path(directory)
  for name in ['xmage','xmage.tar','m2','preparation.json']:(base/name).symlink_to(BASE/name)
  out=base/'runs/xmage/m06-runtime-01';shutil.copytree(BASE/'runs/xmage/m06-runtime-01',out);return base,out
 def test_actual_intermediate_runtime_comparison(self):self.assertTrue(verify(BASE,EXECUTION,RESULTS)['exact_runtime_intermediate'])
 def test_changed_opponent_observation_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   result=self.rust_copy(d);p=result/'record-One.json';r=json.loads(p.read_text());r['checkpoints'][4]['observations'][1]['characteristics']['1']['colors']=[];p.write_text(json.dumps(r))
   with self.assertRaises(ValueError):rust(EXECUTION,result)
 def test_changed_trace_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   result=self.rust_copy(d);p=result/'trace-Two.json';r=json.loads(p.read_text());r[2]['power']=99;p.write_text(json.dumps(r))
   with self.assertRaises(ValueError):rust(EXECUTION,result)
 def test_failed_native_execution_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   base,out=self.native_copy(d);p=out/'receipt.json';r=json.loads(p.read_text());r['exit_code']=1;p.write_text(json.dumps(r))
   with self.assertRaises(ValueError):native(base)
 def test_native_output_drift_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   base,out=self.native_copy(d);p=out/'results/trace-One.json';r=json.loads(p.read_text());r[3]['flying']=False;p.write_text(json.dumps(r))
   with self.assertRaises(ValueError):native(base)
 def test_native_junit_drift_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   base,out=self.native_copy(d);p=out/'junit.xml';p.write_bytes(p.read_bytes()+b'\n')
   with self.assertRaises(ValueError):native(base)
 def test_missing_receipt_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   with self.assertRaises(FileNotFoundError):native(Path(d))
if __name__=='__main__':unittest.main()
