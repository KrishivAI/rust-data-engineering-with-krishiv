"""Runs a command and samples its resident memory (VmRSS, Linux) every 20 ms.
Usage: python3 tools/sample_rss.py OUT.csv -- ./target/release/day17-big-files-on-a-laptop [collect]
Writes seconds,rss_mb rows; prints the command's own output lines with their time."""
import subprocess, sys, time, threading

out = sys.argv[1]; cmd = sys.argv[sys.argv.index("--") + 1:]
t0 = time.time()
p = subprocess.Popen(cmd, stdout=subprocess.PIPE, text=True, bufsize=1)
samples, lines = [], []
def read():
    for ln in p.stdout: lines.append((time.time() - t0, ln.rstrip()))
th = threading.Thread(target=read); th.start()
while p.poll() is None:
    try:
        for ln in open(f"/proc/{p.pid}/status"):
            if ln.startswith("VmRSS:"): samples.append((time.time() - t0, int(ln.split()[1]) / 1024))
    except FileNotFoundError: break
    time.sleep(0.02)
th.join()
with open(out, "w") as f:
    f.write("seconds,rss_mb\n")
    for t, m in samples: f.write(f"{t:.3f},{m:.1f}\n")
for t, ln in lines: print(f"{t:6.2f}s  {ln}")
print(f"peak sampled RSS {max(m for _, m in samples):.0f} MB, exit {p.returncode}")
