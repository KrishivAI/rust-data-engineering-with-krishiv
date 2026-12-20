"""Starts the export, sends Ctrl+C (SIGINT) after N seconds, and measures how long the program takes to stop.
Usage: python3 tools/ctrl_c_demo.py 2.5"""
import os, signal, subprocess, sys, time

after = float(sys.argv[1]) if len(sys.argv) > 1 else 2.5
p = subprocess.Popen(["./target/release/day17-big-files-on-a-laptop"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
time.sleep(after)
sent = time.time(); p.send_signal(signal.SIGINT)
out, _ = p.communicate(); stopped = time.time()
print(out.rstrip())
print(f"[exit code {p.returncode}; stopped {1000 * (stopped - sent):.0f} ms after Ctrl+C; out/ holds {os.listdir('out')}]")
