use core::luban::Luban;
use std::ffi::c_void;

use android_graphics::AndroidBitmap;
use android_logcat::{ExpectLogcat, Log};
use jni::{
    JNIEnv, JavaVM,
    objects::{JByteArray, JObject},
    sys::{JNI_VERSION_1_6, jint},
};

/// Called when the native library is loaded
#[unsafe(no_mangle)]
pub extern "C" fn JNI_OnLoad(_vm: JavaVM, _: *mut c_void) -> jint {
    Log::init("Rimg", false);
    JNI_VERSION_1_6
}

/// Compress image using Luban algorithm
#[unsafe(no_mangle)]
extern "C" fn Java_io_github_thatworld_rimg_RImg_lubanCompress<'a>(
    env: JNIEnv<'a>,
    _thiz: JObject<'a>,
    bytes: JByteArray<'a>,
) -> JByteArray<'a> {
    let bytes = env
        .convert_byte_array(&bytes)
        .expect_log("Failed to convert byte array");

    let compressed = Luban::from_raw(&bytes)
        .expect_log("Failed to create Luban from raw bytes")
        .compress(core::FilterType::Triangle)
        .expect_log("Failed to compress image");

    env.byte_array_from_slice(&compressed)
        .expect_log("Failed to create byte array")
}

/// Test function to check bitmap info and memory usage
#[unsafe(no_mangle)]
extern "C" fn Java_io_github_thatworld_rimg_RImg_testBitmap<'a>(
    env: JNIEnv<'a>,
    _thiz: JObject<'a>,
    bitmap: JObject<'a>,
) {
    let bitmap = AndroidBitmap::new(&env, &bitmap).expect_log("Failed to create AndridBitmap");
    let info = bitmap.info();
    let bytes = bitmap.as_bytes().expect_log("Failed to get bitmap bytes");

    Log::i(&format!(
        "Bitmap memory usage size: {} bytes, width: {}, height: {}, stride: {}, format: {:?}",
        bytes.len(),
        info.width,
        info.height,
        info.stride,
        info.format
    ));
}
