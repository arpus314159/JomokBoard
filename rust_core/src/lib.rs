use jni::objects::JClass;
use jni::sys::jint;
use jni::JNIEnv;
use std::panic::{catch_unwind, AssertUnwindSafe};

const INDEX_X: i32 = 0;
const INDEX_Y: i32 = 1;
const ELEMENT_SIZE: i32 = 2;

#[no_mangle]
pub extern "system" fn Java_com_android_inputmethod_latin_RustCore_coordBaseIndex(
    _env: JNIEnv,
    _class: JClass,
    index: jint,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        index.max(0).saturating_mul(ELEMENT_SIZE)
    }))
    .unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_android_inputmethod_latin_RustCore_coordXIndex(
    _env: JNIEnv,
    _class: JClass,
    index: jint,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        index.max(0).saturating_mul(ELEMENT_SIZE).saturating_add(INDEX_X)
    }))
    .unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_android_inputmethod_latin_RustCore_coordYIndex(
    _env: JNIEnv,
    _class: JClass,
    index: jint,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        index.max(0).saturating_mul(ELEMENT_SIZE).saturating_add(INDEX_Y)
    }))
    .unwrap_or(1)
}

#[no_mangle]
pub extern "system" fn Java_com_android_inputmethod_latin_RustCore_coordArrayLen(
    _env: JNIEnv,
    _class: JClass,
    array_size: jint,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        array_size.max(0).saturating_mul(ELEMENT_SIZE)
    }))
    .unwrap_or(0)
}
