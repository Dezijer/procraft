// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
package io.github.artcraftandroid.procraft.ui

import io.github.artcraftandroid.procraft.core.CanvasSessionInterface
import io.github.artcraftandroid.procraft.core.LayerInfo
import io.github.artcraftandroid.procraft.core.LayerType
import org.junit.Assert.*
import org.junit.Test
import java.lang.reflect.Proxy

class LayerDeletionTest {
    private fun layer(id: ULong, kind: LayerType = LayerType.PAINT, text: Boolean = false) = LayerInfo(
        id = id, name = "Layer $id", visible = true, opacity = 1f, blend = 0u, alphaLock = false, clipped = false, locked = false,
        current = false, picked = false, reference = false, `private` = false, assisted = false, kind = kind, parent = null,
        collapsed = false, text = text, pluginKind = null, depth = 0u, soloedOut = false, canMerge = true, canCombine = true, canClip = true,
    )

    private val paint = layer(1u)
    private val mask = layer(2u, kind = LayerType.MASK)
    private val secondPaint = layer(3u)

    @Test fun aSolePaintLayerMayClearButItsMaskMustDelete() {
        assertEquals(paint, clearInsteadOfDelete(listOf(paint), setOf(paint.id)))
        assertEquals(paint, clearInsteadOfDelete(listOf(mask, paint), setOf(paint.id)))
        assertNull(clearInsteadOfDelete(listOf(mask, paint), setOf(mask.id)))
    }

    @Test fun severalTargetsNeverClearAnArbitraryLayer() {
        assertNull(clearInsteadOfDelete(listOf(mask, paint), setOf(paint.id, mask.id)))
        assertNull(clearInsteadOfDelete(listOf(paint, secondPaint), setOf(paint.id)))
        assertNull(clearInsteadOfDelete(listOf(paint, secondPaint), setOf(paint.id, secondPaint.id)))
    }

    @Test fun clearingOnlyTouchesSuccessfullySelectedLayer() {
        for (selects in listOf(false, true)) {
            val calls = mutableListOf<String>()
            val session = Proxy.newProxyInstance(CanvasSessionInterface::class.java.classLoader, arrayOf(CanvasSessionInterface::class.java)) { _, method, _ ->
                val name = method.name.substringBefore('-')
                calls += name
                when (name) {
                    "selectLayer" -> selects
                    "clearLayer" -> true
                    else -> error(name)
                }
            } as CanvasSessionInterface
            clearTargetLayer(session, paint.id)
            assertEquals(if (selects) listOf("selectLayer", "clearLayer") else listOf("selectLayer"), calls)
        }
    }

    @Test fun absentAndNonPaintTargetsNeverClearCurrentPaint() {
        assertNull(clearInsteadOfDelete(listOf(paint), emptySet()))
        assertNull(clearInsteadOfDelete(listOf(paint), setOf(98uL)))
        assertNull(clearInsteadOfDelete(emptyList(), setOf(paint.id)))
        val text = layer(4u, text = true)
        assertNull(clearInsteadOfDelete(listOf(text), setOf(text.id)))
        val group = layer(5u, kind = LayerType.GROUP)
        assertNull(clearInsteadOfDelete(listOf(group), setOf(group.id)))
    }
}
