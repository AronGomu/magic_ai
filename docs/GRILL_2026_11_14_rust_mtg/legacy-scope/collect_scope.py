"""Capture public featured lists. This is explicitly NOT the all-variants corpus."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import unquote
from datetime import datetime, timezone
import json, re, requests, hashlib, gzip
from bs4 import BeautifulSoup
ROOT = Path(__file__).resolve().parent
ranking = json.loads((ROOT / "archetypes.json").read_text())
(ROOT / "sources").mkdir(exist_ok=True)
(ROOT / "featured-decks").mkdir(exist_ok=True)
def collect(a):
    slug=a["path"].split("/")[-1]
    url="https://www.mtggoldfish.com"+a["path"]+"?format=legacy"
    cache=ROOT / "sources" / (slug+".html.gz")
    try:
        if cache.exists():
            html=gzip.decompress(cache.read_bytes()).decode()
        else:
            r=requests.get(url, timeout=30)
            r.raise_for_status()
            html=r.text
            cache.write_bytes(gzip.compress(html.encode()))
        m=re.search(r"initializeDeckComponents\('[^']+', '([0-9]+)', \"([^\"]+)\"",html)
        if not m: raise ValueError("No featured deck payload")
        deck_id,encoded=m.groups()
        page_text=BeautifulSoup(html,"html.parser").get_text(" ",strip=True)
        date_match=re.search(r"Deck Date: ([A-Za-z]+ \d{1,2}, \d{4})",page_text)
        deck_date=datetime.strptime(date_match[1],"%b %d, %Y").date().isoformat() if date_match else None
        deck_text=unquote(encoded)
        rows=[]
        side=False
        for line in deck_text.splitlines():
            if line.lower()=="sideboard": side=True; continue
            if not line.strip(): continue
            c=re.fullmatch(r"(\d+) (.+)",line)
            if not c: raise ValueError("Unparsed deck row: "+line)
            rows.append(dict(quantity=int(c[1]),name=c[2],zone="sideboard" if side else "main"))
        (ROOT / "featured-decks" / (slug+".txt")).write_text(deck_text)
        return dict(**a,status="featured_only",source=url,deck_id=deck_id,deck_date=deck_date,cards=rows,source_sha256=hashlib.sha256(html.encode()).hexdigest())
    except Exception as e:
        return dict(**a,status="unavailable",source=url,error=str(e))
with ThreadPoolExecutor(max_workers=3) as pool:
    decks=list(pool.map(collect,ranking["archetypes"]))
manifest=dict(captured_at=datetime.now(timezone.utc).isoformat(),status="INCOMPLETE: featured lists only, NOT all observed variants",scope=ranking,decks=decks)
(ROOT / "featured-inventory.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
cards=sorted({c["name"] for d in decks for c in d.get("cards",[])},key=str.casefold)
(ROOT / "provisional-card-names.txt").write_text("\n".join(cards)+"\n")
print(json.dumps(dict(featured_lists=sum(d["status"]=="featured_only" for d in decks),unique_card_names=len(cards),failures=[dict(archetype=d["archetype"],error=d["error"]) for d in decks if d["status"]=="unavailable"])))
