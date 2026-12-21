use super::*;

fn load(ext: &str, data: &[u8]) -> Vec<Object> {
    let bytes = import(ext, data).unwrap_or_else(|e| panic!("{ext}: {e}"));
    let text = std::str::from_utf8(&bytes)
        .unwrap()
        .split_once('\n')
        .unwrap()
        .1;
    crate::parse(text).unwrap()
}

#[test]
fn model_roundtrips() {
    let mut model = crate::island::create()[1].clone();
    model.shape = "box".into();
    model.r = [10., 25., 85.];
    model.p = [12., 5., 1.];
    for ext in ["glb", "gltf", "ply", "off", "obj", "stl", "json"] {
        let bytes = export(ext, std::slice::from_ref(&model)).unwrap();
        let objects = load(ext, &bytes);
        assert_eq!(objects.len(), 1, "{ext}");
        let mesh = world(&objects[0]);
        assert_eq!(mesh.faces.len(), 12, "{ext}");
        for v in world(&model).vertices {
            assert!(
                mesh.vertices
                    .iter()
                    .any(|u| (0..3).all(|i| (v[i] - u[i]).abs() < 0.0001)),
                "{ext} {v:?} {:?}",
                mesh.vertices
            );
        }
    }
}

#[test]
fn parts() {
    let mut part = crate::island::create()[1].clone();
    part.color = "#DD7B3A".into();
    part.r = [10., 25., -30.];
    part.p = [1., 3., -5.];
    for ext in ["rbxm", "rbxmx"] {
        for shape in ["box", "cylinder", "sphere", "wedge"] {
            part.shape = shape.into();
            let bytes = export(ext, std::slice::from_ref(&part)).unwrap();
            let items = load(ext, &bytes);
            assert_eq!(items.len(), 1);
            let o = &items[0];
            assert_eq!(o.shape, shape, "{ext}");
            assert_eq!(o.color, part.color, "{ext}");
            assert_eq!(o.s, part.s, "{ext}");
            assert_eq!(o.p, part.p, "{ext}");
            assert!(
                (0..3).all(|i| (part.r[i] - o.r[i]).abs() < 0.001),
                "{ext} {:?}",
                o.r
            );
        }
    }
}
#[test]
fn reject_invalid() {
    for ext in [
        "obj", "fbx", "stl", "ply", "off", "rbxm", "rbxmx", "json", "glb", "gltf", "blend",
    ] {
        assert!(import(ext, b"<roblox! broken").is_err(), "{ext}");
    }
    assert!(import("off", b"OFF\n3 1 0\n0 0 0\n1 0 0\n0 1 0\n3 0 1 3\n").is_err());
    assert!(import("json",br##"[{"name":"Invalid","p":[0,0,0],"r":[0,0,0],"s":[1,1,1],"shape":"mesh","color":"#ffeedd","mesh":"AAAA"}]"##).is_err());
}
#[test]
fn obj_polygon_and_negative_indices() {
    let quad = load(
        "obj",
        b"o Quad\nv 0 0 0\nv 3 0 0\nv 3 2 0\nv 0 2 0\nf -4 -3 -2 -1\n",
    );
    assert_eq!(quad[0].geometry().faces.len(), 2);
    assert_eq!(quad[0].name, "Quad");
    assert_eq!(quad[0].p, [1.5, 1., 0.]);
    assert_eq!(
        load("json", &export("json", &quad).unwrap())[0]
            .geometry()
            .faces
            .len(),
        2
    );
}

#[test]
fn blender_fixtures() {
    let Some(dir) = std::env::var_os("UMA_FIXTURES") else {
        return;
    };
    let dir = std::path::Path::new(&dir);
    for ext in ["fbx", "glb", "stl", "obj", "ply"] {
        let items = load(
            ext,
            &std::fs::read(dir.join(format!("test.{ext}"))).unwrap(),
        );
        assert_eq!(
            items
                .iter()
                .map(|m| m.geometry().faces.len())
                .sum::<usize>(),
            12,
            "{ext}"
        );
    }
    for ext in ["glb", "gltf", "obj", "stl", "ply", "rbxmx", "rbxm"] {
        let bytes = export(ext, &crate::island::create()).unwrap();
        std::fs::write(dir.join(format!("island.{ext}")), &bytes).unwrap();
        let items = load(ext, &bytes);
        assert_eq!(
            items.len(),
            if matches!(ext, "stl" | "ply") { 1 } else { 76 },
            "{ext}"
        );
    }
}

#[test]
fn roblox_place_filters_scripts_and_warns_about_meshes() {
    let xml = br#"<roblox version="4">
        <Item class="Workspace" referent="0">
          <Properties><string name="Name">Workspace</string></Properties>
          <Item class="MeshPart" referent="1">
            <Properties>
              <string name="Name">Roof</string>
              <Vector3 name="size"><X>2</X><Y>3</Y><Z>4</Z></Vector3>
            </Properties>
          </Item>
          <Item class="Script" referent="2">
            <Properties><ProtectedString name="Source">exampleSource</ProtectedString></Properties>
          </Item>
        </Item>
    </roblox>"#;
    let model = import("rbxlx", xml).unwrap();
    let text = std::str::from_utf8(&model).unwrap();
    assert!(text.starts_with("Roblox Parts only. 1 mesh"));
    assert!(!text.contains("exampleSource"));
    let objects = load("rbxlx", xml);
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].shape, "box");
    assert_eq!(objects[0].s, [2., 3., 4.]);
    let binary = include_bytes!("../../tests/fixtures/Parts.rbxm");
    assert_eq!(load("rbxl", binary).len(), 76);
    assert!(import("rbxl", &binary[..binary.len() / 2]).is_err());
}

#[test]
fn scene_visibility_and_file_limits() {
    let mut objects = load("obj", include_bytes!("../../tests/fixtures/Pyramid.obj"));
    assert_eq!(objects[0].geometry().faces.len(), 6);
    objects[0].hidden = true;
    assert!(export("obj", &objects).is_err());
    assert!(load("json", &export("json", &objects).unwrap())[0].hidden);
    assert!(budget(&vec![objects[0].clone(); 129]).is_err());
    assert!(import("obj", &vec![0; MAX_FILE + 1]).is_err());
    let external = br#"{"asset":{"version":"2.0"},"buffers":[{"uri":"data.bin","byteLength":4}]}"#;
    assert!(import("gltf", external)
        .unwrap_err()
        .contains("external files"));
}
