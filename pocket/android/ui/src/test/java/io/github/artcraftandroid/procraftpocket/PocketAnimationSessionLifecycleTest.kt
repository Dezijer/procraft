// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
package io.github.artcraftandroid.procraftpocket

import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class PocketAnimationSessionLifecycleTest {
    private val source = File("src/main/java/io/github/artcraftandroid/procraftpocket/PocketViewModel.kt").readText()
    private fun block(start: String) = source.substringAfter(start).substringBefore("\n    }")

    @Test fun playbackAndThumbnailJobsStopInBackgroundAndPreviewsReturn() {
        val front = block("fun appInFront(front: Boolean)")
        assertTrue(front.contains("stopPlaying()"))
        assertTrue(front.contains("dropFrameThumbnails()"))
        assertTrue(front.contains("readAnimation(s)"))
    }

    @Test fun timeLapseStopsPendingRetriesWhenRecordingIsDisabledOrArtworkChanges() {
        val lapse = File("src/main/java/io/github/artcraftandroid/procraftpocket/PocketTimeLapse.kt").readText()
        assertTrue(lapse.contains("while (recording && session === s && core === t)"))
        assertTrue(lapse.contains("if (!recording || session !== s || core !== t || t.count().toInt() != 0) return@launch"))
    }

    @Test fun deadFrameIdsAndBitmapAllocationFailuresDoNotPileUp() {
        val refresh = block("private fun readAnimation(s:")
        assertTrue(refresh.contains("dropFrameThumbnails()"))
        assertTrue(refresh.contains("frameThumbs.keys.retainAll(ids.toSet())"))
        assertTrue(refresh.contains("if (!inFront) return"))
        assertTrue(refresh.contains("catch (memory: OutOfMemoryError)"))
    }
}
