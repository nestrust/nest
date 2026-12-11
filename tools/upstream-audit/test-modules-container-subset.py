#!/usr/bin/env python3
"""Replay exact current ModulesContainer + its native tests on dependency-free CP07.
Does not compile the full current workspace or claim its integration is verified.
Usage: python tools/upstream-audit/test-modules-container-subset.py <CP07.zip>
"""
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

root = Path(__file__).resolve().parents[2]
with tempfile.TemporaryDirectory(prefix='nest-modules-container-') as tmp:
    folder = Path(tmp)
    with zipfile.ZipFile(sys.argv[1]) as archive:
        for entry in archive.infolist():
            if not (folder / entry.filename).resolve().is_relative_to(folder):
                raise ValueError('unsafe archive entry')
        archive.extractall(folder)
    work = folder / 'nest-rust-core'
    files = {
        'packages/core/injector/modules-container.rs': 'packages/core/injector/modules-container.rs',
        'packages/core/unit_tests/injector/modules_container.rs': 'packages/core/test/injector/modules-container.spec.rs',
    }
    for src, dst in files.items():
        shutil.copyfile(root / src, work / dst)
        print(f'Exact overlay {src} SHA-256={hashlib.sha256((root/src).read_bytes()).hexdigest()}', flush=True)
    commands = [
        ['cargo', 'test', '--offline', '-p', 'nest-core', '--lib', 'test_injector_modules_container', '--', '--test-threads=8'],
        ['cargo', 'clippy', '--offline', '--workspace', '--all-targets', '--', '-D', 'warnings'],
        ['cargo', 'test', '--offline', '--workspace', '--', '--test-threads=8'],
    ]
    for command in commands:
        print('$ ' + ' '.join(command), flush=True)
        subprocess.run(command, cwd=work, check=True)
