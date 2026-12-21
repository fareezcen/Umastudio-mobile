import * as T from "three";

export function viewport(canvas, meshData, actions) {
  const renderer = new T.WebGLRenderer({
    canvas,
    antialias: true,
    alpha: true,
  });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 1.75));
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = T.PCFSoftShadowMap;
  const scene = new T.Scene(),
    camera = new T.OrthographicCamera(-5, 5, 5, -5, 0.1, 1500);
  const light = new T.DirectionalLight(0xffedd8, 2.35);
  light.position.set(-6, 10, 2);
  light.castShadow = true;
  light.shadow.mapSize.set(1024, 1024);
  Object.assign(light.shadow.camera, {
    left: -6,
    right: 6,
    bottom: -6,
    top: 6,
    near: 0.1,
    far: 35,
  });
  light.shadow.normalBias = 0.018;
  light.shadow.bias = -0.00025;
  const fill = new T.DirectionalLight(0xbde7ff, 1);
  fill.position.set(5, 4, -3);
  scene.add(light, fill, new T.HemisphereLight(0xfff9fc, 0xdad7ff, 1.55));
  const grid = new T.GridHelper(160, 160, 0xa9adc5, 0x939ab5);
  grid.material.transparent = true;
  grid.material.opacity = 0.135;
  grid.position.y = -0.65;
  scene.add(grid);
  const cache = new Map(),
    meshes = [],
    target = new T.Vector3(),
    ray = new T.Raycaster();
  let az = 0.49,
    el = 0.37,
    height = 9,
    w = 1,
    h = 1,
    diameter = 7,
    wire = false,
    frame = 0;
  function invalidate() {
    if (!frame) frame = requestAnimationFrame(render);
  }
  function render() {
    frame = 0;
    const scale = height / 2;
    const lift = height * 0.033;
    Object.assign(camera, {
      left: (-scale * w) / h,
      right: (scale * w) / h,
      top: scale - lift,
      bottom: -scale - lift,
    });
    camera.position
      .set(
        Math.sin(az) * Math.cos(el),
        Math.sin(el),
        Math.cos(az) * Math.cos(el),
      )
      .multiplyScalar(700)
      .add(target);
    camera.lookAt(target);
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    renderer.render(scene, camera);
    const axes = [
      ["X", "#ff7182"],
      ["Y", "#82dca2"],
      ["Z", "#78aaff"],
    ].map(([name, c], i) => {
      const v = new T.Vector3()
        .setComponent(i, 1)
        .applyQuaternion(camera.quaternion.clone().invert());
      const x = 45 + v.x * 30,
        y = 45 - v.y * 30;
      return {
        z: v.z,
        svg: `<path d="M45 45 L${x} ${y}" stroke="${c}" stroke-width="2.5"/><circle cx="${x}" cy="${y}" r="10" fill="${c}"/><text x="${x}" y="${y + 4}" fill="#162036" text-anchor="middle" font-size="12" font-weight="bold">${name}</text>`,
      };
    });
    document.querySelector("#axes svg").innerHTML =
      axes
        .sort((a, b) => a.z - b.z)
        .map((t) => t.svg)
        .join("") + '<circle cx="45" cy="45" r="4" fill="#cdd2ee"/>';
  }
  function geometry(kind) {
    if (!cache.has(kind)) {
      const { vertices, faces } = meshData(kind);
      const g = new T.BufferGeometry();
      g.setAttribute(
        "position",
        new T.Float32BufferAttribute(vertices.flat(), 3),
      );
      g.setIndex(faces.flat());
      g.computeVertexNormals();
      g.computeBoundingSphere();
      cache.set(kind, g);
    }
    return cache.get(kind);
  }
  const outline = new T.Mesh(
    undefined,
    new T.MeshBasicMaterial({ color: 0xffb249, side: T.BackSide }),
  );
  scene.add(outline);
  function sync(objects, selected) {
    while (meshes.length > objects.length) {
      const m = meshes.pop();
      scene.remove(m);
      m.material.dispose();
    }
    outline.visible = false;
    objects.forEach((o, i) => {
      let m = meshes[i];
      if (!m) {
        m = new T.Mesh(
          geometry(o.shape),
          new T.MeshPhongMaterial({
            flatShading: true,
            shininess: 8,
            specular: 0x111111,
          }),
        );
        m.castShadow = m.receiveShadow = true;
        scene.add(m);
        meshes.push(m);
      }
      m.geometry = geometry(o.shape);
      m.material.color.set(o.color);
      m.material.wireframe = wire;
      m.visible = !o.hidden;
      m.position.fromArray(o.p);
      m.rotation.set(...o.r.map(T.MathUtils.degToRad));
      m.scale.fromArray(o.s);
      if (i === selected && !o.hidden && !wire) {
        outline.geometry = m.geometry;
        outline.visible = true;
        outline.position.copy(m.position);
        outline.rotation.copy(m.rotation);
        outline.scale.copy(m.scale).addScalar(0.055);
      }
    });
    invalidate();
  }
  function fitFactor() {
    return Math.max(1.51, ((w < 600 ? 1.45 : 1.42) * h) / w);
  }
  function fit() {
    const box = new T.Box3();
    for (const m of meshes) if (m.visible) box.expandByObject(m, true);
    if (box.isEmpty()) {
      target.set(0, 0, 0);
      diameter = 6;
    } else {
      box.getCenter(target);
      const size = box.getSize(new T.Vector3());
      diameter = Math.max(size.x, size.y, size.z, 0.5);
    }
    height = diameter * fitFactor();
    invalidate();
  }
  function resize() {
    const previous = fitFactor();
    w = Math.max(canvas.clientWidth, 1);
    h = Math.max(canvas.clientHeight, 1);
    renderer.setSize(w, h, false);
    height *= fitFactor() / previous;
    invalidate();
  }
  resize();
  new ResizeObserver(resize).observe(canvas);
  function zoom(f) {
    height = T.MathUtils.clamp(height * f, 0.03, 1400);
    invalidate();
  }
  function plane(dx, dy) {
    return new T.Vector3(
      (dx * height) / h,
      (-dy * height) / h,
      0,
    ).applyQuaternion(camera.quaternion);
  }
  function hit(x, y) {
    const b = canvas.getBoundingClientRect();
    ray.setFromCamera(
      new T.Vector2(((x - b.left) / w) * 2 - 1, 1 - ((y - b.top) / h) * 2),
      camera,
    );
    const hit = ray.intersectObjects(
      meshes.filter((m) => m.visible),
      false,
    )[0];
    return hit ? meshes.indexOf(hit.object) : -1;
  }
  const fingers = new Map();
  let start = null,
    drag = false,
    multi = false;
  canvas.onpointerdown = (e) => {
    canvas.setPointerCapture(e.pointerId);
    if (actions.dismiss()) return;
    const p = { x: e.clientX, y: e.clientY };
    fingers.set(e.pointerId, p);
    if (fingers.size === 1) {
      start = p;
      drag = multi = false;
    } else multi = true;
  };
  canvas.onpointermove = (e) => {
    const prev = fingers.get(e.pointerId);
    if (!prev) return;
    const x = e.clientX,
      y = e.clientY;
    if (!multi && !drag && Math.hypot(x - start.x, y - start.y) < 4) return;
    const dx = x - prev.x,
      dy = y - prev.y;
    fingers.set(e.pointerId, { x, y });
    if (fingers.size === 2) {
      const other = [...fingers.entries()].find(
        ([id]) => id !== e.pointerId,
      )[1];
      const dist = (p) =>
        Math.max(10, Math.hypot(other.x - p.x, other.y - p.y));
      zoom(dist(prev) / dist({ x, y }));
      target.sub(plane(dx / 2, dy / 2));
    } else if (!multi) {
      const tool = actions.tool();
      if (tool === "orbit") {
        az -= dx * 0.009;
        el = T.MathUtils.clamp(el + dy * 0.009, -1.565, 1.565);
      } else if (tool === "pan") target.sub(plane(dx, dy));
      else actions.transform(tool, plane(dx, dy).toArray(), dx, dy, !drag);
      drag = true;
    }
    invalidate();
  };
  function finish(e) {
    if (!fingers.delete(e.pointerId)) return;
    if (!fingers.size) {
      if (!drag && !multi && e.type === "pointerup")
        actions.select(hit(e.clientX, e.clientY));
      if (drag) actions.done();
    }
  }
  canvas.onpointerup =
    canvas.onpointercancel =
    canvas.onlostpointercapture =
      finish;
  canvas.onwheel = (e) => {
    e.preventDefault();
    zoom(Math.exp(e.deltaY * 0.001));
  };
  canvas.oncontextmenu = (e) => e.preventDefault();
  canvas.addEventListener("webglcontextrestored", invalidate);
  return {
    sync,
    fit,
    zoom,
    toggleGrid: () => {
      grid.visible = !grid.visible;
      invalidate();
      return grid.visible;
    },
    toggleWire: () => (wire = !wire),
    setAngle: (a, b) => {
      az = a;
      el = b;
      fit();
    },
    center: () => target.toArray().map((x) => +x.toFixed(2)),
  };
}
