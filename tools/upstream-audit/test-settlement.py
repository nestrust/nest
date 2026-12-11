#!/usr/bin/env python3
"""Compile and run the exact SettlementSignal source + native test without registry crates."""
from pathlib import Path
import json
import subprocess
import tempfile
root = Path(__file__).resolve().parents[2] / 'packages/core'
def literal(p):
    return json.dumps(p.as_posix())
with tempfile.TemporaryDirectory(prefix='nest-settlement-') as d:
    d = Path(d)
    harness = d / 'harness.rs'
    harness.write_text(f'''#![allow(non_snake_case)]
mod unit_tests {{
    pub(crate) mod support {{
        #[path={literal(root/'unit_tests/support/executor.rs')}] pub(crate) mod executor;
    }}
}}
mod injector {{
    #[path={literal(root/'injector/settlement-signal.rs')}] pub mod settlement_signal;
}}
#[path={literal(root/'unit_tests/injector/settlement_signal.rs')}] mod spec;
''', encoding='utf-8')
    binary = d / 'settlement-tests.exe'
    subprocess.run(['rustc','--edition=2024','--test','-D','warnings',str(harness),'-o',str(binary)],check=True)
    subprocess.run([str(binary),'--test-threads=8'],check=True)
