use super::{Object, V};
use std::f32::consts::TAU;

pub fn create() -> Vec<Object> {
    let mut scene = Vec::new();
    let red = "#FF5849";
    let white = "#FFF3DD";
    let navy = "#263651";
    let mut add = |name: &str, shape: &str, color: &str, p: V, s: V, yaw: f32| {
        scene.push(Object {
            name: name.into(),
            shape: shape.into(),
            color: color.into(),
            p,
            r: [0., yaw, 0.],
            s,
            hidden: false,
        });
    };
    add(
        "Atap lentera",
        "cone",
        red,
        [0., 4.5, 0.],
        [1.58, 0.72, 1.58],
        0.,
    );
    add(
        "Mercusuar",
        "tower",
        white,
        [0., 0.96, 0.],
        [1.65, 1.12, 1.65],
        0.,
    );
    add(
        "Sabuk merah",
        "tower",
        red,
        [0., 1.96, 0.],
        [1.44, 0.88, 1.44],
        0.,
    );
    add(
        "Menara atas",
        "tower",
        white,
        [0., 2.78, 0.],
        [1.26, 0.76, 1.26],
        0.,
    );
    add(
        "Fondasi",
        "cylinder",
        navy,
        [0., 0.47, 0.],
        [1.86, 0.22, 1.86],
        0.,
    );
    add(
        "Balkon",
        "cylinder",
        navy,
        [0., 3.18, 0.],
        [1.85, 0.18, 1.85],
        0.,
    );
    add(
        "Lentera",
        "cylinder",
        "#FFCD52",
        [0., 3.7, 0.],
        [1.08, 0.9, 1.08],
        0.,
    );
    add(
        "Bingkai atap",
        "cylinder",
        navy,
        [0., 4.095, 0.],
        [1.48, 0.13, 1.48],
        0.,
    );
    add(
        "Puncak",
        "sphere",
        navy,
        [0., 4.89, 0.],
        [0.19, 0.19, 0.19],
        0.,
    );
    add(
        "Antena",
        "cylinder",
        navy,
        [0., 5.1, 0.],
        [0.047, 0.45, 0.047],
        0.,
    );
    add(
        "Pagar",
        "torus",
        navy,
        [0., 3.58, 0.],
        [1.85, 0.23, 1.85],
        0.,
    );
    for i in 0..8 {
        let (x, z) = (i as f32 * TAU / 8.).sin_cos();
        add(
            "Tiang",
            "box",
            navy,
            [x * 0.84, 3.44, z * 0.84],
            [0.045, 0.36, 0.045],
            0.,
        );
        add(
            "Bingkai kaca",
            "box",
            navy,
            [x * 0.55, 3.67, z * 0.55],
            [0.064, 0.86, 0.064],
            0.,
        );
    }
    add(
        "Pintu",
        "box",
        navy,
        [0., 0.97, 0.76],
        [0.46, 0.8, 0.14],
        0.,
    );
    add(
        "Kenop",
        "sphere",
        "#FFCB6A",
        [0.13, 0.94, 0.85],
        [0.074; 3],
        0.,
    );
    for (y, r) in [(1., 0.78), (2.01, 0.68), (2.79, 0.59)] {
        add("Jendela", "box", navy, [r, y, 0.], [0.11, 0.31, 0.19], 0.);
    }
    add(
        "Jendela",
        "box",
        navy,
        [0., 2.79, 0.59],
        [0.19, 0.31, 0.11],
        0.,
    );
    add(
        "Rumput",
        "island",
        "#94C96A",
        [0., 0.31, 0.],
        [4.7, 0.22, 4.2],
        0.,
    );
    add(
        "Tebing",
        "island",
        "#B68868",
        [0., -0.01, 0.],
        [4.63, 0.52, 4.17],
        0.,
    );
    add(
        "Laut",
        "cylinder",
        "#36BBD2",
        [0., -0.3, 0.],
        [6.6, 0.31, 6.6],
        0.,
    );
    add(
        "Dasar laut",
        "cylinder",
        "#2362A4",
        [0., -0.54, 0.],
        [6.58, 0.19, 6.58],
        0.,
    );
    for (x, z, s) in [
        (-1.62, 0.29, 1.09),
        (-1.36, -0.83, 1.37),
        (-1.06, 1.05, 0.76),
        (1.2, -0.97, 1.19),
        (1.76, -0.23, 0.9),
    ] {
        add(
            "Batang",
            "cylinder",
            "#714E48",
            [x, 0.62, z],
            [0.16, 0.44, 0.16],
            0.,
        );
        for (y, d, c) in [
            (0.63, 0.94, "#137966"),
            (0.97, 0.79, "#23A778"),
            (1.29, 0.56, "#63CB84"),
        ] {
            add(
                "Pinus",
                "cone",
                c,
                [x, 0.42 + y * s, z],
                [s * d, s * 0.89, s * d],
                0.,
            );
        }
    }
    for i in 0..4 {
        add(
            "Jalan",
            "box",
            "#F6D4A4",
            [0., 0.445, 1.01 + i as f32 * 0.29],
            [0.54, 0.08, 0.22],
            0.,
        );
    }
    for (x, z, d) in [
        (1.49, 0.75, 0.84),
        (1., 1.17, 0.51),
        (-1.95, 1.76, 0.79),
        (-2.35, 1.32, 0.44),
        (2.54, -0.3, 0.85),
        (2.53, 0.47, 0.46),
        (-0.6, 2.56, 0.41),
    ] {
        let y = if d < 0.9 && x * x + z * z < 4. {
            0.48
        } else {
            -0.08
        };
        add("Batu", "rock", "#8593A6", [x, y, z], [d, d * 0.9, d], 0.);
    }
    for (x, z, d) in [
        (1.2, 2.28, 0.58),
        (1.8, 1.84, 0.41),
        (0., 2.86, 0.61),
        (-1.34, 2.36, 0.33),
        (-2.73, 0.74, 0.51),
        (2.6, 1., 0.38),
        (-2.67, -1.1, 0.32),
        (2.25, -1.49, 0.58),
    ] {
        add(
            "Ombak",
            "box",
            "#B6F6F4",
            [x, -0.14, z],
            [d, 0.035, 0.09],
            22.,
        );
    }
    scene
}
