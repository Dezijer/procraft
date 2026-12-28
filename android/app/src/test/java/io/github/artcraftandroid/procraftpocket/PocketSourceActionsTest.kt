// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original downstream file; see LICENSE-FORK.md for the scope of this notice.
// Copyright (c) 2026 the Dezijer fork contributors.
package io.github.artcraftandroid.procraftpocket

import android.app.Application
import android.graphics.BitmapFactory
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import io.github.artcraftandroid.procraft.SaveToGalleryActivity
import io.github.artcraftandroid.procraft.core.CanvasSessionInterface
import io.github.artcraftandroid.procraft.core.SourceKind
import io.github.artcraftandroid.procraft.forgetLanguage
import io.github.artcraftandroid.procraft.sources.UserBrushSources
import io.github.artcraftandroid.procraft.ui.ActivityKnown
import org.junit.Assert.*
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.File
import java.lang.reflect.Proxy

/** Exercise the real Pocket source editor buttons without needing an imported copyrighted brush or a GPU. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "w390dp-h844dp-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PocketSourceActionsTest {
    private val compose = createAndroidComposeRule<ComponentActivity>()
    @get:Rule val rules: RuleChain = RuleChain.outerRule(ActivityKnown()).around(compose)

    @Test fun fullMaskSavedExportedAndPickedWithoutEarlyCommit() {
        forgetLanguage()
        val pixels = ByteArray(1024 * 1024) { (it + it / 1024).toByte() }
        val target = UserBrushSources(File(compose.activity.filesDir, "user-brush-sources/v1"))
        var committed: ByteArray? = null
        var kept = false
        val mockSession = Proxy.newProxyInstance(CanvasSessionInterface::class.java.classLoader, arrayOf(CanvasSessionInterface::class.java)) { self, method, args ->
            when (method.name) {
                "studioSourcePicture" -> pixels
                "setStudioSource" -> { committed = args!![1] as ByteArray; true }
                "hashCode" -> System.identityHashCode(self)
                "equals" -> self === args?.firstOrNull()
                "toString" -> "Fixture session"
                else -> error("Unexpected source read or brush change: ${method.name}")
            }
        } as CanvasSessionInterface
        compose.setContent { SourceEditor(mockSession, SourceKind.SHAPE, "Fixture", stockNames = { emptyList() }) { kept = it } }
        compose.onNodeWithText("Save to Library").performClick()
        compose.onNodeWithText("Save").performClick()
        compose.waitUntil(5000) { target.list(false).isNotEmpty() }
        val entry = target.list(false).single()
        assertEquals("Fixture - Shape Source", entry.name)
        assertArrayEquals(pixels, target.read(false, entry))
        assertTrue(target.list(true).isEmpty())
        compose.onNodeWithText("Save to Gallery").performClick()
        val activity = shadowOf(compose.activity)
        compose.waitUntil(5000) { activity.peekNextStartedActivity() != null }
        val intent = activity.nextStartedActivity
        assertEquals(SaveToGalleryActivity::class.java.name, intent.component?.className)
        val png = intent.getStringArrayExtra("paths")!!.single()
        assertTrue(File(png).isFile)
        val picture = BitmapFactory.decodeFile(png)
        assertEquals(1024, picture.width)
        assertEquals(1024, picture.height)
        assertEquals(android.graphics.Color.rgb(136, 136, 136), picture.getPixel(123, 13))
        assertNull(committed)
        compose.onNodeWithText("Invert").performClick()
        compose.onNodeWithText("Source Library").performClick()
        compose.waitUntil(5000) { compose.onAllNodes(androidx.compose.ui.test.hasText(entry.name)).fetchSemanticsNodes().isNotEmpty() }
        compose.onNodeWithText(entry.name).performClick()
        compose.waitUntil(5000) { compose.onAllNodes(androidx.compose.ui.test.hasText("Invert")).fetchSemanticsNodes().isNotEmpty() }
        assertNull(committed)
        compose.onNodeWithContentDescription("Done").performClick()
        assertTrue(kept)
        assertArrayEquals(pixels, committed)
    }
}
