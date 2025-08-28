package io.github.thatworld.rimg

import android.graphics.Bitmap

object RImg {

    /**
     * Compress the given bitmap using the Luban algorithm.
     */
    external fun lubanCompress(bytes: ByteArray): ByteArray

    external fun testBitmap(bitmap: Bitmap)
}