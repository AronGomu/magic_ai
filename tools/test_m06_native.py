"""Negative gates operate on isolated copies, leaving native receipts immutable."""
import json,tempfile,unittest,shutil
from pathlib import Path
from verify_m06_native import verify
from compare_damage_scenarios import ROOT

class Gates(unittest.TestCase):
 def test_live_companion(self):
  self.assertTrue(verify(ROOT/'artifacts/m06/native',ROOT/'artifacts/m06/rust/belenon.json')['exact_companion'])
 def test_modified_rust_checkpoint_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   p=Path(d)/'belenon.json'
   for f in (ROOT/'artifacts/m06/rust').iterdir():shutil.copy2(f,Path(d)/f.name)
   p.write_text(json.dumps(dict(anthem_white=False,anthem_enchantment=True,power=3,toughness=3)))
   with self.assertRaises((ValueError,AssertionError)):verify(ROOT/'artifacts/m06/native',p)
 def native_copy(self,directory):
  base=Path(directory);original=ROOT/'artifacts/m06/native'
  for name in ['xmage','xmage.tar','m2','preparation.json']:(base/name).symlink_to(original/name)
  out=base/'runs/xmage/m06-original-01'
  shutil.copytree(original/'runs/xmage/m06-original-01',out)
  return base,out
 def test_failed_native_receipt_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   base,out=self.native_copy(d);p=out/'receipt.json';receipt=json.loads(p.read_text());receipt['exit_code']=1;p.write_text(json.dumps(receipt))
   with self.assertRaises(ValueError):verify(base,ROOT/'artifacts/m06/rust/belenon.json')
 def test_modified_native_junit_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   base,out=self.native_copy(d);p=out/'junit.xml';p.write_bytes(p.read_bytes()+b'\n')
   with self.assertRaises(ValueError):verify(base,ROOT/'artifacts/m06/rust/belenon.json')
 def test_missing_receipt_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   with self.assertRaises(FileNotFoundError):verify(Path(d),ROOT/'artifacts/m06/rust/belenon.json')
if __name__=='__main__':unittest.main()
