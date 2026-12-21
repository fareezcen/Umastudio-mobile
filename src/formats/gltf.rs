// Static glTF 2.0 triangle meshes. Resolve only embedded data and never URLs.
use super::*;
use serde_json::{json, Value as J};

fn index(j: &J) -> Result<usize> {
    j.as_u64().and_then(|n| n.try_into().ok()).ok_or(INVALID)
}
fn offset(j: &J) -> Result<usize> {
    if j.is_null() {
        Ok(0)
    } else {
        index(j)
    }
}
fn word(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}
fn take<'a>(bytes: &mut &'a [u8], count: usize) -> Result<&'a [u8]> {
    let (part, next) = bytes.split_at_checked(count).ok_or(INVALID)?;
    *bytes = next;
    Ok(part)
}
fn array<const N: usize>(j: &J, default: [f32; N]) -> Result<[f32; N]> {
    if j.is_null() {
        return Ok(default);
    }
    let a = j.as_array().filter(|x| x.len() == N).ok_or(INVALID)?;
    let mut r = default;
    for (v, x) in r.iter_mut().zip(a) {
        *v = x.as_f64().ok_or(INVALID)? as f32
    }
    Ok(r)
}
type Matrix = [f32; 16];
const ID: Matrix = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
fn local(j: &J) -> Result<Matrix> {
    if !j["matrix"].is_null() {
        return array(&j["matrix"], ID);
    }
    let [x, y, z, w] = array(&j["rotation"], [0., 0., 0., 1.])?;
    let [a, b, c] = array(&j["scale"], [1.; 3])?;
    let [i, k, l] = array(&j["translation"], [0.; 3])?;
    Ok([
        a * (1. - 2. * (y * y + z * z)),
        a * 2. * (x * y + w * z),
        a * 2. * (x * z - w * y),
        0.,
        b * 2. * (x * y - w * z),
        b * (1. - 2. * (x * x + z * z)),
        b * 2. * (y * z + w * x),
        0.,
        c * 2. * (x * z + w * y),
        c * 2. * (y * z - w * x),
        c * (1. - 2. * (x * x + y * y)),
        0.,
        i,
        k,
        l,
        1.,
    ])
}
fn mul(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|i| (0..4).map(|k| a[i % 4 + k * 4] * b[i / 4 * 4 + k]).sum())
}

struct Data {
    doc: J,
    buffers: Vec<Vec<u8>>,
}
impl Data {
    fn accessor(&self, ref_id: &J, position: bool) -> Result<(&[u8], usize, usize, usize)> {
        let a = &self.doc["accessors"][index(ref_id)?];
        if !a["sparse"].is_null() {
            return Err("Sparse glTF accessors are not supported.");
        }
        let v = &self.doc["bufferViews"][index(&a["bufferView"])?];
        let buf = self.buffers.get(index(&v["buffer"])?).ok_or(INVALID)?;
        let start = offset(&v["byteOffset"])?;
        let mut slice = buf.get(start..).ok_or(INVALID)?;
        let block = take(&mut slice, index(&v["byteLength"])?)?;
        let data = block.get(offset(&a["byteOffset"])?..).ok_or(INVALID)?;
        let count = index(&a["count"])?;
        if count == 0 || count > MAX_VERT {
            return Err(LIMIT);
        }
        let size = match (position, index(&a["componentType"])?, a["type"].as_str()) {
            (true, 5126, Some("VEC3")) => 12,
            (false, 5121, Some("SCALAR")) => 1,
            (false, 5123, Some("SCALAR")) => 2,
            (false, 5125, Some("SCALAR")) => 4,
            _ => return Err("Unsupported glTF accessor. Use uncompressed triangle meshes."),
        };
        let stride = if v["byteStride"].is_null() {
            size
        } else {
            index(&v["byteStride"])?
        };
        if stride < size || stride > 252 || (count - 1) * stride + size > data.len() {
            return Err(INVALID);
        }
        Ok((data, count, stride, size))
    }
    fn node(
        &self,
        id: usize,
        parent: Matrix,
        scene: &mut Vec<Object>,
        seen: &mut std::collections::HashSet<usize>,
        depth: usize,
    ) -> Result<()> {
        if depth > 48 || seen.len() > 2048 || !seen.insert(id) {
            return Err("Invalid or too deep glTF scene tree.");
        }
        let n = self.doc["nodes"].get(id).ok_or(INVALID)?;
        let m = mul(parent, local(n)?);
        if let Some(children) = n["children"].as_array() {
            for child in children {
                self.node(index(child)?, m, scene, seen, depth + 1)?
            }
        }
        if n["mesh"].is_null() {
            return Ok(());
        }
        let model = &self.doc["meshes"][index(&n["mesh"])?];
        let label = n["name"]
            .as_str()
            .or_else(|| model["name"].as_str())
            .unwrap_or("Mesh");
        for primitive in model["primitives"].as_array().ok_or(INVALID)? {
            if primitive["mode"].as_u64().unwrap_or(4) != 4
                || !primitive["extensions"]["KHR_draco_mesh_compression"].is_null()
            {
                return Err("Use uncompressed glTF triangles.");
            }
            let (d, count, stride, _) =
                self.accessor(&primitive["attributes"]["POSITION"], true)?;
            let vertices = (0..count)
                .map(|i| {
                    let [x, y, z] = [0, 4, 8].map(|k| f32::from_bits(word(&d[i * stride + k..])));
                    std::array::from_fn(|r| m[r] * x + m[r + 4] * y + m[r + 8] * z + m[r + 12])
                })
                .collect();
            let ids: Vec<usize> = if primitive["indices"].is_null() {
                (0..count).collect()
            } else {
                let (data, len, stride, size) = self.accessor(&primitive["indices"], false)?;
                (0..len)
                    .map(|i| {
                        let b = &data[i * stride..];
                        match size {
                            1 => b[0] as usize,
                            2 => u16::from_le_bytes([b[0], b[1]]) as usize,
                            _ => word(b) as usize,
                        }
                    })
                    .collect()
            };
            if ids.len() % 3 != 0 {
                return Err(INVALID);
            }
            let mirrored = m[0] * (m[5] * m[10] - m[9] * m[6])
                - m[4] * (m[1] * m[10] - m[9] * m[2])
                + m[8] * (m[1] * m[6] - m[5] * m[2])
                < 0.;
            let faces = ids
                .chunks_exact(3)
                .map(|p| {
                    if mirrored {
                        [p[0], p[2], p[1]]
                    } else {
                        [p[0], p[1], p[2]]
                    }
                })
                .collect();
            let mut c = GREY.to_owned();
            if !primitive["material"].is_null() {
                let mat =
                    &self.doc["materials"][index(&primitive["material"])?]["pbrMetallicRoughness"];
                let [r, g, b, _] = array(&mat["baseColorFactor"], [1.; 4])?;
                c = color([r, g, b].map(|x| x.powf(1. / 2.2)));
            }
            scene.push(object(label, &c, Mesh { vertices, faces })?);
            budget(scene)?;
        }
        Ok(())
    }
}
pub fn read(bytes: &[u8]) -> Result<Vec<Object>> {
    let (mut json, mut bin) = (bytes, &[][..]);
    if bytes.starts_with(b"glTF") {
        let mut b = bytes;
        let head = take(&mut b, 12)?;
        if word(&head[4..]) != 2 || word(&head[8..]) as usize != bytes.len() {
            return Err(INVALID);
        }
        while !b.is_empty() {
            let h = take(&mut b, 8)?;
            let chunk = take(&mut b, word(h) as usize)?;
            match &h[4..] {
                b"JSON" => json = chunk,
                b"BIN\0" => bin = chunk,
                _ => (),
            }
        }
    }
    let doc: J = serde_json::from_slice(json).map_err(|_| INVALID)?;
    if doc["asset"]["version"] != "2.0" {
        return Err("Expected a glTF 2.0 model.");
    }
    let mut buffers = Vec::new();
    for entry in doc["buffers"].as_array().ok_or(INVALID)? {
        let data = if let Some(uri) = entry["uri"].as_str() {
            let payload = uri
                .strip_prefix("data:")
                .and_then(|s| s.split_once(";base64,"))
                .ok_or("This glTF needs external files. Export one GLB or embed buffers.")?
                .1;
            B64.decode(payload).map_err(|_| INVALID)?
        } else if buffers.is_empty() {
            bin.to_vec()
        } else {
            return Err(INVALID);
        };
        if index(&entry["byteLength"])? > data.len() {
            return Err(INVALID);
        }
        buffers.push(data);
    }
    let data = Data { doc, buffers };
    let mut seen = std::collections::HashSet::new();
    let mut scene = vec![];
    let roots = data.doc["scenes"][offset(&data.doc["scene"])?]["nodes"]
        .as_array()
        .ok_or("No default glTF scene.")?;
    for root in roots {
        data.node(index(root)?, ID, &mut scene, &mut seen, 0)?
    }
    Ok(scene)
}

pub fn write(ext: &str, items: &[Object]) -> Result<Vec<u8>> {
    let mut data = vec![];
    let (mut views, mut access, mut materials, mut meshes, mut nodes) =
        (vec![], vec![], vec![], vec![], vec![]);
    for (i, o) in visible(items).enumerate() {
        let m = world(o);
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        let start = data.len();
        for v in &m.vertices {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
                data.extend(v[k].to_le_bytes());
            }
        }
        views.push(
            json!({"buffer":0,"byteOffset":start,"byteLength":data.len()-start,"target":34962}),
        );
        access.push(json!({"bufferView":2*i,"componentType":5126,"count":m.vertices.len(),"type":"VEC3","min":lo,"max":hi}));
        let start = data.len();
        for index in m.faces.iter().flatten() {
            data.extend((*index as u32).to_le_bytes())
        }
        views.push(
            json!({"buffer":0,"byteOffset":start,"byteLength":data.len()-start,"target":34963}),
        );
        access.push(json!({"bufferView":2*i+1,"componentType":5125,"count":m.faces.len()*3,"type":"SCALAR"}));
        let [r, g, b] = rgb(&o.color).map(|x| (x as f32 / 255.).powf(2.2));
        materials.push(json!({"pbrMetallicRoughness":{"baseColorFactor":[r,g,b,1],"metallicFactor":0},"doubleSided":true}));
        meshes.push(
            json!({"primitives":[{"attributes":{"POSITION":2*i},"indices":2*i+1,"material":i}]}),
        );
        nodes.push(json!({"name":o.name,"mesh":i}));
    }
    let ids: Vec<_> = (0..nodes.len()).collect();
    let mut doc = json!({"asset":{"version":"2.0","generator":"UmaStudio Mobile"},"scene":0,"scenes":[{"nodes":ids}],"nodes":nodes,"meshes":meshes,"materials":materials,"buffers":[{"byteLength":data.len()}],"bufferViews":views,"accessors":access});
    if ext == "gltf" {
        doc["buffers"][0]["uri"] = J::String(format!(
            "data:application/octet-stream;base64,{}",
            B64.encode(&data)
        ));
        return serde_json::to_vec(&doc).map_err(|_| INVALID);
    }
    let mut text = serde_json::to_vec(&doc).map_err(|_| INVALID)?;
    while text.len() % 4 != 0 {
        text.push(b' ')
    }
    let mut out = b"glTF".to_vec();
    out.extend(2u32.to_le_bytes());
    out.extend(((28 + text.len() + data.len()) as u32).to_le_bytes());
    for (key, bytes) in [(b"JSON", text), (b"BIN\0", data)] {
        out.extend((bytes.len() as u32).to_le_bytes());
        out.extend(key);
        out.extend(bytes);
    }
    Ok(out)
}
