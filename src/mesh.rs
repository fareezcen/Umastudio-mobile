use super::V;
use serde::Serialize;
use std::f32::consts::{PI, TAU};

pub const KINDS: &[&str] = &[
    "box", "sphere", "cylinder", "cone", "torus", "pyramid", "tower", "rock", "island", "wedge",
];

#[derive(Serialize, Default, Clone, Debug)]
pub struct Mesh {
    pub vertices: Vec<V>,
    pub faces: Vec<[usize; 3]>,
}
impl Mesh {
    pub fn new(kind: &str) -> Self {
        if kind == "wedge" {
            return Mesh {
                vertices: vec![
                    [-0.5, -0.5, -0.5],
                    [0.5, -0.5, -0.5],
                    [0.5, -0.5, 0.5],
                    [-0.5, -0.5, 0.5],
                    [0.5, 0.5, 0.5],
                    [-0.5, 0.5, 0.5],
                ],
                faces: vec![
                    [0, 1, 2],
                    [0, 2, 3],
                    [3, 2, 4],
                    [3, 4, 5],
                    [0, 3, 5],
                    [1, 4, 2],
                    [0, 5, 4],
                    [0, 4, 1],
                ],
            };
        }
        let mut m = Mesh::default();
        // Lathe profile in (radius, height) order, from bottom to top.
        let (n, profile): (usize, Vec<(f32, f32)>) = match kind {
            "box" => (4, vec![(0.5, -0.5), (0.5, 0.5)]),
            "pyramid" => (4, vec![(0.5, -0.5), (0., 0.5)]),
            "cylinder" => (20, vec![(0.5, -0.5), (0.5, 0.5)]),
            "cone" => (16, vec![(0.5, -0.5), (0., 0.5)]),
            "tower" => (16, vec![(0.5, -0.5), (0.435, 0.5)]),
            "rock" => (
                7,
                vec![(0.43, -0.5), (0.52, -0.1), (0.35, 0.39), (0.15, 0.5)],
            ),
            "island" => (12, vec![(0.34, -0.5), (0.49, 0.05), (0.5, 0.5)]),
            "sphere" => (
                16,
                (0..=10)
                    .map(|j| {
                        let a = PI * (j as f32 / 10. - 0.5);
                        (0.5 * a.cos(), 0.5 * a.sin())
                    })
                    .collect(),
            ),
            "torus" => (
                20,
                (0..8)
                    .map(|j| {
                        let a = j as f32 * TAU / 8.;
                        (0.38 + 0.12 * a.cos(), 0.12 * a.sin())
                    })
                    .collect(),
            ),
            _ => unreachable!(),
        };
        let mut rings = Vec::new();
        for (j, (radius, y)) in profile.into_iter().enumerate() {
            let mut ring = vec![];
            if radius < 0.0001 {
                ring.resize(n, m.vertices.len());
                m.vertices.push([0., y, 0.]);
            } else {
                for i in 0..n {
                    let a = (i as f32 + 0.5) * TAU / n as f32;
                    let mut r = if n == 4 {
                        radius / (PI / n as f32).cos()
                    } else {
                        radius
                    };
                    if kind == "rock" {
                        r *= 0.82 + ((i * 3 + j * 5) % 7) as f32 * 0.045
                    }
                    if kind == "island" {
                        r *= 0.89 + (i * 7 % 5) as f32 * 0.043
                    }
                    ring.push(m.vertices.len());
                    m.vertices.push([r * a.cos(), y, r * a.sin()]);
                }
            }
            rings.push(ring);
        }
        if kind == "torus" {
            rings.push(rings[0].clone());
        } else {
            for ring in [&rings[0], rings.last().unwrap()] {
                if ring[0] != ring[1] {
                    for i in 1..n - 1 {
                        let mut face = [ring[0], ring[i], ring[i + 1]];
                        if ring[0] != 0 {
                            face.swap(1, 2)
                        }
                        m.faces.push(face);
                    }
                }
            }
        }
        for pair in rings.windows(2) {
            for i in 0..n {
                let next = (i + 1) % n;
                let (a, b, c, d) = (pair[0][i], pair[1][i], pair[1][next], pair[0][next]);
                if b != c {
                    m.faces.push([a, b, c]);
                }
                if a != d {
                    m.faces.push([a, c, d]);
                }
            }
        }
        m
    }
}

#[test]
fn closed_and_outward() {
    for kind in KINDS {
        let m = Mesh::new(kind);
        let mut edges = std::collections::HashSet::new();
        let mut volume = 0.;
        for face in m.faces {
            for i in 0..3 {
                let edge = (face[i], face[(i + 1) % 3]);
                assert_ne!(edge.0, edge.1);
                assert!(edges.insert(edge));
            }
            let [a, b, c] = face.map(|i| m.vertices[i]);
            for (i, x) in a.iter().enumerate() {
                let j = (i + 1) % 3;
                let k = (i + 2) % 3;
                volume += x * (b[j] * c[k] - b[k] * c[j]);
            }
        }
        assert!(volume > 0., "{kind}");
        for (a, b) in &edges {
            assert!(edges.contains(&(*b, *a)));
        }
    }
}
