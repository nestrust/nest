#!/usr/bin/env python3
"""Replay CP15's selected-file CP07 compatibility harness, migrate its unit
modules using the same CP16 tool, then add CP16's new contracts. Uses the
original CP15 ZIP, not a claimed full workspace build. Run:
python tools/upstream-audit/test-native-layout-subset.py <CP15.zip> <CP07.zip>
"""
from pathlib import Path
import tempfile, zipfile, sys, subprocess
root=Path(__file__).resolve().parents[2]
cp15=Path(sys.argv[1]).resolve()
cp07=Path(sys.argv[2]).resolve()
with tempfile.TemporaryDirectory(prefix='nest-cp16-native-layout-') as td:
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
