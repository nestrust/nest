#!/usr/bin/env python3
"""Frozen upstream path/declaration inventory. Static navigation evidence only."""
import collections, csv, hashlib, json, os, pathlib, re, subprocess, sys
root = pathlib.Path(__file__).resolve().parents[2]
upstream = pathlib.Path(sys.argv[1]).resolve()
reports = root / 'reports'
subprocess.run([sys.executable, str(root/'tools/upstream-audit/verify.py'), str(upstream)], check=True)
env = os.environ.copy()
if not env.get('NODE_PATH'):
    env['NODE_PATH'] = subprocess.check_output(['npm','root','-g'], text=True).strip()
items = json.loads(subprocess.check_output(['node', str(root/'tools/upstream-audit/inventory.cjs'), str(upstream/'packages/core')], env=env))
def read(name):
    with (reports/name).open(encoding='utf-8-sig') as f: return list(csv.DictReader(f))
def write(name, rows):
    with (reports/name).open('w', encoding='utf-8-sig', newline='') as f:
        w=csv.DictWriter(f, fieldnames=list(rows[0])); w.writeheader(); w.writerows(rows)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
file_rows=[]
for r in read('file-mapping.csv'):
    source=upstream/r['upstream_path']; target=root/r['rust_path'] if r['rust_path'] else None
    file_rows.append(dict(upstream_path=r['upstream_path'],category=r['category'],upstream_sha256=sha(source),rust_path=r['rust_path'],rust_sha256=sha(target) if target and target.is_file() else '',path_status='PRESENT' if target and target.is_file() else 'NO_MAPPED_TEST_FILE',semantic_status='NOT_ESTABLISHED_BY_FILE_PRESENCE'))
write('cp46-upstream-file-comparison.csv',file_rows)
methods={(r['upstream_path'],int(r['line']),r['kind'],r['upstream_name']):r for r in read('method-mapping.csv')}
symbols={(r['upstream_path'],int(r['line']),r['kind'],r['symbol']):r for r in read('symbol-mapping.csv')}
cache={}
rows=[]
for x in items:
    path='packages/core/'+x['file']; key=(path,x['line'],x['kind'],x['name'])
    r=methods.get(key) or symbols.get(key) or {}
    rust=r.get('rust_path') or path.removesuffix('.ts')+'.rs'
    if rust not in cache:
        p=root/rust; cache[rust]=p.read_text() if p.is_file() else ''
    text=cache[rust]
    name=r.get('rust_name') or ('new' if x['name']=='constructor' else x['name'])
    # Only a navigation aid. Generic native implementations may have other names;
    # comments or disabled code can also contain this spelling.
    if x['kind'] in {'class','interface','type_alias','enum'}:
        pattern=r'\b(?:struct|trait|enum|type)\s+'+re.escape(name)+r'\b'
    else:
        pattern=r'\bfn\s+(?:r#)?'+re.escape(name)+r'\b'
    match=re.search(pattern,text)
    rows.append(dict(upstream_path=path,line=x['line'],owner=x['owner'],kind=x['kind'],upstream_name=x['name'],access=x['access'],rust_path=rust,navigation_name=name,first_candidate_line=text.count('\n',0,match.start())+1 if match else '',navigation_status='NAME_CANDIDATE' if match else 'NO_NAME_CANDIDATE',prior_classification=r.get('status',r.get('symbol_status','UNMAPPED_HISTORICAL_RECORD')),semantic_status='STATIC_COMPARISON_ONLY'))
write('cp46-upstream-declaration-comparison.csv',rows)
macro=[]
for r in read('macro-mapping.csv'):
    path=upstream/r['upstream_design_anchor']
    macro.append(dict(upstream_anchor=r['upstream_design_anchor'],upstream_sha256=sha(path) if path.is_file() else '',native_syntax=r['native_syntax'],rust_paths=r['macro_source_files'],all_rust_paths_exist=all((root.parent/'nestrs-nest-macros'/p.strip()).is_file() for p in r['macro_source_files'].split(';')),semantic_status='NATIVE_ADAPTATION_REVIEW_REQUIRED'))
write('cp46-upstream-macro-comparison.csv',macro)
summary=dict(upstream_version=json.loads((upstream/'packages/core/package.json').read_text())['version'],files=dict(collections.Counter(r['category'] for r in file_rows)),all_implementation_paths_present=all(r['path_status']=='PRESENT' for r in file_rows if r['category']=='source'),declarations=len(rows),declaration_kinds=dict(collections.Counter(r['kind'] for r in rows)),navigation=dict(collections.Counter(r['navigation_status'] for r in rows)),historical_classification=dict(collections.Counter(r['prior_classification'] for r in rows)),macro_anchors=len(macro),semantic_parity='NOT_ESTABLISHED',workspace_validation='NOT_RUN_USER_REQUEST')
(reports/'cp46-upstream-comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
