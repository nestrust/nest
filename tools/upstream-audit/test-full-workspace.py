#!/usr/bin/env python3
"""Run actual Core + Macros gates in one batch, without compatibility shims.
Run on a machine with registry access, or use --offline with a complete vendor tree.
"""
import argparse, pathlib, subprocess, sys
root = pathlib.Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--offline', action='store_true')
args = parser.parse_args()
net = ['--offline'] if args.offline else []
steps = [
    ['rustc', '--version'], ['cargo', '--version'],
    ['cargo', 'generate-lockfile', *net] if not (root/'Cargo.lock').exists() else ['cargo', 'fetch', '--locked', *net],
    ['cargo', 'fmt', '--all', '--', '--check'],
    ['cargo', 'check', '--workspace', '--all-targets', '--locked', *net],
    ['cargo', 'test', '--workspace', '--all-targets', '--locked', *net],
    ['cargo', 'test', '--workspace', '--doc', '--locked', *net],
    ['cargo', 'test', '--release', '--workspace', '--all-targets', '--locked', *net],
    ['cargo', 'clippy', '--workspace', '--all-targets', '--locked', *net, '--', '-D', 'warnings'],
    [sys.executable, 'tools/upstream-audit/check-macros.py'],
]
# The compile-fixture runner itself selects offline Cargo mode.
status = []
with (root/'full-workspace-test.log').open('w', encoding='utf-8') as log:
    for i, cmd in enumerate(steps):
        print('\n> ' + ' '.join(cmd), flush=True)
        log.write('\n> ' + ' '.join(cmd) + '\n'); log.flush()
        try:
            with subprocess.Popen(cmd, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                  text=True, encoding='utf-8', errors='replace') as process:
                for line in process.stdout:
                    print(line, end='', flush=True); log.write(line)
                code = process.wait()
        except OSError as exc:
            print(exc); log.write(str(exc)+'\n'); code = 127
        status.append(code)
        log.write(f'EXIT: {code}\n'); log.flush()
        if code and i <= 2:
            break
    passed = len(status) == len(steps) and all(code == 0 for code in status)
    log.write(f'Actual workspace verification: {"PASS" if passed else "NOT PASSED"}\n')
sys.exit(0 if passed else 1)
