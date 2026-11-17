"""Negative mutations of actual pinned native projections, not invented answers."""
import copy,hashlib,io,json,tarfile,tempfile,unittest
from pathlib import Path
from verify_m01_native import ROOT,CASES,compare_projections,pristine_archive
class NativeComparisonTests(unittest.TestCase):
 def case(self,name='blueBlackFixedObjects'):
  case=json.loads((ROOT/'fixtures/m01-native'/(name+'.json')).read_text())
  golden=json.loads((ROOT/'fixtures/m01-native-expected'/(name+'.json')).read_text())
  return case,{engine:copy.deepcopy(golden) for engine in ('rust','forge','xmage')}
 def test_complete_native_goldens_match_initial_contract_and_all_checkpoints(self):
  for name in CASES:
   case,projections=self.case(name);self.assertTrue(compare_projections(case,projections)['exact'])
 def test_missing_engine_checkpoint_context_or_field_is_rejected(self):
  for mutation in ('engine','checkpoint','context','field'):
   case,p=self.case()
   if mutation=='engine':del p['forge']
   elif mutation=='checkpoint':p['forge']['checkpoints'].pop()
   elif mutation=='context':del p['forge']['checkpoints'][1]['candidates']['blue_b']
   else:del p['forge']['checkpoints'][0]['objects'][0]['colors']
   with self.assertRaises(ValueError,msg=mutation):compare_projections(case,p)
 def test_wrong_initial_characteristics_fail_even_if_all_engines_are_forged_identically(self):
  for field,value in [('cost','0'),('colors',['Red']),('types',['Artifact']),('power',3),('subtypes',[])]:
   case,p=self.case()
   for projection in p.values():projection['checkpoints'][0]['objects'][1][field]=value
   with self.assertRaises(ValueError,msg=field):compare_projections(case,p)
 def test_player_noncreature_permanent_and_own_target_restriction_changes_fail(self):
  for source,target in [('blue_b','Player:One'),('black_b','Player:One'),('bounce_b','bauble_a')]:
   case,p=self.case();row=p['forge']['checkpoints'][1];row['candidates'][source].append(target);row['candidates'][source].sort()
   with self.assertRaises(ValueError,msg=source):compare_projections(case,p)
  case,p=self.case();p['xmage']['checkpoints'][1]['candidates']['blue_a'].remove('bear')
  with self.assertRaises(ValueError):compare_projections(case,p)
 def test_fixed_set_control_source_departure_identity_and_expiry_changes_fail(self):
  for index in (2,3,4,5,7,8):
   case,p=self.case();p['xmage']['checkpoints'][index]['objects'][1]['original_battlefield_identity']=not p['xmage']['checkpoints'][index]['objects'][1]['original_battlefield_identity']
   with self.assertRaises(ValueError,msg=str(index)):compare_projections(case,p)
 def test_partial_damage_redistribution_or_missing_cost_is_rejected(self):
  for mutation in ('damage','cost','allocation'):
   case,p=self.case('partialMultiTarget');row=p['forge']['checkpoints'][3]
   if mutation=='damage':row['objects'][2]['damage']=4
   elif mutation=='cost':p['forge']['checkpoints'][1]['mana'][0][3]=1
   else:row['allocations'][0]['amount']=0
   with self.assertRaises(ValueError,msg=mutation):compare_projections(case,p)
 def test_identically_forged_allocations_fail_the_input_contract(self):
  case,p=self.case('partialMultiTarget')
  for projection in p.values():
   for row in projection['checkpoints'][1:]:row['allocations'][0]['amount']=1
  with self.assertRaises(ValueError):compare_projections(case,p)
 def test_native_original_source_bytes_and_archive_hash_are_required(self):
  with tempfile.TemporaryDirectory() as td:
   root=Path(td);archive=root/'forge.tar';files={}
   with tarfile.open(archive,'w') as tar:
    for n in range(1001):
     name='src/C'+str(n)+'.java';data=str(n).encode();info=tarfile.TarInfo(name);info.size=len(data);tar.addfile(info,io.BytesIO(data));files[name]=hashlib.sha256(data).hexdigest()
   expected={'archive_sha256':hashlib.sha256(archive.read_bytes()).hexdigest()}
   self.assertEqual(pristine_archive(root,'forge',files,expected)['original_files_checked'],1001)
   files['src/C0.java']='0'*64
   with self.assertRaises(ValueError):pristine_archive(root,'forge',files,expected)
   with self.assertRaises(ValueError):pristine_archive(root,'forge',{}, {'archive_sha256':'0'*64})
