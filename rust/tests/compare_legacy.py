"""Offline differential fixtures; only synthetic lyric text, no provider or GUI calls."""
import json
import math
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
RUST = ROOT / "rust"

def fixtures():
    cases = []
    def add(op, **kwargs):
        cases.append(dict(op=op, **kwargs))
    for text in ["Işıklar İçinde Café", "ŞARKI sözleri", "Crème brûlée", "空 白", "123_a", "", "İ ı I i", "ＡＢＣ ²"]:
        add("normalize", text=text)
    for title in ["Artist - Song | Official Video", "Duman – Şarkı (Resmi Klip)", "Official Audio | Midnight Sky", "Channel | Artist — Track", "", "Track feat. Singer", "Song｜Official Music Video"]:
        add("clean_title", text=title)
        add("pairs", title=title, artist="ArtistVEVO")
    for query, name in [("To Glory", "The Road to Glory"), ("Song", "Song (Live)"), ("", ""), ("Live", "Live"), ("Track", "Artist (Track)")]:
        add("title_score", query=query, name=name)
    for artist in ["Artist", "Other", ""]:
        add("pair_score", artist="Artist", title="Song", name="Song", candidate_artist=artist)
    for offset in [-500,0,500]:
        add("lrc", text=f"[offset:{offset}]\n[00:02][00:01.25]Line\n[00:00.1]Producer: Test\n[00:03.5]Last")
    add("lrc", text="[00:02]First\n[00:02]Second\n[00:03]作词：Test")
    add("synced", text=json.dumps([{"text":"Two","time":{"total":2.5}},7,{"text":"One","time":1}]))
    add("synced", text="[00:01]LRC fallback")
    add("plain", text="\n[Intro]\nOne\n Two \n\nThree")
    for count in [0,1,4,80]:
        for duration in [0,30,31,200]:
            add("estimate", count=count, duration=duration)
    for position in [0,10,15,20,100]:
        for scroll in [-2,0,2]:
            add("index", times=[10,20,30], position=position, scroll=scroll)
    def candidate(source,sim,duration,verified,synced=True):
        return dict(source=source,name="Song",artist="Artist",sim=sim,duration=duration,verified=verified,lrc="[00:01]One\n[00:02]Two\n[00:03]Three" if synced else "",plain="" if synced else "One\nTwo\nThree\nFour")
    groups=[
        [candidate("LRCLIB",.95,202,True),candidate("Other",.5,0,False),candidate("Plain",.8,200,False,False)],
        [candidate("Weak",.5,200,True),candidate("Far",.95,400,True)],
        [candidate("Plain",.8,200,True,False)],
        [candidate("A",.85,200,True),candidate("B",.85,200,True)],
        [],
    ]
    for group in groups:
        for manual in [False,True]:
            add("rank", candidates=group,duration=200,manual=manual)
    return cases

def evaluate(lo, v):
    op=v["op"]
    if op=="normalize": return lo["norm_tokens"](v["text"])
    if op=="clean_title": return lo["clean_title"](v["text"])
    if op=="pairs":
        pairs=lo["guess_pairs"](v["title"],v["artist"])
        return dict(pairs=pairs,queries=lo["make_queries"](pairs))
    if op=="title_score": return lo["title_score"](lo["norm_tokens"](v["query"]),v["name"])
    if op=="pair_score": return lo["pair_sim"](lo["norm_tokens"](v["artist"]),lo["norm_tokens"](v["title"]),v["name"],v["candidate_artist"])
    if op in ("lrc","synced"):
        times,lines=lo["parse_lrc" if op=="lrc" else "parse_any_synced"](v["text"])
        return dict(times=times,lines=lines)
    if op=="plain": return lo["clean_plain"](v["text"])
    if op=="estimate": return lo["estimate_times"](v["count"],v["duration"])
    if op=="index": return lo["clamped_index"](v["times"],v["position"],v["scroll"])
    if op=="rank":
        cands=[lo["make_cand"](**c) for c in v["candidates"]]
        cands=[c for c in cands if c is not None]
        choice=lo["choose"](cands,v["duration"],v["manual"])
        alts=lo["build_alts"](choice[0] if choice else None,cands,v["duration"],v["manual"])
        return dict(choice=[choice[0].source,choice[1]] if choice else None,alts=[[c.source,note] for c,note in alts])
    raise AssertionError(op)

def equivalent(a,b):
    if isinstance(a,(int,float)) and isinstance(b,(int,float)):
        return math.isclose(a,b,rel_tol=0,abs_tol=1e-6)
    if isinstance(a,(list,tuple)) and isinstance(b,(list,tuple)):
        return len(a)==len(b) and all(equivalent(x,y) for x,y in zip(a,b))
    if isinstance(a,dict) and isinstance(b,dict):
        return a.keys()==b.keys() and all(equivalent(a[k],b[k]) for k in a)
    return a==b

def main():
    with tempfile.TemporaryDirectory(prefix="lyrics-parity-") as home:
        env=dict(os.environ,HOME=home,USERPROFILE=home)
        subprocess.run([sys.executable,"-m","unittest","discover","-s","tests","-v"],cwd=ROOT,env=env,check=True)
        os.environ.update(HOME=home,USERPROFILE=home)
        lo=runpy.run_path(str(ROOT/"lyrics_overlay.pyw"),run_name="legacy_lyrics_fixture")
        cases=fixtures()
        expected=[evaluate(lo,c) for c in cases]
        run=subprocess.run(["cargo","+1.100.1","run","--locked","--quiet","--example","parity_probe"],cwd=RUST,input=json.dumps(cases),encoding="utf-8",stdout=subprocess.PIPE,check=True)
        actual=json.loads(run.stdout)
        assert len(actual)==len(expected)
        errors=[]
        for i,(a,b) in enumerate(zip(expected,actual)):
            if not equivalent(a,b):
                errors.append((i,cases[i],a,b))
        for e in errors:
            print("MISMATCH",repr(e),file=sys.stderr)
        print(f"Differential fixtures: {len(cases)-len(errors)}/{len(cases)} passed")
        if errors: raise SystemExit(1)

if __name__=="__main__":
    main()
