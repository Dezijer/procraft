// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
package io.github.artcraftandroid.procraft.canvas

import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/** Android's native session and bitmap decoder need a device; lock down the host lifecycle routing. */
class AnimationSessionLifecycleTest {
    private val source = File("src/main/java/io/github/artcraftandroid/procraft/canvas/CanvasViewModel.kt").readText()
    private fun block(start: String) = source.substringAfter(start).substringBefore("\n    }")

    @Test fun leavingArtworkStopsPlaybackBeforeSaveAndDropsItsPreviews() {
        val close = block("fun closeArtwork(")
        assertTrue(close.contains("stopPlaying()"))
        assertTrue(close.indexOf("stopPlaying()") < close.indexOf("saveToLeave("))
        val leave = block("private fun leave(s:")
        assertTrue(leave.contains("dropFrameThumbnails()"))
    }

    @Test fun obsoleteFrameIdsAndBackgroundWorkAreNotRetained() {
        val refresh = block("private fun refreshAnimation()")
        assertTrue(refresh.contains("dropFrameThumbnails()"))
        assertTrue(refresh.contains("frameThumbnails.keys.retainAll(animationFrames.toSet())"))
        val preview = block("private fun refreshFrameThumbnails()")
        assertTrue(preview.contains("if (!inFront) return"))
        assertTrue(preview.contains("catch (memory: OutOfMemoryError)"))
        val lifecycle = block("fun appInFront(front: Boolean)")
        assertTrue(lifecycle.contains("dropFrameThumbnails()"))
        assertTrue(lifecycle.contains("refreshFrameThumbnails()"))
    }
}
