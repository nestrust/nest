#!/usr/bin/env python3
"""Run current compiler/forward-reference and native tests with CP07's dependency-free core.
The CP11-only middleware field/configurer is omitted from the interface in the test harness.
The compiler and tests are otherwise byte-identical. Usage: ... <CP07.zip>.
"""
from pathlib import Path
import hashlib, re, shutil, subprocess, sys, tempfile, zipfile
root = Path(__file__).resolve().parents[2]
with tempfile.TemporaryDirectory(prefix='nest-module-compiler-') as d:
    d = Path(d)
    with zipfile.ZipFile(sys.argv[1]) as z:
        for entry in z.infolist():
            if not (d / entry.filename).resolve().is_relative_to(d):
                raise ValueError('unsafe archive entry')
        z.extractall(d)
    work = d / 'nest-rust-core'
    files = {
        'packages/core/injector/compiler.rs':'packages/core/injector/compiler.rs',
        'packages/core/unit_tests/injector/compiler.rs':'packages/core/test/injector/compiler.spec.rs',
        'packages/core/unit_tests/support/executor.rs':'packages/core/test/cp19-executor.rs',
        'packages/core/injector/modules-container.rs':'packages/core/injector/modules-container.rs',
        'packages/core/unit_tests/injector/modules_container.rs':'packages/core/test/injector/modules-container.spec.rs',
    }
    for src, dst in files.items():
        shutil.copyfile(root / src, work / dst)
        print('Exact overlay', src, hashlib.sha256((root/src).read_bytes()).hexdigest(), flush=True)
    p = work / 'packages/core/interfaces/module-definition.interface.rs'
    source = (root / 'packages/core/interfaces/module-definition.interface.rs').read_text()
    source = re.sub(r'    /// Optional compile-time registration.*?\n    pub middlewareConfigurer:.*?\n','',source,flags=re.S)
    a = source.index('    pub fn withMiddleware<')
    b = source.index('    pub fn new<T:',a)
    source = source[:a]+source[b:]
    source = source.replace('            middlewareConfigurer: None,\n','')
    p.write_text(source)
    print('Interface overlay: only CP11 middleware field/configurer omitted; forward reference code unchanged.', flush=True)
    p = work / 'packages/core/index.rs'
    p.write_text(p.read_text()+'\n#[cfg(test)]\nmod unit_tests { pub mod support { #[path="'+(work/'packages/core/test/cp19-executor.rs').as_posix()+'"] pub mod executor; } }\n')
    # The executor helper's assert_pending is already used in the delivered workspace.
    # In this minimal harness, avoid dead-code warnings without changing the helper.
    p.write_text(p.read_text().replace('mod unit_tests {','#[allow(dead_code)]\nmod unit_tests {'))
    for command in [
        ['cargo','test','--offline','-p','nest-core','--lib','test_injector_compiler','--','--test-threads=8'],
        ['cargo','clippy','--offline','--workspace','--all-targets','--','-D','warnings'],
        ['cargo','test','--offline','--workspace','--','--test-threads=8'],
    ]:
        print('$ '+' '.join(command),flush=True)
        subprocess.run(command,cwd=work,check=True)
