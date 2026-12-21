use super::*;
use ufbx::{CoordinateAxes, CoordinateAxis::*, FileFormat};

pub fn fbx_obj(ext: &str, bytes: &[u8]) -> Result<Vec<Object>> {
    let mut opts = ufbx::LoadOpts {
        file_format: if ext == "fbx" {
            FileFormat::Fbx
        } else {
            FileFormat::Obj
        },
        ignore_animation: true,
        ignore_embedded: true,
        load_external_files: false,
        node_depth_limit: 96,
        skip_skin_vertices: true,
        target_axes: CoordinateAxes {
            right: PositiveX,
            up: PositiveY,
            front: PositiveZ,
        },
        target_unit_meters: 1.0,
        obj_unit_meters: 1.0,
        ..Default::default()
    };
    opts.temp_allocator.memory_limit = 32 << 20;
    opts.result_allocator.memory_limit = 32 << 20;
    let file = ufbx::load_memory(bytes, opts)
        .map_err(|_| "Cannot read this OBJ or FBX file. Check its size and geometry.")?;
    let mut scene = Vec::new();
    let mut indices = Vec::new();
    for node in &file.nodes {
        let Some(m) = node.mesh.as_ref() else {
            continue;
        };
        if m.num_triangles == 0 {
            continue;
        }
        if m.num_triangles > MAX_TRI || m.num_vertices > MAX_VERT || m.max_face_triangles > 4096 {
            return Err(LIMIT);
        }
        let vertices = m
            .vertices
            .iter()
            .map(|p| {
                let v = ufbx::transform_position(&node.geometry_to_world, *p);
                [v.x as f32, v.y as f32, v.z as f32]
            })
            .collect();
        let mut faces = vec![];
        for face in &m.faces {
            if face.num_indices < 3 {
                continue;
            }
            let n = ufbx::triangulate_face_vec(&mut indices, m, *face) as usize;
            for f in indices[..n * 3].chunks_exact(3) {
                faces.push([0, 1, 2].map(|i| m.vertex_indices[f[i] as usize] as usize))
            }
        }
        let c = if m.vertex_color.exists && !m.vertex_color.indices.is_empty() {
            let c = m.vertex_color[0];
            color([c.x as f32, c.y as f32, c.z as f32])
        } else if let Some(mat) = node
            .materials
            .first()
            .filter(|mat| mat.fbx.diffuse_color.has_value)
        {
            let c = mat.fbx.diffuse_color.value_vec4;
            color([c.x as f32, c.y as f32, c.z as f32])
        } else {
            GREY.into()
        };
        scene.push(object(&node.element.name, &c, Mesh { vertices, faces })?);
        budget(&scene)?;
    }
    Ok(scene)
}

fn add_face(m: &mut Mesh, poly: &[usize]) -> Result<()> {
    if poly.len() < 3 || poly.iter().any(|&i| i >= m.vertices.len()) {
        return Err(INVALID);
    }
    if m.faces.len() + poly.len() - 2 > MAX_TRI {
        return Err(LIMIT);
    }
    for edge in poly[1..].windows(2) {
        m.faces.push([poly[0], edge[0], edge[1]])
    }
    Ok(())
}
fn stl(bytes: &[u8]) -> Result<Mesh> {
    let mut m = Mesh::default();
    if bytes.len() >= 84 {
        let n = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
        if n > 0 && n <= MAX_TRI && bytes.len() == 84 + 50 * n {
            for t in bytes[84..].chunks_exact(50) {
                for v in t[12..48].chunks_exact(12) {
                    m.vertices.push(
                        [0, 4, 8].map(|i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap())),
                    )
                }
            }
        }
    }
    if m.vertices.is_empty() {
        for line in std::str::from_utf8(bytes).map_err(|_| INVALID)?.lines() {
            let mut words = line.split_whitespace();
            if words.next() != Some("vertex") {
                continue;
            }
            let mut component = || {
                words
                    .next()
                    .and_then(|x| x.parse::<f32>().ok())
                    .ok_or(INVALID)
            };
            let [x, y, z] = [component()?, component()?, component()?];
            if m.vertices.len() >= MAX_VERT {
                return Err(LIMIT);
            }
            m.vertices.push([x, y, z]);
        }
    }
    if m.vertices.len() % 3 != 0 {
        return Err(INVALID);
    }
    m.faces = (0..m.vertices.len())
        .step_by(3)
        .map(|i| [i, i + 1, i + 2])
        .collect();
    Ok(m)
}
fn off(bytes: &[u8]) -> Result<Mesh> {
    let mut lines = std::str::from_utf8(bytes)
        .map_err(|_| INVALID)?
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty());
    let mut line = lines
        .next()
        .and_then(|l| l.strip_prefix("OFF"))
        .ok_or(INVALID)?
        .trim();
    if line.is_empty() {
        line = lines.next().ok_or(INVALID)?
    }
    let mut counts = line.split_whitespace();
    let mut count = || {
        counts
            .next()
            .and_then(|x| x.parse::<usize>().ok())
            .ok_or(INVALID)
    };
    let (v, f) = (count()?, count()?);
    if v > MAX_VERT || f > MAX_TRI {
        return Err(LIMIT);
    }
    let mut m = Mesh::default();
    for _ in 0..v {
        let mut words = lines.next().ok_or(INVALID)?.split_whitespace();
        let mut num = || words.next().and_then(|s| s.parse().ok()).ok_or(INVALID);
        m.vertices.push([num()?, num()?, num()?])
    }
    for _ in 0..f {
        let mut terms = lines.next().ok_or(INVALID)?.split_whitespace();
        let n: usize = terms.next().and_then(|s| s.parse().ok()).ok_or(INVALID)?;
        if n > 4096 {
            return Err(LIMIT);
        }
        let row: Vec<usize> = terms
            .take(n)
            .map(|t| t.parse().map_err(|_| INVALID))
            .collect::<Result<_>>()?;
        if n != row.len() {
            return Err(INVALID);
        }
        add_face(&mut m, &row)?;
    }
    Ok(m)
}
fn ply(bytes: &[u8]) -> Result<Mesh> {
    let mut body = bytes;
    let mut format = "";
    let mut vertex_count = 0;
    let mut face_count = 0;
    let mut columns = vec![];
    let mut list = None;
    let mut section = "";
    loop {
        let end = body.iter().position(|b| *b == 10).ok_or(INVALID)?;
        if end > 2048 || bytes.len() - body.len() > 65536 {
            return Err(INVALID);
        }
        let header = std::str::from_utf8(&body[..end]).map_err(|_| INVALID)?;
        body = &body[end + 1..];
        let row: Vec<_> = header.split_whitespace().collect();
        match row.as_slice() {
            ["format", kind, _] => format = kind,
            ["element", name, n] => {
                section = name;
                let count = n.parse::<usize>().map_err(|_| INVALID)?;
                match *name {
                    "vertex" => vertex_count = count,
                    "face" => face_count = count,
                    _ if count > 0 => return Err("Unsupported PLY element."),
                    _ => (),
                }
            }
            ["property", kind, name] if section == "vertex" => columns.push((*kind, *name)),
            ["property", "list", n, i, "vertex_indices" | "vertex_index"] if section == "face" => {
                list = Some((*n, *i))
            }
            ["property", ..] => return Err("Use PLY with a single face index list."),
            ["end_header"] => break,
            _ => (),
        }
    }
    if vertex_count > MAX_VERT || face_count > MAX_TRI || columns.len() > 64 {
        return Err(LIMIT);
    }
    let (count_ty, idx_ty) = list.ok_or(INVALID)?;
    let mut words = match format {
        "ascii" => std::str::from_utf8(body)
            .map_err(|_| INVALID)?
            .split_whitespace(),
        "binary_little_endian" => "".split_whitespace(),
        _ => return Err("Use ASCII or little-endian binary PLY."),
    };
    let mut value = |ty: &str| -> Result<f64> {
        if format == "ascii" {
            return words.next().and_then(|v| v.parse().ok()).ok_or(INVALID);
        }
        macro_rules! get {
            ($t:ty) => {{
                let (chunk, left) = body
                    .split_at_checked(std::mem::size_of::<$t>())
                    .ok_or(INVALID)?;
                body = left;
                <$t>::from_le_bytes(chunk.try_into().unwrap()) as f64
            }};
        }
        Ok(match ty {
            "uchar" | "uint8" => get!(u8),
            "char" | "int8" => get!(i8),
            "short" | "int16" => get!(i16),
            "ushort" | "uint16" => get!(u16),
            "int" | "int32" => get!(i32),
            "uint" | "uint32" => get!(u32),
            "float" | "float32" => get!(f32),
            "double" | "float64" => get!(f64),
            _ => return Err(INVALID),
        })
    };
    let mut m = Mesh::default();
    for _ in 0..vertex_count {
        let mut v = [f32::NAN; 3];
        for (ty, name) in &columns {
            let x = value(ty)? as f32;
            match *name {
                "x" => v[0] = x,
                "y" => v[1] = x,
                "z" => v[2] = x,
                _ => (),
            }
        }
        m.vertices.push(v);
    }
    let mut integer = |ty| {
        let n = value(ty)?;
        if n < 0. || n.fract() != 0. {
            Err(INVALID)
        } else {
            Ok(n as usize)
        }
    };
    for _ in 0..face_count {
        let n = integer(count_ty)?;
        if n > 4096 {
            return Err(LIMIT);
        }
        let face = (0..n)
            .map(|_| integer(idx_ty))
            .collect::<Result<Vec<_>>>()?;
        add_face(&mut m, &face)?;
    }
    Ok(m)
}
pub fn single(ext: &str, bytes: &[u8]) -> Result<Object> {
    let m = match ext {
        "stl" => stl(bytes)?,
        "off" => off(bytes)?,
        _ => ply(bytes)?,
    };
    object(&ext.to_uppercase(), GREY, m)
}

pub fn write(ext: &str, scene: &[Object]) -> Result<Vec<u8>> {
    let mut m = Mesh::default();
    for o in visible(scene) {
        let next = world(o);
        let base = m.vertices.len();
        m.vertices.extend(next.vertices);
        m.faces
            .extend(next.faces.into_iter().map(|f| f.map(|i| base + i)));
    }
    let (n, f) = (m.vertices.len(), m.faces.len());
    if ext == "stl" {
        let mut bytes = vec![0; 80];
        bytes.extend((f as u32).to_le_bytes());
        for face in m.faces {
            let [a, b, c] = face.map(|i| m.vertices[i]);
            let mut normal = [0, 1, 2].map(|i| {
                let j = (i + 1) % 3;
                let k = (i + 2) % 3;
                (b[j] - a[j]) * (c[k] - a[k]) - (b[k] - a[k]) * (c[j] - a[j])
            });
            let len = normal.iter().map(|n| n * n).sum::<f32>().sqrt().max(1e-12);
            for v in &mut normal {
                *v /= len
            }
            for x in [normal, a, b, c].into_iter().flatten() {
                bytes.extend(x.to_le_bytes())
            }
            bytes.extend([0, 0]);
        }
        return Ok(bytes);
    }
    let mut text = if ext == "off" {
        format!("OFF\n{n} {f} 0\n")
    } else {
        format!("ply\nformat ascii 1.0\nelement vertex {n}\nproperty float x\nproperty float y\nproperty float z\nelement face {f}\nproperty list uchar int vertex_indices\nend_header\n")
    };
    for [x, y, z] in m.vertices {
        writeln!(text, "{x} {y} {z}").unwrap()
    }
    for [a, b, c] in m.faces {
        writeln!(text, "3 {a} {b} {c}").unwrap()
    }
    Ok(text.into_bytes())
}
