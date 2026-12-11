#!/usr/bin/env python3
"""Migrate legacy crate-root .spec.rs modules to native internal unit tests.

Used for CP15 -> CP16 and for the *temporary* historical compatibility harness.
Production source stays at upstream paths. No test function is removed.
"""
from pathlib import Path
import csv
import re
import sys

DECL = re.compile(r'#\[cfg\(test\)\]\s*#\[path = "(test/[^"\n]+)"\]\s*mod (\w+);')
FIXTURES = {
    'test/utils/native-block-on.rs': 'support/executor.rs',
    'test/utils/noop-adapter.rs': 'support/noop_adapter.rs',
    'test/utils/string.cleaner.rs': 'support/string_cleaner.rs',
    'test/repl/native-fixture.rs': 'support/repl.rs',
    'test/hooks/native-fixture.rs': 'support/lifecycle.rs',
}

def destination(old):
    if old == 'test/injector/injector.spec.rs':
        return Path('unit_tests/injector/resolution.rs')
    if old == 'test/repl/repl.spec.rs':
        return Path('unit_tests/repl/server.rs')
    if old in FIXTURES:
        return Path('unit_tests') / FIXTURES[old]
    parts = list(Path(old).parts[1:])
    # Upstream's duplicate errors/test and same-name component subfolders are
    # unnecessary for a Rust test module tree.
    if parts[:2] == ['errors', 'test']:
        parts.pop(1)
    name = parts[-1].removesuffix('.rs').removesuffix('.spec').removesuffix('.native')
    if len(parts) > 2 and parts[-2] == name:
        parts.pop(-2)
    parts[-1] = name + '.rs'
    return Path('unit_tests', *(s.replace('-', '_').replace('.', '_') if i < len(parts)-1 else s[:-3].replace('-', '_').replace('.', '_')+'.rs' for i,s in enumerate(parts)))

def migrate(core):
    index = core/'index.rs'
    text = index.read_text()
    declared = DECL.findall(text)
    if not declared:
        raise ValueError('No legacy modules found')
    files = {p.relative_to(core).as_posix() for p in (core/'test').rglob('*.rs')}
    if files != {p for p, _ in declared}:
        raise ValueError(f'Unregistered or absent test modules: {files ^ {p for p,_ in declared}}')
    destinations = {old: destination(old) for old, _ in declared}
    if len(set(destinations.values())) != len(declared):
        raise ValueError('colliding native test module paths')
    aliases = {alias: 'unit_tests::'+'::'.join(destinations[old].relative_to('unit_tests').with_suffix('').parts)
               for old, alias in declared if old in FIXTURES}
    # Files use crate::{test_support::..., ...} and crate::test_support::...
    # Change only references to test fixtures, not test behavior.
    for old, new in destinations.items():
        src = core/old
        body = src.read_text()
        for alias, native in aliases.items():
            body = re.sub(r'\b'+re.escape(alias)+r'(?=::)',native,body)
        dest = core/new
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(body)
        src.unlink()
    for d in sorted((core/'test').rglob('*'),key=lambda p: len(p.parts),reverse=True):
        if d.is_dir(): d.rmdir()
    (core/'test').rmdir()
    # Conventional Rust module files; all groups are private to the crate.
    unit = core/'unit_tests'
    for directory in sorted([unit]+[p for p in unit.rglob('*') if p.is_dir()]):
        children = sorted(p for p in directory.iterdir() if p.is_dir() or p.suffix=='.rs')
        lines = ['//! Internal unit tests and test-only support.']
        for child in children:
            name = child.name if child.is_dir() else child.stem
            if name == 'mod': continue
            # Fixtures are shared by sibling unit-test modules.
            visibility = 'pub(crate) ' if name == 'support' or directory.name == 'support' else ''
            lines.append(f'{visibility}mod {name};')
        (directory/'mod.rs').write_text('\n'.join(lines)+'\n')
    text = DECL.sub('',text)
    text = re.sub(r'// CP15 upstream lifecycle and ModuleRef test ports\.\s*','',text)
    text = re.sub(r'\n{3,}','\n\n',text).rstrip()+'\n\n#[cfg(test)]\nmod unit_tests;\n'
    index.write_text(text)
    rows = [(f'packages/core/{a}', f'packages/core/{b.as_posix()}', alias,
             'unit_tests::'+'::'.join(b.relative_to('unit_tests').with_suffix('').parts))
            for a, alias in declared for b in [destinations[a]]]
    for p in sorted((core/'tests').glob('*.rs')):
        body=p.read_text()
        for old, dest in destinations.items():
            body=body.replace('../'+old, '../'+dest.as_posix())
        if body != p.read_text(): p.write_text(body)
        new = p.with_name(p.name.replace('-', '_'))
        if new != p:
            p.rename(new)
            rows.append((f'packages/core/tests/{p.name}',f'packages/core/tests/{new.name}',p.stem,new.stem))
    return rows

if __name__=='__main__':
    root = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else Path(__file__).resolve().parents[2]
    rows = migrate(root/'packages/core')
    with (root/'reports/test-relocation.csv').open('w',encoding='utf-8',newline='') as f:
        w=csv.writer(f); w.writerow(['cp15_path','rust_path','cp15_module','rust_module']); w.writerows(rows)
    print(f'Migrated {len(rows)} test/fixture files; registered unit_tests module and Cargo integration targets.')
