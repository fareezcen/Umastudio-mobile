"""Interact with the signed APK on the Android emulator, without a test-only UI."""
import re
import sys
import time
import subprocess
from pathlib import Path
from xml.etree import ElementTree

def adb(*args):
    return subprocess.check_output(['adb', *args])

def screen(retries=2):
    time.sleep(0.6)
    adb('shell','uiautomator','dump','/sdcard/window.xml')
    root = ElementTree.fromstring(adb('exec-out','cat','/sdcard/window.xml'))
    points = {}
    for node in root.iter('node'):
        x,y,r,b = map(int, re.findall(r'\d+',node.attrib['bounds']))
        for label in (node.get('text'), node.get('content-desc')):
            if label:
                points[label] = (str((x+r)//2),str((y+b)//2))
    print(list(points)[:30],flush=True)
    # A slow emulator boot can leave a launcher dialog over our activity.
    # Only dismiss this specific launcher ANR. App errors must still fail.
    if retries and "Pixel Launcher isn't responding" in points and 'Close app' in points:
        tap('Close app', points)
        return screen(retries-1)
    return points

def tap(label,points):
    print('Tap', label, points[label], flush=True)
    adb('shell','input','tap',*points[label])

def capture(label):
    content=adb('exec-out','screencap','-p')
    Path('evidence',sys.argv[1]+'-'+label+'.png').write_bytes(content)
    return content

buttons = screen()
initial = capture('home')
assert '3D editor ready' in buttons and 'Lighthouse Island' in buttons
tap('Add', buttons)
tap('Cube', screen())
added = screen()
assert any('Cube' in item and '77 visible' in item for item in added)
assert capture('added') != initial
tap('Undo',added)
after = screen()
assert any('76 visible' in item for item in after)
tap('Properties',after)
assert 'Apply' in screen()
capture('properties')
adb('shell','input','keyevent','4')
tap('Export',screen())
assert 'Blender model (.obj)' in screen()
print('PASS: installed, rendered, added cube, undid edit, opened properties and export')

def pick_file(name):
    tap('Import', screen())
    time.sleep(1)
    picker = screen()
    if not any(item.startswith(name) for item in picker):
        if 'Show roots' in picker:
            tap('Show roots', picker)
            picker = screen()
        tap('Downloads', picker)
        picker = screen()
    if 'List view' in picker:
        tap('List view',picker)
        picker = screen()
    capture('picker-' + name)
    title = next(item for item in picker if item.startswith(name))
    tap(title, picker)
    time.sleep(1)
    preview = screen()
    if 'Show roots' in preview and title in preview:
        tap(title,preview)
        time.sleep(1)
        preview = screen()
    if 'Reading model…' in preview:
        preview = screen()
    capture('preview-' + name)
    assert 'Add to scene' in preview and 'Open as project' in preview
    return preview

if sys.argv[1] == 'universal':
    adb('shell','input','keyevent','4')
    for path in Path('tests/fixtures').iterdir():
        adb('push', str(path), '/sdcard/Download/' + path.name)
    tap('Open as project', pick_file('Pyramid'))
    imported = screen()
    assert 'Pyramid' in imported and any('1 visible object' in item for item in imported)
    capture('mesh')
    tap('Export',imported)
    tap('Binary glTF (.glb)',screen())
    time.sleep(1)
    save = screen()
    capture('save')
    tap(next(item for item in save if item.lower() == 'save'),save)
    time.sleep(2)
    files = adb('shell','find','/sdcard/Download','-name','Pyramid.glb').decode().splitlines()
    assert files, adb('shell','ls','-R','/sdcard/Download')
    data = adb('exec-out','cat',files[0])
    assert data[:4] == b'glTF' and int.from_bytes(data[8:12],'little') == len(data)
    tap('Add to scene', pick_file('Parts'))
    assert any('77 visible' in item for item in screen())
    capture('merged')
    print('PASS: imported OBJ, saved binary GLB and merged a Roblox RBXM model')
