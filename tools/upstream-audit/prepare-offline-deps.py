#!/usr/bin/env python3
"""On an internet-connected machine, collect Cargo's exact lockfile and vendor sources.
The output is a dependency ZIP, not a source or test result. No production shims.
"""
import pathlib, subprocess, tempfile, shutil, zipfile, sys
root = pathlib.Path(__file__).resolve().parents[2]
out = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else root.parent/'nest-rust-cargo-dependencies.zip'
with tempfile.TemporaryDirectory(prefix='nest-deps-') as tmp:
    stage = pathlib.Path(tmp)
    for name in ['Cargo.toml','rust-toolchain.toml','Cargo.lock']:
        if (root/name).is_file(): shutil.copy2(root/name,stage/name)
    shutil.copytree(root/'packages',stage/'packages',ignore=shutil.ignore_patterns('target'))
    if not (stage/'Cargo.lock').exists(): subprocess.run(['cargo','generate-lockfile'],cwd=stage,check=True)
    # Cargo vendor verifies registry packages and generates the source replacement config.
    config = subprocess.check_output(['cargo','vendor','--locked','vendor'],cwd=stage,text=True)
    (stage/'.cargo').mkdir(); (stage/'.cargo/config.toml').write_text(config,encoding='utf-8')
    subprocess.run(['cargo','metadata','--offline','--locked','--format-version','1'],cwd=stage,stdout=subprocess.DEVNULL,check=True)
    with zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED,compresslevel=6) as z:
        for path in [stage/'Cargo.lock',stage/'.cargo/config.toml',*sorted((stage/'vendor').rglob('*'))]:
            if path.is_file(): z.write(path,path.relative_to(stage).as_posix())
    with zipfile.ZipFile(out) as z: assert z.testzip() is None
print(out)
