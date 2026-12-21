// Orthographic software rasterizer for Android. One depth and object ID per pixel.
// Coordinates are in world units until projection. Positive Z faces the camera.
use super::{Object, V};

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn shade(normal: V, rgb: u32) -> u32 {
    let length = dot(normal, normal).sqrt().max(1e-12);
    let key = dot(normal, [-0.49, 0.78, 0.38]) / length;
    let light = 0.74 + key.max(0.) * 0.39 + normal[1] / length * 0.09;
    let channel = |shift: u32| ((((rgb >> shift) & 255) as f32 * light).min(255.) as u32) << shift;
    0xff000000 | channel(0) | channel(8) | channel(16)
}

#[derive(Default)]
pub struct Frame {
    width: usize,
    depth: Vec<f32>,
    ids: Vec<u8>,
    pub pixels: Vec<u32>,
}
impl Frame {
    pub fn pick(&self, x: usize, y: usize) -> i32 {
        if x >= self.width || y >= self.ids.len() / self.width {
            return -1;
        }
        self.ids[y * self.width + x] as i32 - 1
    }
    fn triangle(&mut self, [a, b, c]: [V; 3], color: u32, id: u8, wire: bool) {
        let u = sub(b, a);
        let v = sub(c, a);
        let area = u[1] * v[0] - u[0] * v[1];
        if area <= 0.00001 {
            return;
        }
        let x0 = a[0].min(b[0]).min(c[0]).floor() as usize;
        let y0 = a[1].min(b[1]).min(c[1]).floor() as usize;
        let x1 = (a[0].max(b[0]).max(c[0]).ceil() as usize).min(self.width);
        let y1 = (a[1].max(b[1]).max(c[1]).ceil() as usize).min(self.ids.len() / self.width);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let inv = 1. / area;
        let dx = x0 as f32 + 0.5 - a[0];
        let edge = if wire {
            (area.sqrt() * 0.85).min(area * 0.16)
        } else {
            0.
        };
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - a[1];
            let mut s = dy * v[0] - dx * v[1];
            let mut t = dx * u[1] - dy * u[0];
            for i in y * self.width + x0..y * self.width + x1 {
                if s >= 0. && t >= 0. && s + t <= area {
                    let z = a[2] + (s * u[2] + t * v[2]) * inv;
                    if z > self.depth[i] {
                        self.depth[i] = z;
                        self.ids[i] = id;
                        self.pixels[i] = if wire && s.min(t).min(area - s - t) < edge {
                            0xff252638
                        } else {
                            color
                        };
                    }
                }
                s -= v[1];
                t += u[1];
            }
        }
    }
    pub fn render(
        &mut self,
        scene: &[Object],
        w: usize,
        h: usize,
        view: [f32; 8],
        selected: i32,
        wire: bool,
    ) {
        let [yaw, pitch, zoom, cx, cy, cz, pan_x, pan_y] = view;
        let (sy, cyaw) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        self.width = w;
        self.depth.resize(w * h, 0.);
        self.depth.fill(f32::NEG_INFINITY);
        self.ids.resize(w * h, 0);
        self.ids.fill(0);
        self.pixels.resize(w * h, 0);
        self.pixels.fill(0);
        let project = |p: V| {
            let [x, y, z] = sub(p, [cx, cy, cz]);
            let back = sy * x + cyaw * z;
            [
                w as f32 * 0.5 + pan_x + zoom * (cyaw * x - sy * z),
                h as f32 * 0.46 + pan_y - zoom * (cp * y - sp * back),
                cp * back + sp * y,
            ]
        };
        for (i, obj) in scene.iter().enumerate() {
            if obj.hidden {
                continue;
            }
            let mesh = obj.geometry();
            let rgb = u32::from_str_radix(&obj.color[1..], 16).unwrap_or(0x888888);
            let world: Vec<_> = mesh
                .vertices
                .iter()
                .copied()
                .map(|p| obj.world(p))
                .collect();
            let screen: Vec<_> = world.iter().copied().map(project).collect();
            for face in &mesh.faces {
                let [a, b, c] = face.map(|j| world[j]);
                let mut normal = cross(sub(b, a), sub(c, a));
                let mut face = *face;
                // Imported surfaces can be open sheets with either winding.
                if obj.mesh.is_some() && dot(normal, [sy * cp, sp, cyaw * cp]) < 0. {
                    face.swap(1, 2);
                    normal = normal.map(|x| -x);
                }
                self.triangle(
                    face.map(|j| screen[j]),
                    shade(normal, rgb),
                    (i + 1) as u8,
                    wire,
                );
            }
        }
        if selected >= 0 {
            let id = (selected + 1) as u8;
            for y in 1..h - 1 {
                for i in y * w + 1..(y + 1) * w - 1 {
                    if self.ids[i] != id
                        && (self.ids[i - 1] == id
                            || self.ids[i + 1] == id
                            || self.ids[i - w] == id
                            || self.ids[i + w] == id)
                    {
                        self.pixels[i] = 0xffffb660;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lighthouse_renders_and_picks() {
        let mut f = Frame::default();
        let scene = crate::island::create();
        let view = [0.49, 0.37, 36., 0., 2.35, 0., 0., 0.];
        f.render(&scene, 360, 540, view, 0, false);
        assert!(f.pixels.iter().filter(|p| **p != 0).count() > 16000);
        assert!(f.pick(180, 249) >= 0);
        assert_eq!(f.pick(360, 249), -1);
        f.render(&[], 360, 540, view, -1, false);
        assert_eq!(f.pick(180, 249), -1);
    }
    #[test]
    fn nearer_geometry_wins() {
        let mut a = crate::island::create()[0].clone();
        a.shape = "box".to_owned();
        a.p = [0.; 3];
        let mut b = a.clone();
        b.p[2] = -1.;
        let mut f = Frame::default();
        let v = [0., 0., 40., 0., 0., 0., 0., 0.];
        f.render(&[a.clone(), b.clone()], 64, 64, v, -1, false);
        assert_eq!(f.pick(32, 32), 0);
        f.render(&[b, a], 64, 64, v, -1, true);
        assert_eq!(f.pick(32, 32), 1);
    }
}
