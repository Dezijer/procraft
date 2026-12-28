// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
package io.github.artcraftandroid.procraft.ui

import io.github.artcraftandroid.procraft.core.CanvasSessionInterface
import io.github.artcraftandroid.procraft.core.LayerInfo
import io.github.artcraftandroid.procraft.core.LayerType

/** Only a single selected final paint layer must stay. Masks, text, groups and filters can be deleted. */
internal fun clearInsteadOfDelete(layers: List<LayerInfo>, targetIds: Set<ULong>): LayerInfo? {
    val target = layers.singleOrNull { it.id in targetIds } ?: return null
    if (targetIds.size != 1) return null
    return target.takeIf {
        it.kind == LayerType.PAINT && !it.text && it.filter == null &&
            layers.count { row -> row.kind != LayerType.MASK } == 1
    }
}


/** A stale menu action must never clear whatever layer happens to be current. */
internal fun clearTargetLayer(session: CanvasSessionInterface, id: ULong) {
    if (session.selectLayer(id)) session.clearLayer()
}
