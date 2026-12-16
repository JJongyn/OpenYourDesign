#!/usr/bin/env python3
"""Window-visible launch and app-process RSS on macOS."""
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

root=Path(__file__).resolve().parents[1]
bundle=Path(sys.argv[1]) if len(sys.argv)>1 else root/"target/release/bundle/macos/OpenYourDesign.app"
binary=bundle.resolve()/"Contents/MacOS/openyourdesign"
launch=[]
rss=[]
with tempfile.TemporaryDirectory(prefix="oyd-native-bench-") as path:
    helper=Path(path)/"window"
    subprocess.run(["swiftc",str(root/"scripts/window.swift"),"-o",str(helper)],check=True)
    env=dict(os.environ,OYD_LIBRARY=str(Path(path)/"library"))
    for run in range(6):
        start=time.perf_counter()
        with subprocess.Popen([str(binary)],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL) as process:
            try:
                for _ in range(100):
                    result=subprocess.check_output([str(helper),str(process.pid)],text=True)
                    if result.strip():break
                    if process.poll() is not None:raise RuntimeError("App exited before presenting window")
                    time.sleep(.04)
                else:raise RuntimeError("App window did not appear")
                if run:
                    launch.append(round((time.perf_counter()-start)*1000,2))
                    time.sleep(1)
                    sample=subprocess.check_output(["ps","-o","rss=","-p",str(process.pid)],text=True)
                    rss.append(round(int(sample.strip())/1024,2))
            finally:
                if process.poll() is None:process.terminate()
                process.wait(timeout=7)
        time.sleep(.15)
print(json.dumps({"window_visible_ms":launch,"window_visible_p50_ms":statistics.median(launch),
                  "app_process_only_rss_mib":rss,"app_process_only_rss_p50_mib":statistics.median(rss)},indent=2))
