"""Interact with the signed APK on the Android emulator, without a test-only UI."""
import re
import sys
import time
import subprocess
from pathlib import Path
from xml.etree import ElementTree

def adb(*args):
    return subprocess.check_output(['adb', *args])

def screen():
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
    return points

def tap(label,points):
    adb('shell','input','tap',*points[label])

def capture(label):
    content=adb('exec-out','screencap','-p')
    Path('evidence',sys.argv[1]+'-'+label+'.png').write_bytes(content)
    return content

initial = capture('home')
buttons = screen()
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
