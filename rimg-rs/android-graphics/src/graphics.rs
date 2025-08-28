/// Bitmap pixel format.
#[repr(i32)]
#[allow(unused)]
#[derive(Debug)]
pub enum AndroidBitmapFormat {
    NONE = 0,
    Rgba8888 = 1,
    Rgb565 = 4,
    Rgba4444 = 7,
    A8 = 8,
    RgbaF16 = 9,
}

impl Default for AndroidBitmapFormat {
    fn default() -> Self {
        AndroidBitmapFormat::NONE
    }
}

/// Information about a bitmap.
#[repr(C)]
#[derive(Debug, Default)]
pub struct AndroidBitmapInfo {
    /** The bitmap width in pixels. */
    pub width: u32,
    /** The bitmap height in pixels. */
    pub height: u32,
    /** The number of byte per row. */
    pub stride: u32,
    /** The bitmap pixel format. See {@link AndroidBitmapFormat} */
    pub format: AndroidBitmapFormat,
    /** Bitfield containing information about the bitmap.
     *
     * <p>Two bits are used to encode alpha. Use {@link ANDROID_BITMAP_FLAGS_ALPHA_MASK}
     * and {@link ANDROID_BITMAP_FLAGS_ALPHA_SHIFT} to retrieve them.</p>
     *
     * <p>One bit is used to encode whether the Bitmap uses the HARDWARE Config. Use
     * {@link ANDROID_BITMAP_FLAGS_IS_HARDWARE} to know.</p>
     *
     * <p>These flags were introduced in API level 30.</p>
     */
    pub flags: u32,
}

#[link(name = "jnigraphics", kind = "dylib")]
unsafe extern "C" {
    /**
     * Given a java bitmap object, fill out the {@link AndroidBitmapInfo} struct for it.
     * If the call fails, the info parameter will be ignored.
     */
    #[link_name = "AndroidBitmap_getInfo"]
    pub fn android_bitmap_get_info(
        env: *mut jni::sys::JNIEnv,
        jbitmap: jni::sys::jobject,
        info: *mut AndroidBitmapInfo,
    ) -> i32;

    /**
     * Given a java bitmap object, attempt to lock the pixel address.
     * Locking will ensure that the memory for the pixels will not move
     * until the unlockPixels call, and ensure that, if the pixels had been
     * previously purged, they will have been restored.
     *
     * If this call succeeds, it must be balanced by a call to
     * AndroidBitmap_unlockPixels, after which time the address of the pixels should
     * no longer be used.
     *
     * If this succeeds, *addrPtr will be set to the pixel address. If the call
     * fails, addrPtr will be ignored.
     */
    #[link_name = "AndroidBitmap_lockPixels"]
    pub fn android_bitmap_lock_pixels(
        env: *mut jni::sys::JNIEnv,
        jbitmap: jni::sys::jobject,
        addrPtr: *mut *mut ::std::os::raw::c_void,
    ) -> i32;

    /**
     * Call this to balance a successful call to AndroidBitmap_lockPixels.
     */
    #[link_name = "AndroidBitmap_unlockPixels"]
    pub fn android_bitmap_unlock_pixels(
        env: *mut jni::sys::JNIEnv,
        jbitmap: jni::sys::jobject,
    ) -> i32;
}
