// The Android import pipeline produces ordinary editable objects. Each mesh is
// centered in local space so scaling and rotation use its own pivot.
use crate::{Mesh, Object, V};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::{Deserialize, Serialize};
use std::fmt::Write;
mod gltf;
mod polygon;
mod roblox;

type Result<T> = std::result::Result<T, &'static str>;
const MAX_TRI: usize = 50_000;
const MAX_VERT: usize = 150_000;
const LIMIT: &str =
    "This model exceeds the mobile limit (128 objects, 50,000 triangles or 150,000 vertices).";
const INVALID: &str = "Invalid or truncated mesh data.";
const EMPTY: &str = "No visible geometry found.";
const GREY: &str = "#ACC1DF";
pub const MAX_FILE: usize = 8 * 1024 * 1024;

pub fn budget(items: &[Object]) -> Result<()> {
    let (mut v, mut f) = (0, 0);
    for o in items {
        if let Some(m) = &o.mesh {
            v += m.vertices.len();
            f += m.faces.len();
        }
    }
    if items.len() > 128 || v > MAX_VERT || f > MAX_TRI {
        return Err(LIMIT);
    }
    Ok(())
}

// One compact string per mesh keeps large arrays out of Android's JSONObject
// tree and preserves exact f32 bits across save, undo and restore.
pub mod packed {
    use super::*;
    pub fn serialize<S: serde::Serializer>(
        value: &Option<Mesh>,
        s: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let Some(m) = value else {
            return s.serialize_none();
        };
        let mut bytes = Vec::with_capacity(4 + 12 * (m.vertices.len() + m.faces.len()));
        bytes.extend((m.vertices.len() as u32).to_le_bytes());
        for x in m.vertices.iter().flatten() {
            bytes.extend(x.to_le_bytes())
        }
        for i in m.faces.iter().flatten() {
            bytes.extend((*i as u32).to_le_bytes())
        }
        B64.encode(bytes).serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        d: D,
    ) -> std::result::Result<Option<Mesh>, D::Error> {
        use serde::de::Error;
        let raw = String::deserialize(d)?;
        let b = B64.decode(raw).map_err(D::Error::custom)?;
        if b.len() < 52 || (b.len() - 4) % 12 != 0 {
            return Err(D::Error::custom(INVALID));
        }
        let count = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        let records = (b.len() - 4) / 12;
        if count < 3 || count >= records || count > MAX_VERT || records - count > MAX_TRI {
            return Err(D::Error::custom(LIMIT));
        }
        let triples = |data: &[u8]| {
            data.chunks_exact(12)
                .map(|row| [0, 4, 8].map(|i| u32::from_le_bytes(row[i..i + 4].try_into().unwrap())))
                .collect::<Vec<_>>()
        };
        let (verts, indices) = b[4..].split_at(count * 12);
        let vertices: Vec<V> = triples(verts)
            .into_iter()
            .map(|p| p.map(f32::from_bits))
            .collect();
        let faces: Vec<_> = triples(indices)
            .into_iter()
            .map(|p| p.map(|n| n as usize))
            .collect();
        if vertices
            .iter()
            .flatten()
            .any(|x| !x.is_finite() || x.abs() > 1.01)
            || faces.iter().flatten().any(|i| *i >= count)
        {
            return Err(D::Error::custom(INVALID));
        }
        Ok(Some(Mesh { vertices, faces }))
    }
}

fn name(text: &str) -> String {
    let clean: String = text
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(40)
        .collect();
    if clean.is_empty() {
        "Mesh".into()
    } else {
        clean
    }
}
fn color(v: V) -> String {
    let [r, g, b] = v.map(|x| (x.clamp(0., 1.) * 255.).round() as u8);
    format!("#{r:02X}{g:02X}{b:02X}")
}
fn rgb(s: &str) -> [u8; 3] {
    [1, 3, 5].map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0))
}
fn object(label: &str, c: &str, mut mesh: Mesh) -> Result<Object> {
    let n = mesh.vertices.len();
    if n > MAX_VERT || mesh.faces.len() > MAX_TRI {
        return Err(LIMIT);
    }
    if n < 3 || mesh.faces.is_empty() || mesh.faces.iter().flatten().any(|i| *i >= n) {
        return Err(INVALID);
    }
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for v in &mesh.vertices {
        for i in 0..3 {
            if !v[i].is_finite() || v[i].abs() > 1e6 {
                return Err("Coordinates must be finite and within one million units.");
            }
            lo[i] = lo[i].min(v[i]);
            hi[i] = hi[i].max(v[i]);
        }
    }
    let p = std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5);
    let s = std::array::from_fn(|i| (hi[i] - lo[i]).max(0.0001));
    for v in &mut mesh.vertices {
        for i in 0..3 {
            v[i] = (v[i] - p[i]) / s[i];
        }
    }
    Ok(Object {
        name: name(label),
        shape: "mesh".into(),
        color: c.into(),
        p,
        s,
        r: [0.; 3],
        hidden: false,
        mesh: Some(mesh),
    })
}
fn world(o: &Object) -> Mesh {
    let mut m = o.geometry().into_owned();
    for v in &mut m.vertices {
        *v = o.world(*v)
    }
    m
}
fn visible(scene: &[Object]) -> impl Iterator<Item = &Object> {
    scene.iter().filter(|o| !o.hidden)
}

pub fn import(ext: &str, b: &[u8]) -> Result<Vec<u8>> {
    if b.len() > MAX_FILE {
        return Err("File exceeds 8 MiB.");
    }
    let mut note = String::new();
    let scene=match ext{
        "obj"|"fbx"=>polygon::fbx_obj(ext,b)?,
        "ply"|"off"|"stl"=>vec![polygon::single(ext,b)?],
        "rbxm"|"rbxl"|"rbxmx"|"rbxlx"=>roblox::read(b,&mut note)?,
        "gltf"|"glb"=>gltf::read(b)?,
        "json"=>crate::parse(std::str::from_utf8(b).map_err(|_|INVALID)?)?,
        _=>return Err("Unsupported format. Try OBJ, FBX, GLB, embedded glTF, PLY, OFF, STL, RBXM, RBXMX, RBXL, RBXLX or a UmaStudio project.")
    };
    if scene.is_empty() && ext != "json" {
        return Err(EMPTY);
    }
    if scene.iter().any(|o| !o.validate()) {
        return Err("Invalid object transform or color.");
    }
    budget(&scene)?;
    let mut out = note.into_bytes();
    out.push(b'\n');
    serde_json::to_writer(&mut out, &scene).map_err(|_| INVALID)?;
    Ok(out)
}
pub fn export(ext: &str, scene: &[Object]) -> Result<Vec<u8>> {
    if ext != "json" && visible(scene).next().is_none() {
        return Err(EMPTY);
    }
    match ext {
        "obj" => crate::obj(scene).map(String::into_bytes),
        "ply" | "off" | "stl" => polygon::write(ext, scene),
        "glb" | "gltf" => gltf::write(ext, scene),
        "rbxm" | "rbxmx" => roblox::write(ext, scene),
        "json" => serde_json::to_vec(scene).map_err(|_| INVALID),
        _ => Err("Unknown export format."),
    }
}

#[cfg(test)]
mod tests;
