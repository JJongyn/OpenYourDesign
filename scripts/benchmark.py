#!/usr/bin/env python3
"""Diagnostic timings for offline capture and indexed search with 1,000 synthetic links."""
import json
from pathlib import Path
import shutil
import sqlite3
import statistics
import subprocess
import tempfile
import time
import uuid

root=Path(__file__).resolve().parents[1]
cli=root/"target/debug/oyd"
node=shutil.which("node")
assert node

def measure(command,times):
    samples=[]
    for args in times:
        start=time.perf_counter()
        subprocess.run([*command,*args],stdout=subprocess.DEVNULL,check=True,timeout=25)
        samples.append(round((time.perf_counter()-start)*1000,2))
    return {"n":len(samples),"p50_ms":statistics.median(samples),"p95_nearest_rank_ms":sorted(samples)[(95*len(samples)+99)//100-1],"samples_ms":samples}

with tempfile.TemporaryDirectory(prefix="oyd-benchmark-") as path:
    command=[str(cli),"--library",path]
    subprocess.run(command+["list"],check=True,stdout=subprocess.DEVNULL)
    with sqlite3.connect(Path(path)/"library.sqlite3") as db:
        for i in range(1000):
            asset_id=str(uuid.uuid4())
            group=["editorial","spatial","서울 디자인","dashboard"][i%4]
            title=f"{group} reference {i}"
            db.execute("INSERT INTO assets(id,title,kind) VALUES(?,?,'web')",(asset_id,title))
            db.execute("INSERT INTO search VALUES(?,?)",(asset_id,title))
    queries=["editorial","spatial","디자인","서울","reference 29","dash","missing","서","reference 999","reference 1"]
    result={"search_including_process":measure(command,[["search",q,"--limit","20"] for q in queries])}
    captures=[["capture-fixture","forma","--node",node,"--worker",str(root/"workers/web-capture/capture.mjs")]]*5
    result["capture_including_persistence"]=measure(command,captures)
    print(json.dumps(result,indent=2))
