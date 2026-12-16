"""Measure the same offline fixture workload in warmed Python and optimized Rust.
Not a desktop CPU, memory, startup, or live-provider benchmark.
"""
import json
import os
from pathlib import Path
import platform
import runpy
import statistics
import subprocess
import sys
import tempfile
import time

from compare_legacy import ROOT, RUST, fixtures, evaluate, equivalent

def main():
    cases=fixtures()
    payload=json.dumps(cases)
    with tempfile.TemporaryDirectory(prefix="lyrics-bench-") as home:
        os.environ.update(HOME=home,USERPROFILE=home)
        lo=runpy.run_path(str(ROOT/"lyrics_overlay.pyw"),run_name="legacy_lyrics_bench")
        expected=[evaluate(lo,c) for c in cases]
        command=["cargo","+1.100.1","run","--locked","--release","--quiet","--example","parity_probe"]
        def rust(args):
            result=subprocess.run(command+args,cwd=RUST,input=payload,encoding="utf-8",stdout=subprocess.PIPE,check=True)
            return json.loads(result.stdout)
        actual=rust([])
        if not equivalent(expected,actual):
            raise SystemExit("Refusing benchmark comparison: output parity not established")
        result=rust(["--","--benchmark"])
        rounds=result["rounds"]
        samples=[]
        for _ in range(7):
            start=time.perf_counter()
            for _ in range(rounds):
                for fixture in cases:
                    evaluate(lo,fixture)
            samples.append(time.perf_counter()-start)
        py=statistics.median(samples)
        rs=statistics.median(result["seconds"])
        report={
            "scope":"synthetic mixed core workload, excludes process startup, build, network and desktop",
            "platform":platform.platform(),
            "machine":platform.machine(),
            "logical_cpus":os.cpu_count(),
            "python":sys.version,
            "rust":subprocess.check_output(["rustc","+1.100.1","--version"],text=True).strip(),
            "commit":os.getenv("GITHUB_SHA") or subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT,text=True).strip(),
            "fixtures":len(cases),
            "rounds_per_sample":rounds,
            "python_seconds":samples,
            "rust_seconds":result["seconds"],
            "python_median_seconds":py,
            "rust_median_seconds":rs,
            "python_to_rust_ratio":py/rs,
        }
        output=RUST/"benchmark-results.json"
        output.write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
        print(json.dumps(report,indent=2))
if __name__=="__main__":
    main()
