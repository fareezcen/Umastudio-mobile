use super::*;
use rbx_dom_weak::{
    types::{CFrame, Color3, Color3uint8, Enum, Matrix3, Variant, Vector3},
    ustr, InstanceBuilder, WeakDom,
};

const BAD: &str = "Invalid or unsupported Roblox model.";
const BIG: &str = "This Roblox file is too complex. Save a smaller selection as a model.";
fn number(data: &[u8], i: usize) -> Result<usize> {
    Ok(u32::from_le_bytes(data.get(i..i + 4).ok_or(BAD)?.try_into().unwrap()) as usize)
}
// Unpack bounded blocks before DOM decoding. Drop script source, shared strings,
// asset data, and unrelated properties. No script or asset is loaded at runtime.
fn filtered(bytes: &[u8]) -> Result<Vec<u8>> {
    if number(bytes, 16)? > 1024 || number(bytes, 20)? > 4096 {
        return Err(BIG);
    }
    let mut out = bytes.get(..32).ok_or(BAD)?.to_vec();
    let mut rest = &bytes[32..];
    let (mut size, mut instances) = (0, 0);
    for _ in 0..16000 {
        let (head, tail) = rest.split_at_checked(16).ok_or(BAD)?;
        let (c, n) = (number(head, 4)?, number(head, 8)?);
        if n > 8 << 20 {
            return Err(BIG);
        }
        size += n;
        if size > 24 << 20 {
            return Err(BIG);
        }
        let (block, remaining) = tail
            .split_at_checked(if c == 0 { n } else { c })
            .ok_or(BAD)?;
        rest = remaining;
        let tag = &head[..4];
        if !matches!(tag, b"INST" | b"PRNT" | b"PROP" | b"END\0") {
            continue;
        }
        let raw = if c == 0 {
            block.to_vec()
        } else if block.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
            zstd::bulk::decompress(block, n).map_err(|_| BAD)?
        } else {
            lz4_flex::block::decompress(block, n).map_err(|_| BAD)?
        };
        if raw.len() != n {
            return Err(BAD);
        }
        if tag == b"PRNT" && number(&raw, 1)? > 4096 {
            return Err(BIG);
        }
        if tag == b"INST" || tag == b"PROP" {
            let len = number(&raw, 4)?;
            if len > 512 {
                return Err(BAD);
            }
            let key = raw.get(8..8 + len).ok_or(BAD)?;
            if tag == b"INST" {
                let count = number(&raw, 9 + len)?;
                if count > 4096 {
                    return Err(BIG);
                }
                instances += count;
                if instances > 4096 {
                    return Err(BIG);
                }
            } else {
                let ty = *raw.get(8 + len).ok_or(BAD)?;
                if !matches!(
                    (key, ty),
                    (b"Name", 1)
                        | (b"Size" | b"size" | b"Position", 14)
                        | (b"CFrame", 16)
                        | (b"Color3uint8", 26)
                        | (b"Color", 12)
                        | (b"Shape" | b"shape", 18)
                        | (b"BrickColor", 11)
                        | (b"Transparency", 4)
                ) {
                    continue;
                }
                if key == b"Name" {
                    let mut pos = 9 + len;
                    while pos < n {
                        let l = number(&raw, pos)?;
                        if l > 8192 {
                            return Err(BIG);
                        }
                        pos += l + 4;
                    }
                    if pos != n {
                        return Err(BAD);
                    }
                }
            }
        }
        out.extend(tag);
        out.extend([0; 4]);
        out.extend((n as u32).to_le_bytes());
        out.extend([0; 4]);
        out.extend(raw);
        if tag == b"END\0" {
            return Ok(out);
        }
    }
    Err(BAD)
}
fn vec(v: Vector3) -> V {
    [v.x, v.y, v.z]
}
fn vector([x, y, z]: V) -> Vector3 {
    Vector3::new(x, y, z)
}
fn rows(m: Matrix3) -> [V; 3] {
    [vec(m.x), vec(m.y), vec(m.z)]
}
fn matrix(m: [V; 3]) -> Matrix3 {
    Matrix3::new(vector(m[0]), vector(m[1]), vector(m[2]))
}
fn euler(m: [V; 3]) -> V {
    let y = m[0][2].clamp(-1., 1.).asin();
    let (x, z) = if y.cos().abs() > 0.0001 {
        ((-m[1][2]).atan2(m[2][2]), (-m[0][1]).atan2(m[0][0]))
    } else {
        (m[2][1].atan2(m[1][1]), 0.)
    };
    [x, y, z].map(f32::to_degrees)
}
pub fn read(bytes: &[u8], note: &mut String) -> Result<Vec<Object>> {
    let dom = if bytes.starts_with(b"<roblox!") {
        let filtered = filtered(bytes)?;
        rbx_binary::from_reader(&filtered[..]).map_err(|_| BAD)?
    } else {
        let text = std::str::from_utf8(bytes).map_err(|_| BAD)?;
        if text.contains("<!DOCTYPE") || text.matches("<Item").count() > 4096 {
            return Err(BIG);
        }
        let mut depth = 0;
        for tag in text.split('<').skip(1) {
            if tag.starts_with("Item") {
                depth += 1;
            }
            if tag.starts_with("/Item") {
                depth -= 1;
            }
            if depth > 64 {
                return Err(BIG);
            }
        }
        rbx_xml::from_str_default(text).map_err(|_| BAD)?
    };
    let mut out = vec![];
    let mut proxies = 0;
    for (id, part) in dom.descendants().enumerate() {
        if id > 4096 {
            return Err(BIG);
        }
        let class = part.class.as_str();
        let get = |k: &str| part.properties.get(&ustr(k));
        let mut shape = match class {
            "Part" | "Seat" | "VehicleSeat" | "SpawnLocation" | "TrussPart" => "box",
            "WedgePart" => "wedge",
            "MeshPart" | "CornerWedgePart" | "UnionOperation" | "NegateOperation"
            | "PartOperation" => {
                proxies += 1;
                "box"
            }
            _ => continue,
        };
        if class == "Part" {
            if let Some(Variant::Enum(kind)) = get("Shape").or_else(|| get("shape")) {
                shape = match kind.to_u32() {
                    0 => "sphere",
                    1 => "box",
                    2 => "cylinder",
                    3 => "wedge",
                    _ => {
                        proxies += 1;
                        "box"
                    }
                }
            }
        }
        let mut s = match get("Size").or_else(|| get("size")) {
            Some(Variant::Vector3(v)) => vec(*v),
            _ => [4., 1., 2.],
        };
        let mut frame = match get("CFrame") {
            Some(Variant::CFrame(v)) => *v,
            _ => CFrame::identity(),
        };
        if let Some(Variant::Vector3(v)) = get("Position") {
            frame.position = *v
        }
        let mut rot = rows(frame.orientation);
        // Roblox cylinders run along local X. UmaStudio cylinders run along Y.
        if shape == "cylinder" {
            s.swap(0, 1);
            rot = rot.map(|[x, y, z]| [-y, x, z]);
        }
        let c = match get("Color").or_else(|| get("Color3uint8")) {
            Some(Variant::Color3(c)) => *c,
            Some(Variant::Color3uint8(c)) => Color3::from(*c),
            Some(Variant::BrickColor(c)) => Color3::from(c.to_color3uint8()),
            _ => Color3::new(0.64, 0.64, 0.65),
        };
        out.push(Object {
            name: name(&part.name),
            shape: shape.into(),
            color: color([c.r, c.g, c.b]),
            p: vec(frame.position),
            s,
            r: euler(rot),
            hidden: matches!(get("Transparency"),Some(Variant::Float32(t)) if *t>=1.),
            mesh: None,
        });
        if out.len() > 128 {
            return Err(LIMIT);
        }
    }
    *note=format!("Roblox Parts only. {proxies} mesh or solid replacements use bounding boxes. Scripts, terrain and linked assets are excluded.");
    Ok(out)
}
pub fn write(ext: &str, scene: &[Object]) -> Result<Vec<u8>> {
    let mut model = InstanceBuilder::new("Model").with_name("UmaStudio");
    for o in visible(scene) {
        let mut rot_obj = o.clone();
        rot_obj.p = [0.; 3];
        rot_obj.s = [1.; 3];
        let axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|a| rot_obj.world(a));
        let mut rot = rows(matrix(axes).transpose());
        let mut s = o.s;
        let kind = match o.shape.as_str() {
            "sphere" => 0,
            "cylinder" | "tower" => {
                s.swap(0, 1);
                rot = rot.map(|[x, y, z]| [y, -x, z]);
                2
            }
            _ => 1,
        };
        let [r, g, b] = rgb(&o.color);
        let mut part = InstanceBuilder::new(if o.shape == "wedge" {
            "WedgePart"
        } else {
            "Part"
        })
        .with_name(&o.name)
        .with_property("Anchored", true)
        .with_property("Size", vector(s))
        .with_property("Color", Color3uint8::new(r, g, b))
        .with_property("CFrame", CFrame::new(vector(o.p), matrix(rot)));
        if o.shape != "wedge" {
            part.add_property("Shape", Enum::from_u32(kind));
        }
        model.add_child(part);
    }
    let dom = WeakDom::new(model);
    let mut bytes = Vec::new();
    if ext == "rbxm" {
        rbx_binary::to_writer(&mut bytes, &dom, &[dom.root_ref()]).map_err(|_| BAD)?
    } else {
        rbx_xml::to_writer_default(&mut bytes, &dom, &[dom.root_ref()]).map_err(|_| BAD)?
    }
    Ok(bytes)
}
