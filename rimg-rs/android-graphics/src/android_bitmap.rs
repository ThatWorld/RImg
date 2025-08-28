use jni::{JNIEnv, objects::JObject};

use crate::graphics::{
    AndroidBitmapFormat, AndroidBitmapInfo, android_bitmap_get_info, android_bitmap_lock_pixels,
    android_bitmap_unlock_pixels,
};

/// Safe Rust wrapper around Android Bitmap NDK functions
pub type AndroidBitmapAddr = *mut ::std::os::raw::c_void;

pub struct AndroidBitmap<'a> {
    env: &'a JNIEnv<'a>,
    bitmap: &'a JObject<'a>,
    info: AndroidBitmapInfo,
    addr: AndroidBitmapAddr,
}

#[allow(unused)]
impl<'a> AndroidBitmap<'a> {
    /// Safe wrapper around AndroidBitmap_getInfo
    pub fn get_info(env: &JNIEnv<'a>, jbitmap: &JObject<'a>, info: &mut AndroidBitmapInfo) -> i32 {
        let env_interface = env.get_native_interface();
        unsafe { android_bitmap_get_info(env_interface, jbitmap.as_raw(), info) }
    }

    /// Safe wrapper around AndroidBitmap_lockPixels
    pub fn lock_pixels(env: &JNIEnv<'a>, jbitmap: &JObject<'a>) -> Result<AndroidBitmapAddr, i32> {
        let env_interface = env.get_native_interface();
        let mut addr: AndroidBitmapAddr = std::ptr::null_mut();
        let result =
            unsafe { android_bitmap_lock_pixels(env_interface, jbitmap.as_raw(), &mut addr) };
        if result == 0 { Ok(addr) } else { Err(result) }
    }

    /// Safe wrapper around AndroidBitmap_unlockPixels
    pub fn unlock_pixels(env: &JNIEnv<'a>, jbitmap: &JObject<'a>) -> i32 {
        let env_interface = env.get_native_interface();
        unsafe { android_bitmap_unlock_pixels(env_interface, jbitmap.as_raw()) }
    }

    /// Create a new AndroidBitmap instance from a given Java Bitmap object
    pub fn new(env: &'a JNIEnv<'a>, bitmap: &'a JObject<'a>) -> Result<Self, i32> {
        let mut info = AndroidBitmapInfo::default();
        let result = Self::get_info(env, bitmap, &mut info);
        if result != 0 {
            return Err(result);
        }
        let addr = Self::lock_pixels(env, bitmap)?;
        Ok(Self {
            env,
            bitmap,
            info,
            addr,
        })
    }

    /// Get bitmap info
    pub fn info(&self) -> &AndroidBitmapInfo {
        &self.info
    }

    /// Get bitmap pixel data as a byte slice with stride
    pub fn as_stride_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self.addr as *const u8,
                (self.info.stride * self.info.height) as usize,
            )
        }
    }

    /// Get bitmap pixel data as a byte slice
    pub fn as_bytes(&self) -> Result<&[u8], String> {
        let bytes_per_pixel = match self.info.format {
            AndroidBitmapFormat::Rgba8888 => 4,
            AndroidBitmapFormat::Rgb565 => 2,
            AndroidBitmapFormat::Rgba4444 => 2,
            AndroidBitmapFormat::A8 => 1,
            AndroidBitmapFormat::RgbaF16 => 8,
            _ => {
                return Err(format!(
                    "Unknown AndroidBitmapFormat: {:?}",
                    self.info.format
                ));
            }
        };

        Ok(unsafe {
            std::slice::from_raw_parts(
                self.addr as *const u8,
                (self.info.width * self.info.height * bytes_per_pixel) as usize,
            )
        })
    }
}

/// Automatically unlock pixels when AndridBitmap goes out of scope
impl Drop for AndroidBitmap<'_> {
    fn drop(&mut self) {
        let result = Self::unlock_pixels(self.env, self.bitmap);
        if result != 0 {
            eprintln!("[AndroidBitmap] unlock_pixels failed with code: {}", result);
        }
    }
}
