// SPDX-License-Identifier: MIT OR Apache-2.0
// Refactors ProCraft's upstream image-import code into a helper shared by both editors.
// Original upstream licenses and notices remain in effect. Only original downstream
// contributions explicitly designated elsewhere may fall under LICENSE-FORK.md.
package io.github.artcraftandroid.procraft.canvas

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import io.github.artcraftandroid.procraft.core.sourceFromPicture
import java.io.InputStream

/** Same resolution and compositing rules in the Pocket and Full source editors. */
internal fun brushSourcePicture(
    open: () -> InputStream?,
    convert: (ByteArray, UInt, UInt) -> ByteArray = ::sourceFromPicture,
): ByteArray? = try {
    decodeBrushSourcePicture(open, convert)
} catch (_: OutOfMemoryError) {
    // A large source shouldn't close the editor on low-memory devices.
    null
}

private fun decodeBrushSourcePicture(
    open: () -> InputStream?,
    convert: (ByteArray, UInt, UInt) -> ByteArray,
): ByteArray? {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    open()?.use { BitmapFactory.decodeStream(it, null, bounds) }
    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
    var sample = 1
    while (maxOf(bounds.outWidth, bounds.outHeight) / sample > 2048) sample *= 2
    val bitmap = open()?.use {
        BitmapFactory.decodeStream(it, null, BitmapFactory.Options().apply {
            inSampleSize = sample
            inPreferredConfig = Bitmap.Config.ARGB_8888
        })
    }?.upright(pictureTurn(open)) ?: return null
    try {
        val (w, h) = bitmap.width to bitmap.height
        // A hardware bitmap does not support getPixels; ask for a software copy if needed.
        val readable = if (bitmap.config == Bitmap.Config.HARDWARE) bitmap.copy(Bitmap.Config.ARGB_8888, false) ?: return null else bitmap
        try {
            val argb = IntArray(w * h).also { readable.getPixels(it, 0, w, 0, 0, w, h) }
            val rgba = ByteArray(argb.size * 4)
            for ((i, c) in argb.withIndex()) {
                rgba[i * 4] = (c shr 16).toByte()
                rgba[i * 4 + 1] = (c shr 8).toByte()
                rgba[i * 4 + 2] = c.toByte()
                rgba[i * 4 + 3] = (c ushr 24).toByte()
            }
            return convert(rgba, w.toUInt(), h.toUInt()).takeIf { it.isNotEmpty() }
        } finally {
            if (readable !== bitmap) readable.recycle()
        }
    } finally {
        bitmap.recycle()
    }
}
