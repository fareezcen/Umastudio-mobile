// Kotlin calls these methods synchronously on the UI thread. The VM owns the
// arrays. Use JNI region copies so no heap references survive a method call.
use super::{execute, parse, raster::Frame, Object};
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
    if !(0..=65536).contains(&n) {
        return null_mut();
    }
    let mut bytes = vec![0u8; n as usize];
    if n > 0 {
        j.GetByteArrayRegion.unwrap()(env, input, 0, n, bytes.as_mut_ptr().cast());
    }
    let data = std::str::from_utf8(&bytes).unwrap_or("");
    let response = if op == 4 {
        parse(data).map(|scene| {
            SCENE.with_borrow_mut(|s| *s = scene);
            String::new()
        })
    } else {
        execute(op as u32, data)
    }
    .unwrap_or_else(|e| format!("!{e}"));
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
