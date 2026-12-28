// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original fork regression test; see LICENSE-FORK.md.
package io.github.artcraftandroid.procraftpocket

import java.io.File
import org.junit.Assert.assertTrue
import org.junit.Test

/** The four-finger gesture and the QuickMenu action must use the same manual visibility toggle. */
class PocketManualFullScreenTest {
    private val dir = File("src/main/java/io/github/artcraftandroid/procraftpocket")
    private fun source(file: String) = File(dir, file).readText()

    @Test
    fun fourFingerTapAndQuickMenuReachTheSameToggle() {
        assertTrue(source("PocketPrefsPages.kt").contains("fourTap = GestureAction.FULL_SCREEN"))
        assertTrue(source("PocketCanvasView.kt").contains("TouchCommand.ToggleBars -> onToggleBars()"))
        assertTrue(source("PocketCanvasScreen.kt").contains("v.onToggleBars = { vm.toggleBars() }"))
        assertTrue(source("PocketViewModel.kt").contains("QuickRun.FullScreen -> toggleBars()"))
    }

    @Test
    fun manualHideDoesNotSetTheAutomaticReturnTimer() {
        val vm = source("PocketViewModel.kt")
        val manual = vm.substringAfter("fun toggleBars()").substringBefore("\n    }")
        assertTrue(manual.contains("autoHidBars = false"))
        assertTrue(manual.contains("barsBack?.cancel()"))
        assertTrue(vm.contains("autoBarsStep(true, painting, !barsHidden, autoHidBars,"))
        assertTrue(vm.contains("if (autoHidBars && !painting)"))
    }
}
