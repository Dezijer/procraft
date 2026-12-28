package io.github.artcraftandroid.procraft.ui

import io.github.artcraftandroid.procraft.canvas.CanvasViewModel.CursorStyle
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test

class BrushCursorTest {
    @Test
    fun perBrushABrushWithNoOutlineOfItsOwnStillShowsLinesUnlessItsFillShows() {
        // painting (no fill) or hovering with no fill: the contrasting lines, never nothing
        assertEquals(CursorLines.CONTRAST, cursorLines(CursorStyle.BRUSH, 0, filled = false))
        // hovering, its stamp filling it: the fill alone, as the brush says
        assertEquals(CursorLines.NONE, cursorLines(CursorStyle.BRUSH, 0, filled = true))
        // its own outline, whatever the fill
        assertEquals(CursorLines.CONTRAST, cursorLines(CursorStyle.BRUSH, 1, filled = true))
        assertEquals(CursorLines.COLOUR, cursorLines(CursorStyle.BRUSH, 2, filled = false))
        assertEquals(CursorLines.COLOUR, cursorLines(CursorStyle.BRUSH, 2, filled = true))
    }

    // This fork-specific regression case only: LicenseRef-Dezijer-Fork-Only; see LICENSE-FORK.md.
    @Test
    fun globalFillOverrideKeepsAnOutlineAndRestoresTheSameBrushStamp() {
        val stamp = Any()
        val hidden = hoverStamp(stamp, hovering = true, allowFill = false)
        assertNull(hidden)
        assertEquals(CursorLines.CONTRAST, cursorLines(CursorStyle.BRUSH, 0, filled = hidden != null))
        assertSame(stamp, hoverStamp(stamp, hovering = true, allowFill = true))
        // The override must never invent a fill for the eraser, or for a stroke in progress.
        for (enabled in listOf(false, true)) {
            assertNull(hoverStamp(null, hovering = true, allowFill = enabled))
            assertNull(hoverStamp(stamp, hovering = false, allowFill = enabled))
        }
    }

    @Test
    fun theHoverFillShowsAsStrongAsTheBrushPaintsAtItsEstimatedPressure() {
        // a brush whose opacity follows the pressure: faint at the estimate, the picture showing through
        assertEquals(0.44f, hoverFillStrength(1f, 0.44f), 1e-6f)
        // one that doesn't: as strong as it paints
        assertEquals(0.8f, hoverFillStrength(0.8f, 1f), 1e-6f)
        assertEquals(0f, hoverFillStrength(1.5f, -1f), 1e-6f)
    }

    @Test
    fun theEraserAndTheSmudgeShowNoFillAndAHoverFadesItsFillIn() {
        // (the core gives the eraser and the smudge no fill: #424's black disc under the eraser)
        // a hover only just begun shows no fill, however strongly the brush paints
        assertEquals(0f, hoverFillStrength(1f, 1f, shown = 0f), 1e-6f)
        assertEquals(0.4f, hoverFillStrength(0.8f, 1f, shown = 0.5f), 1e-6f)
        assertEquals(0.8f, hoverFillStrength(0.8f, 1f, shown = 2f), 1e-6f)
    }

    @Test
    fun anOutlineOfATinyStampStillShows() {
        // a light touch's stamp a pixel across, on a canvas zoomed out: the least ring, not none (#623)
        assertEquals(2f, cursorRingRadius(0.5f), 0f)
        assertEquals(2f, cursorRingRadius(1.9f), 0f)
        assertEquals(37.5f, cursorRingRadius(37.5f), 0f)
    }

    // Keep a cursor outline if the stamp is too small to draw, even on a fill-only brush.
    @Test
    fun aSubpixelFillMustNotHideTheOnlyVisibleOutline() {
        assertEquals(CursorLines.CONTRAST, cursorLines(CursorStyle.BRUSH, 0,
            filled = hoverFillReplacesOutline(hasStamp = true, radius = 0.8f, painted = 0.8f)))
        assertEquals(CursorLines.NONE, cursorLines(CursorStyle.BRUSH, 0,
            filled = hoverFillReplacesOutline(hasStamp = true, radius = 1f, painted = 0.8f)))
        assertEquals(CursorLines.CONTRAST, cursorLines(CursorStyle.BRUSH, 0,
            filled = hoverFillReplacesOutline(hasStamp = false, radius = 3f, painted = 0.8f)))
        assertEquals(CursorLines.CONTRAST, cursorLines(CursorStyle.BRUSH, 0,
            filled = hoverFillReplacesOutline(hasStamp = true, radius = 3f, painted = 0.09f)))
    }

    @Test
    fun theStyleChosenForEveryBrushGoesOverTheBrushsOwn() {
        for (outline in 0..2) for (filled in listOf(false, true)) {
            assertEquals(CursorLines.CONTRAST, cursorLines(CursorStyle.CONTRAST, outline, filled))
            assertEquals(CursorLines.COLOUR, cursorLines(CursorStyle.COLOR, outline, filled))
        }
    }
}
