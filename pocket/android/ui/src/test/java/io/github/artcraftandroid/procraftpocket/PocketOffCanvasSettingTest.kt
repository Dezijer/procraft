// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original fork regression test; see LICENSE-FORK.md.
package io.github.artcraftandroid.procraftpocket

import java.io.File
import org.junit.Assert.assertTrue
import org.junit.Test

/** The pixel round-trip (including native save, undo and redo) is covered in core::transform.
 * Check the Android route as well: Pocket used to show Full's switch but never apply it.
 */
class PocketOffCanvasSettingTest {
    private val phone = File("src/main/java/io/github/artcraftandroid/procraftpocket")
    private val full = File("../../../android/app/src/main/java/io/github/artcraftandroid/procraft")
    private fun source(file: String) = File(phone, file).readText()
    private fun block(text: String, start: String) = text.substringAfter(start).substringBefore("\n    }")

    @Test
    fun phoneReadsTheSameOptionalSwitchAsTheSettingsActivity() {
        val settings = File(full, "SettingsActivity.kt").readText()
        val tablet = File(full, "canvas/CanvasViewModel.kt").readText()
        val phonePrefs = source("PocketTheme.kt")
        assertTrue(settings.contains("getSharedPreferences(\"interface\","))
        assertTrue(settings.contains("Toggle(CanvasViewModel.KEEP_OFF_CANVAS,"))
        assertTrue(tablet.contains("KEEP_OFF_CANVAS = \"keep_off_canvas\""))
        assertTrue(phonePrefs.contains("SHARED_PREFS_FILE = \"interface\""))
        assertTrue(phonePrefs.contains("shared.getBoolean(\"keep_off_canvas\", false)"))
    }

    @Test
    fun pocketAppliesTheSwitchWhenOpeningArtAndWhenReturningFromSettings() {
        val vm = source("PocketViewModel.kt")
        val root = source("PocketRoot.kt")
        assertTrue(root.contains("Lifecycle.Event.ON_START) vm.appInFront(true)"))
        val opening = block(vm, "private fun start(then:")
        assertTrue(opening.contains("made.first.setKeepOffCanvasPaint(prefs.keepOffCanvas)"))
        val resume = block(vm, "fun appInFront(front: Boolean)")
        assertTrue(resume.contains("if (front) s.setKeepOffCanvasPaint(prefs.keepOffCanvas)"))
    }
}
