"""Confirm ABI-specific contents, JNI exports, and consistent DEX across APKs."""
import json
import struct
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).resolve().parents[1]
version = json.loads((root/'package.json').read_text())['version']
bits32 = {'armeabi-v7a': (1, 40), 'x86': (1, 3)}
bits64 = {'arm64-v8a': (2, 183), 'x86_64': (2, 62)}
seen = {}
for suffix, targets in [('32bit', bits32), ('64bit', bits64), ('universal', {**bits32, **bits64})]:
    path = root / 'downloads' / f'UmaStudio-{version}-{suffix}.apk'
    with ZipFile(path) as apk:
        assert apk.testzip() is None
        assert {p for p in apk.namelist() if p.startswith('lib/')} == {
            f'lib/{target}/libuma.so' for target in targets
        }
        assert not any(p.endswith(('.html', '.wasm', '.p12', '.password')) for p in apk.namelist())
        for name in ['classes.dex', 'AndroidManifest.xml']:
            data = apk.read(name)
            assert seen.setdefault(name, data) == data
        for target, (elf_class, machine) in targets.items():
            data = apk.read(f'lib/{target}/libuma.so')
            assert seen.setdefault(target, data) == data
            assert data[:4] == b'\x7fELF' and data[4] == elf_class
            assert struct.unpack_from('<H', data, 18)[0] == machine
            for method in ['command','paint','pick']:
                assert f'Java_com_fareezcen_umastudio_Engine_{method}'.encode() in data
    print('Verified', path.name, ', '.join(targets))
