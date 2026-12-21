"""Exercise the offline bundle in Chromium. Run after npm run build."""
from pathlib import Path
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread
from functools import partial
from shutil import which
import json
import os
from playwright.sync_api import sync_playwright

assets = Path(__file__).resolve().parents[1] / 'dist/assets'
server = ThreadingHTTPServer(('127.0.0.1', 0), partial(SimpleHTTPRequestHandler, directory=assets))
Thread(target=server.serve_forever, daemon=True).start()
url = f'http://127.0.0.1:{server.server_port}/UmaStudio.html'
with sync_playwright() as playwright:
    browser = playwright.chromium.launch(
        executable_path=os.getenv('CHROMIUM') or which('chromium'),
        args=['--enable-unsafe-swiftshader'],
    )
    page = browser.new_page(viewport={'width':390,'height':844}, is_mobile=True, has_touch=True)
    page.set_default_timeout(8000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.on('dialog', lambda d: (errors.append(d.message), d.dismiss()))
    page.goto(url)
    page.wait_for_selector('#loading', state='detached')
    assert page.locator('#count').inner_text() == '76'
    def tap(selector):
        page.locator(selector).first.tap()
    def action(label):
        page.get_by_role('button', name=label, exact=True).first.tap()
    def stored():
        return page.evaluate("JSON.parse(localStorage.getItem('uma-v1')).objects")
    def export(label):
        tap('#export')
        with page.expect_download() as evt:
            action(label)
        return evt.value.path()
    (assets.parent / 'Lighthouse-Island.obj').write_bytes(export('Blender model (.obj)').read_bytes())
    tap('#project')
    action('New project')
    assert stored() == []
    tap('#mobileAdd')
    action('Cube')
    assert stored()[0]['shape'] == 'box'
    bounds = page.locator('#canvas').bounding_box()
    x,y = bounds['width']/2,bounds['y']+bounds['height']/2
    session = page.context.new_cdp_session(page)
    for event,points in [('touchStart',[(x,y)]),('touchMove',[(x+55,y)]),('touchEnd',[]),
                         ('touchStart',[(x-20,y),(x+20,y)]),('touchMove',[(x-45,y),(x+45,y)]),('touchEnd',[])]:
        session.send('Input.dispatchTouchEvent', {'type':event,'touchPoints':[dict(x=a,y=b) for a,b in points]})
    page.wait_for_function("JSON.parse(localStorage.getItem('uma-v1')).objects[0].p[0] > 0")
    tap('#mobileProps')
    page.locator('#name').fill('Small cube')
    page.locator('#name').blur()
    page.locator('.xyz input').first.fill('1.25')
    page.locator('.xyz input').first.blur()
    tap('#colors button')
    assert stored()[0]['name']=='Small cube'
    assert stored()[0]['p'][0]==1.25
    assert stored()[0]['color']=='#FF5849'
    tap('#fields button[title=Duplicate]')
    assert len(stored())==2
    tap('#undo')
    assert len(stored())==1
    tap('#redo')
    assert len(stored())==2
    tap('#mobileObjects')
    tap('#list .item button:last-child')
    assert stored()[0]['hidden']
    tap('#objects .close')
    page.reload()
    page.wait_for_selector('#loading',state='detached')
    assert page.locator('#count').inner_text()=='2'
    model = export('Blender model (.obj)').read_text().splitlines()
    assert len([line for line in model if line.startswith('v ')])==8
    assert len([line for line in model if line.startswith('f ')])==12
    project = export('UmaStudio project (.uma.json)').read_bytes()
    assert json.loads(project) == stored(), (project,stored())
    tap('#mobileAI')
    page.locator('textarea').fill('[{"shape":"<script>"}]')
    action('Check JSON')
    assert page.locator('[role=alert]').inner_text()
    assert len(stored())==2
    page.locator('textarea').fill('```json\n'+json.dumps(stored()[1:])+'\n```')
    action('Check JSON')
    action('Replace project')
    assert len(stored())==1
    tap('#project')
    with page.expect_file_chooser() as chooser:
        action('Open JSON project')
    chooser.value.set_files({'name':'model.uma.json','mimeType':'application/json','buffer':project})
    page.wait_for_function("document.querySelector('#count').innerText === '2'")
    assert stored()==json.loads(project)
    for width,height in [(320,568),(844,390),(1280,800)]:
        page.set_viewport_size({'width':width,'height':height})
        page.wait_for_timeout(180)
        assert page.evaluate('document.body.scrollWidth<=innerWidth')
        assert page.locator('#canvas').bounding_box()['height']>200
    assert not errors,errors
    browser.close()
    print('OK: gestures, editing, undo, persistence, OBJ, project, AI validation, layout')
server.shutdown()
