// Only update/paint/pick require the UI thread. File conversion runs on a worker.
// The VM owns the
// arrays. Use JNI region copies so no heap references survive a method call.
use super::{execute, formats, parse, raster::Frame, Object};
use jni_sys::{jboolean, jbyteArray, jfloatArray, jint, jintArray, jobject, JNIEnv};
use std::{cell::RefCell, ptr::null_mut};

thread_local! {
    static SCENE:RefCell<Vec<Object>>=const{RefCell::new(Vec::new())};
    static FRAME:RefCell<Frame>=RefCell::new(Frame::default());
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_fareezcen_umastudio_Engine_command(
    env: *mut JNIEnv,
    _: jobject,
    op: jint,
    input: jbyteArray,
) -> jbyteArray {
    let j = &**env;
    if input.is_null() {
        return null_mut();
    }
    let n = j.GetArrayLength.unwrap()(env, input);
    if n < 0 || n as usize > formats::MAX_FILE + 16 {
        return null_mut();
    }
    let mut bytes = vec![0u8; n as usize];
    if n > 0 {
        j.GetByteArrayRegion.unwrap()(env, input, 0, n, bytes.as_mut_ptr().cast());
    }
    let response = std::panic::catch_unwind(|| dispatch(op, &bytes))
        .unwrap_or(Err("Unsupported or damaged file."))
        .unwrap_or_else(|e| format!("!{e}").into_bytes());
    let len = response.len() as jint;
    let out = j.NewByteArray.unwrap()(env, len);
    if !out.is_null() && len > 0 {
        j.SetByteArrayRegion.unwrap()(env, out, 0, len, response.as_ptr().cast());
    }
    out
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_fareezcen_umastudio_Engine_paint(
    env: *mut JNIEnv,
    _: jobject,
    w: jint,
    h: jint,
    camera: jfloatArray,
    selected: jint,
    wire: jboolean,
    pixels: jintArray,
) -> jboolean {
    let j = &**env;
    if !(2..=2048).contains(&w)
        || !(2..=2048).contains(&h)
        || w * h > 1200000
        || !(-1..128).contains(&selected)
        || camera.is_null()
        || pixels.is_null()
        || j.GetArrayLength.unwrap()(env, pixels) != w * h
        || j.GetArrayLength.unwrap()(env, camera) != 8
    {
        return 0;
    }
    let mut view = [0.; 8];
    j.GetFloatArrayRegion.unwrap()(env, camera, 0, 8, view.as_mut_ptr());
    if !view.iter().all(|x| x.is_finite()) {
        return 0;
    }
    FRAME.with_borrow_mut(|frame| {
        SCENE.with_borrow(|scene| {
            frame.render(scene, w as usize, h as usize, view, selected, wire != 0)
        });
        j.SetIntArrayRegion.unwrap()(env, pixels, 0, w * h, frame.pixels.as_ptr().cast());
    });
    1
}

#[no_mangle]
pub extern "system" fn Java_com_fareezcen_umastudio_Engine_pick(
    _: *mut JNIEnv,
    _: jobject,
    x: jint,
    y: jint,
) -> jint {
    FRAME.with_borrow(|f| f.pick(x as usize, y as usize))
}

fn dispatch(op: i32, bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
    if op == 10 || op == 11 {
        let i = bytes
            .iter()
            .take(12)
            .position(|x| *x == 0)
            .ok_or("Missing file type.")?;
        let ext = std::str::from_utf8(&bytes[..i]).map_err(|_| "Unknown file type.")?;
        let body = &bytes[i + 1..];
        if op == 10 {
            return formats::import(ext, body);
        }
        let data = std::str::from_utf8(body).map_err(|_| "Invalid project.")?;
        return formats::export(ext, &parse(data)?);
    }
    let data = std::str::from_utf8(bytes).map_err(|_| "Invalid UTF-8.")?;
    if op == 4 {
        SCENE.with_borrow_mut(|s| {
            *s = parse(data)?;
            Ok(Vec::new())
        })
    } else if op == 5 {
        let (id, transforms) = data.split_once(':').ok_or("Invalid selection.")?;
        let index = id.parse::<usize>().map_err(|_| "Invalid selection.")?;
        let [p, r, s]: [[f32; 3]; 3] =
            serde_json::from_str(transforms).map_err(|_| "Invalid transform.")?;
        SCENE.with_borrow_mut(|scene| {
            let o = scene.get_mut(index).ok_or("Invalid selection.")?;
            o.p = p;
            o.r = r;
            o.s = s;
            Ok(Vec::new())
        })
    } else {
        execute(op as u32, data).map(String::into_bytes)
    }
}
