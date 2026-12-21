#[cfg(not(target_arch = "wasm32"))]
mod android;
#[cfg(not(target_arch = "wasm32"))]
mod formats;
mod island;
mod mesh;
#[cfg(not(target_arch = "wasm32"))]
mod raster;

use mesh::Mesh;
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, fmt::Write};

type V = [f32; 3];

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Object {
    name: String,
    shape: String,
    color: String,
    p: V,
    r: V,
    s: V,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    hidden: bool,
    #[cfg(not(target_arch = "wasm32"))]
    #[serde(
        default,
        with = "formats::packed",
        skip_serializing_if = "Option::is_none"
    )]
    mesh: Option<Mesh>,
}

impl Object {
    fn geometry(&self) -> std::borrow::Cow<'_, Mesh> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(mesh) = &self.mesh {
            return std::borrow::Cow::Borrowed(mesh);
        }
        std::borrow::Cow::Owned(Mesh::new(&self.shape))
    }
    fn valid_shape(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.mesh.is_some() {
            return self.shape == "mesh";
        }
        mesh::KINDS.contains(&self.shape.as_str())
    }
    fn validate(&self) -> bool {
        let bounded = |v: V, min, max| v.iter().all(|x| (min..=max).contains(x));
        self.name.chars().count() <= 40
            && !self.name.trim().is_empty()
            && !self.name.chars().any(char::is_control)
            && self.valid_shape()
            && self.color.len() == 7
            && self.color.starts_with('#')
            && self.color[1..].bytes().all(|c| c.is_ascii_hexdigit())
            && bounded(self.p, -1e6, 1e6)
            && bounded(self.r, -360., 360.)
            && bounded(self.s, 0.0001, 2e6)
    }

    // Match Three.js Euler XYZ (intrinsic), with the Y axis pointing up.
    fn world(&self, vertex: V) -> V {
        let [mut x, mut y, mut z] = std::array::from_fn(|i| vertex[i] * self.s[i]);
        let rotate = |a: f32, b: f32, angle: f32| {
            let (sin, cos) = angle.to_radians().sin_cos();
            (a * cos - b * sin, a * sin + b * cos)
        };
        (x, y) = rotate(x, y, self.r[2]);
        (z, x) = rotate(z, x, self.r[1]);
        (y, z) = rotate(y, z, self.r[0]);
        [x + self.p[0], y + self.p[1], z + self.p[2]]
    }
}

fn parse(data: &str) -> Result<Vec<Object>, &'static str> {
    let objects: Vec<Object> =
        serde_json::from_str(data).map_err(|_| "Check the project JSON format.")?;
    if objects.len() > 128 {
        return Err("Projects can contain up to 128 objects.");
    }
    if !objects.iter().all(Object::validate) {
        return Err("Invalid name, shape, color or number.");
    }
    #[cfg(not(target_arch = "wasm32"))]
    formats::budget(&objects)?;
    Ok(objects)
}

fn obj(scene: &[Object]) -> Result<String, &'static str> {
    let mut out = String::from("# UmaStudio Mobile | Y up | vertex RGB\n");
    let mut offset = 1;
    for (i, item) in scene.iter().enumerate().filter(|(_, o)| !o.hidden) {
        let mesh = item.geometry();
        let name: String = item
            .name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        writeln!(out, "o {name}_{}", i + 1).unwrap();
        let [r, g, b] =
            [1, 3, 5].map(|n| u8::from_str_radix(&item.color[n..n + 2], 16).unwrap() as f32 / 255.);
        for v in &mesh.vertices {
            let [x, y, z] = item.world(*v);
            writeln!(out, "v {x:.5} {y:.5} {z:.5} {r:.3} {g:.3} {b:.3}").unwrap();
        }
        for &[a, b, c] in &mesh.faces {
            writeln!(out, "f {} {} {}", a + offset, b + offset, c + offset).unwrap();
        }
        offset += mesh.vertices.len();
    }
    if offset == 1 {
        return Err("No objects are visible.");
    }
    Ok(out)
}

fn execute(op: u32, data: &str) -> Result<String, &'static str> {
    match op {
        0 if mesh::KINDS.contains(&data) => Ok(serde_json::to_string(&Mesh::new(data)).unwrap()),
        1 => Ok(serde_json::to_string(&island::create()).unwrap()),
        2 => Ok(serde_json::to_string(&parse(data)?).unwrap()),
        3 => obj(&parse(data)?),
        _ => Err("Unknown command."),
    }
}

// A single synchronous caller owns the input until run(). The output remains
// valid until the next call. Bound all input before reserving WASM memory.
thread_local! {
    static BUFFER:RefCell<Vec<u8>>=const {RefCell::new(Vec::new())};
}
#[no_mangle]
pub extern "C" fn reserve(len: usize) -> *mut u8 {
    if len > 65536 {
        return std::ptr::null_mut();
    }
    BUFFER.with_borrow_mut(|b| {
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn run(op: u32) -> usize {
    BUFFER.with_borrow_mut(|b| {
        let result = execute(op, std::str::from_utf8(b).unwrap_or(""));
        *b = result.unwrap_or_else(|e| format!("!{e}")).into_bytes();
        b.len()
    })
}
#[no_mangle]
pub extern "C" fn output() -> *const u8 {
    BUFFER.with_borrow(|b| b.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_round_trip() {
        let demo = execute(1, "").unwrap();
        assert_eq!(execute(2, &demo).unwrap(), demo);
        assert!(execute(3, &demo).unwrap().contains("Lighthouse"));
    }
    #[test]
    fn bad_input() {
        let mut demo = island::create();
        assert!(parse(&serde_json::to_string(&vec![demo[0].clone(); 129]).unwrap()).is_err());
        demo[0].s[1] = 0.;
        assert!(parse(&serde_json::to_string(&demo).unwrap()).is_err());
        assert!(execute(3, "[]").is_err());
        assert!(reserve(65537).is_null());
    }
    #[test]
    fn export_indices_and_rotation() {
        let mut cube = island::create()[0].clone();
        cube.shape = "box".into();
        cube.s = [2., 1., 1.];
        cube.r = [0., 90., 0.];
        cube.p = [0., 2., 0.];
        assert!((cube.world([1., 0., 0.])[2] + 2.).abs() < 0.0001);
        let mut hidden = cube.clone();
        hidden.hidden = true;
        let data = obj(&[cube.clone(), hidden, cube]).unwrap();
        assert_eq!(data.lines().filter(|l| l.starts_with("v ")).count(), 16);
        assert_eq!(data.lines().filter(|l| l.starts_with("f ")).count(), 24);
        assert!(data.contains(" 16"));
    }
}
