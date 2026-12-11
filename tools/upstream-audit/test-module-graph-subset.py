#!/usr/bin/env python3
"""Replay the CP16 compatibility harness, then overlay the CP17 module graph files and new tests. Uses the
original CP15 ZIP, not a claimed full workspace build. Run:
python tools/upstream-audit/test-module-graph-subset.py <CP15.zip> <CP07.zip>
"""
from pathlib import Path
import tempfile, zipfile, sys, subprocess
root=Path(__file__).resolve().parents[2]
cp15=Path(sys.argv[1]).resolve()
cp07=Path(sys.argv[2]).resolve()
with tempfile.TemporaryDirectory(prefix='nest-cp17-module-graph-') as td:
    folder=Path(td)
    with zipfile.ZipFile(cp15) as z:
        for e in z.infolist():
            if not (folder/e.filename).resolve().is_relative_to(folder): raise ValueError('unsafe zip path')
        z.extractall(folder)
    original=folder/'nest-rust-core/tools/upstream-audit/test-lifecycle-subset.py'
    s=original.read_text()
    insertion='''    # CP16 native unit test layout; same migration used in delivered workspace.
    import importlib.util
    from pathlib import Path
    import shutil
    cp16_root = Path(CP16_ROOT)
    spec=importlib.util.spec_from_file_location('organize_tests',cp16_root/'tools/upstream-audit/organize-tests.py')
    migration=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(migration)
    migration.migrate(hc)
    for file in ['application_config.rs','helpers/cookies/parse_cookie_header.rs','injector/modules_container.rs']:
        shutil.copyfile(cp16_root/'packages/core/unit_tests'/file,hc/'unit_tests'/file)
    index=hc/'unit_tests/mod.rs'
    index.write_text(index.read_text().replace('mod discovery;', 'mod application_config;\\nmod discovery;'))
    # Overlay exact CP17 code under test. Preserve the historical harness's
    # CP07-only middleware contract and lack of Tokio's lazy-load gate.
    for file in ['injector/compiler.rs','injector/module.rs','scanner.rs',
                 'unit_tests/injector/compiler.rs','unit_tests/injector/topology_tree.rs',
                 'unit_tests/injector/container.rs','unit_tests/injector/opaque_key_factory.rs','unit_tests/injector/module.rs']:
        shutil.copyfile(cp16_root/'packages/core'/file,hc/file)
    p=hc/'interfaces/module-definition.interface.rs'
    current=(cp16_root/'packages/core/interfaces/module-definition.interface.rs').read_text()
    current=re.sub(r'    /// Optional compile-time registration.*?\\n    pub middlewareConfigurer:.*?\\n','',current,flags=re.S)
    a=current.index('    pub fn withMiddleware<')
    b=current.index('    pub fn new<T:',a)
    current=current[:a]+current[b:]
    current=current.replace('            middlewareConfigurer: None,\\n','')
    p.write_text(current)
    p=hc/'injector/container.rs'
    current=(cp16_root/'packages/core/injector/container.rs').read_text()
    current=re.sub(r'    // All LazyModuleLoader handles.*\\n    lazy_load_gate:.*\\n','',current)
    current=re.sub(r'            lazy_load_gate:.*\\n','',current)
    current=re.sub(r'    pub\\(crate\\) fn lazy_load_gate\\(&self\\).*?\\n    }\\n','',current,flags=re.S)
    p.write_text(current)
    p=hc/'unit_tests/injector/mod.rs'
    p.write_text(p.read_text().replace('mod compiler;', 'mod compiler;\\nmod container;\\nmod opaque_key_factory;'))
    # CP16's old scanner file is absent from its subset. Include only the
    # new CP17 scanner contracts (CP12 HTTP alias tests are not in this subset).
    p=hc/'unit_tests/scanner.rs'
    current=(cp16_root/'packages/core/unit_tests/scanner.rs').read_text()
    current=current[current.index('#[test]\\nfn scanner_registers_nested_imports'):]
    p.write_text('use std::sync::Arc;\\nuse crate::injector::instance_wrapper::InjectionToken;\\nuse crate::interfaces::NativeProvider;\\nuse crate::unit_tests::support::executor::block_on;\\n'+current)
    p=hc/'unit_tests/mod.rs'
    if 'mod scanner;' not in p.read_text(): p.write_text(p.read_text()+'\\nmod scanner;\\n')
    print('CP17 overlay: exact compiler, module, scanner + test files; interface and container only remove unavailable middleware/Tokio glue.',flush=True)
    print('CP16 layout subset: migrated CP15 historical compatibility harness, copied actual CP16 new/extended contract tests. No full CP16 build.', flush=True)
'''
    s='CP16_ROOT='+repr(str(root))+'\n'+s
    marker="    print('CP15 compatibility subset;"
    assert s.count(marker)==1
    s=s.replace(marker,insertion+marker)
    # Only the integration target name changes. Copy the same subset and preserve all assertions.
    s=s.replace("['cargo','test','--offline','-p','nest-core','--test','macros-integration','--','--test-threads=8']", "['cargo','test','--offline','-p','nest-core','--test','macros_integration','--','--test-threads=8']")
    original.write_text(s)
    subprocess.run([sys.executable,str(original),str(cp07)],check=True)
