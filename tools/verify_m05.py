"""Fresh bounded native intermediate comparison with source integrity negatives."""
import copy,hashlib,json,sys,xml.etree.ElementTree as ET
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];BASE=ROOT/'artifacts/m05'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):return json.loads(p.read_text())
def require(v,msg):
 if not v:raise ValueError(msg)
def compare(records,native):
 count=0
 for seat in ['One','Two']:
  for bypass in [False,True]:
   key=f'{seat}-{str(bypass).lower()}';r,points=records[key];n=native['bypass' if bypass else 'prevent']
   require(r['schema']==44,'schema')
   for stage,index in [('initial',0),('animated',1),('afterBolt',2)]:
    for view in r['checkpoints'][points[index]]['observations']:
     obj=next(o for o in view['state']['public_objects'] if o['id']==1)
     c=next((c for c in view['creatures'] if c['object']==1),None)
     p=dict(creature=c is not None,damage=c['damage'] if c else 0,loyalty=obj['counters']['Loyalty'],power=c['power'] if c else 0,toughness=c['toughness'] if c else 0)
     require(p==n[stage],f'{key}/{stage}: {p} != {n[stage]}');count+=1
 return count

def verify():
 nroot=BASE/'native-03';ctx=read(nroot/'context.json');receipt=read(nroot/'receipt.json')
 require(ctx['revision']==read(ROOT/'data/reference-engines.json')['xmage']['revision'],'native pin')
 require(sha(nroot/'upstream.tar')==ctx['archive_sha256'],'archive hash')
 require(sha(ROOT/'tools/m05-adapters/MagicAiM05Test.java')==ctx['adapter_sha256'],'adapter hash')
 require(receipt['exit_code']==0 and receipt['sources_unchanged'],'execution')
 require(bool(receipt.get('compiled')),'compiled manifest missing')
 require(all(sha(nroot/'compiled'/n)==h for n,h in receipt['compiled'].items()),'compiled output drift')
 files=read(nroot/'sources.json');require(all(sha(nroot/'xmage'/n)==h for n,h in files.items()),'native source drift')
 suite=ET.parse(nroot/'TEST-org.mage.test.magicai.MagicAiM05Test.xml').getroot();require(all(int(suite.attrib[k])==v for k,v in dict(tests=2,errors=0,failures=0,skipped=0).items()),'junit')
 native={n:read(nroot/'results'/f'{n}.json') for n in ['bypass','prevent']}
 require(all(sha(nroot/'results'/n)==h for n,h in receipt['results'].items()),'native result hash')
 records={f'{s}-{b}':(read(BASE/'runtime-final'/f'{s}-{b}.json'),read(BASE/'runtime-final'/f'{s}-{b}-points.json')) for s in ['One','Two'] for b in ['true','false']}
 comparisons=compare(records,native)
 negatives=[]
 for name in ['native-damage','rust-loyalty','schema']:
  rs=copy.deepcopy(records);ns=copy.deepcopy(native)
  if name=='native-damage':ns['bypass']['afterBolt']['damage']=0
  elif name=='rust-loyalty':
   r,p=rs['One-true'];r['checkpoints'][p[2]]['observations'][1]['state']['public_objects'][0]['counters']['Loyalty']=6
  else:rs['One-true'][0]['schema']=43
  try:compare(rs,ns)
  except ValueError as e:negatives.append(dict(mutation=name,rejected=str(e)))
  else:raise ValueError('accepted negative '+name)
 # Actual byte integrity mutation checked with the same manifest predicate.
 p=nroot/'results/bypass.json';require(hashlib.sha256(p.read_bytes()+b' ').hexdigest()!=receipt['results'][p.name],'integrity negative');negatives.append(dict(mutation='native-result-bytes',rejected='manifest mismatch'))
 return dict(comparisons=comparisons,negatives=negatives,native_receipt_sha256=sha(nroot/'receipt.json'),rust_records={k:sha(BASE/'runtime-final'/f'{k}.json') for k in records},claim='bounded companion only; no original translation/card qualification')
if __name__=='__main__':
 result=verify();out=ROOT/'docs/m05/comparison.json';out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
