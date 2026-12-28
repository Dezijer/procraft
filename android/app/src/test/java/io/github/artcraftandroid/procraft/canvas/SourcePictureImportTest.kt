// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Copyright (c) 2026 the Dezijer fork contributors.
package io.github.artcraftandroid.procraft.canvas

import android.app.Application
import android.graphics.Bitmap
import io.github.artcraftandroid.procraft.sources.UserBrushSources
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SourcePictureImportTest {
    @Test fun exportedPhotoArrivesAtTheRustConverterAtFullResolution() {
        val side = 1024
        val mask = ByteArray(side * side) { i -> if ((i % side + i / side) % 2 == 0) 0 else 255.toByte() }
        val png = ByteArrayOutputStream().also { UserBrushSources.writePng(mask, it) }.toByteArray()
        var called = false
        val roundtrip = brushSourcePicture(open = { ByteArrayInputStream(png) }) { rgba, w, h ->
            called = true
            assertEquals(1024u, w)
            assertEquals(1024u, h)
            assertEquals(side * side * 4, rgba.size)
            for (i in mask.indices) {
                assertEquals(mask[i], rgba[4 * i])
                assertEquals(mask[i], rgba[4 * i + 1])
                assertEquals(mask[i], rgba[4 * i + 2])
                assertEquals(255.toByte(), rgba[4 * i + 3])
            }
            ByteArray(mask.size) { rgba[it * 4] }
        }
        assertTrue(called)
        assertArrayEquals(mask, roundtrip)
    }

    @Test fun translucentAndRectangularPictureKeepsAlphaAndTheWholeRectangle() {
        val bitmap = Bitmap.createBitmap(1024, 512, Bitmap.Config.ARGB_8888)
        bitmap.eraseColor(android.graphics.Color.argb(64, 255, 255, 255))
        // An opaque black feature at the extreme left, which the former center crop discarded.
        bitmap.setPixel(0, 0, android.graphics.Color.BLACK)
        val png = ByteArrayOutputStream().also { assertTrue(bitmap.compress(Bitmap.CompressFormat.PNG, 100, it)) }.toByteArray()
        bitmap.recycle()
        var called = false
        assertNotNull(brushSourcePicture(open = { ByteArrayInputStream(png) }) { rgba, w, h ->
            called = true
            assertEquals(1024u, w)
            assertEquals(512u, h)
            assertArrayEquals(byteArrayOf(0, 0, 0, 255.toByte()), rgba.copyOfRange(0, 4))
            assertArrayEquals(byteArrayOf(255.toByte(), 255.toByte(), 255.toByte(), 64), rgba.copyOfRange(4, 8))
            byteArrayOf(1)
        })
        assertTrue(called)
    }

    @Test fun unreadableSourceNeverCallsCoreConverter() {
        assertNull(brushSourcePicture(open = { ByteArrayInputStream(byteArrayOf(1, 2, 3)) }) { _, _, _ ->
            fail("Bad picture reached the core")
            byteArrayOf()
        })
    }
}
