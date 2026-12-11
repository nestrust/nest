#!/usr/bin/env python3
"""Validate CP34 source/report integrity and scoped test evidence (not workspace parity)."""
from pathlib import Path
from collections import Counter
import csv, json, hashlib, re
root=Path(__file__).resolve().parents[2]; rep=root/'reports'
e=json.loads((rep/'cp34-evidence.json').read_text()); c=e['counts']
def read(name):
    with (rep/name).open(encoding='utf-8-sig') as f: return list(csv.DictReader(f))
for path,digest in e['sha256'].items():
    assert hashlib.sha256((root/path).read_bytes()).hexdigest()==digest,path
rust=read('rust-test-inventory.csv');case=read('test-case-mapping.csv');methods=read('method-mapping.csv');groups=read('cp34-group-status.csv');pres=read('test-preservation.csv')
assert len(rust)==c['rust_test_declarations']==c['rust_test_declarations']
assert len(case)==2184 and len(pres)==c['previous_declarations_preserved'] and len(groups)==17
assert Counter(x['status'] for x in case)==c['case_mapping_status']
assert Counter(x['compatibility_result'] for x in rust)==c['rust_test_result_scope']
assert sum(x['status']=='missing_in_existing_file' for x in methods)==c['unresolved_declaration_name_rows']
assert sum(x['status'].startswith('CODE COMPLETE') for x in groups)==3
assert sum(x['status']=='CLOSED' for x in groups)==0
ids={x['rust_test_id'] for x in rust}
assert all(not x['rust_test_id'] or x['rust_test_id'] in ids for x in case)
assert all(x['rust_test_id'] in ids for x in pres)
for profile in (['debug','release'] if c['compatibility_release_pass'] else ['debug']):
    log=(rep/f'cp34-compatibility-{profile}.log').read_text()
    assert all(f'{n} passed; 0 failed' in log for n in [554,28,4])
    assert not re.search(r'test result: FAILED',log)
assert 'status=PASS' in (rep/'cp34-macro-negative.log').read_text()
assert 'Finished `dev` profile' in (rep/'cp34-compatibility-clippy.log').read_text()
assert not e['full_workspace_verified']
print('PASS: CP34 hashes, current source hashes, preserved Rust declarations, 2184 upstream registrations, 3/17 scoped code gates, 582/582 compatibility debug, no full-workspace acceptance.')
