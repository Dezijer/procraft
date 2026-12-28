// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original downstream file; see LICENSE-FORK.md for the scope of this notice.
// Copyright (c) 2026 the Dezijer fork contributors.
package io.github.artcraftandroid.procraft.sources

import android.content.Context
import android.graphics.Bitmap
import android.widget.Toast
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.*
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import io.github.artcraftandroid.procraft.SaveToGalleryActivity
import io.github.artcraftandroid.procraft.tr
import java.io.File
import java.io.IOException
import java.nio.file.Files
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

internal class SourceShelf(private val context: Context) {
    private val store = UserBrushSources(File(context.filesDir, "user-brush-sources/v1"))
    suspend fun read(grain: Boolean, entry: UserBrushSources.Entry) =
        withContext(Dispatchers.IO) { store.read(grain, entry) }
    suspend fun list(grain: Boolean): List<UserBrushSources.Entry> =
        withContext(Dispatchers.IO) { store.list(grain) }
    suspend fun save(grain: Boolean, title: String, pixels: ByteArray): UserBrushSources.Entry =
        withContext(Dispatchers.IO) { store.save(grain, title, pixels) }

    suspend fun thumbnail(grain: Boolean, entry: UserBrushSources.Entry): ImageBitmap = withContext(Dispatchers.IO) {
        val data = store.read(grain, entry)
        val side = 128
        val argb = IntArray(side * side) { i ->
            val y = (i / side) * entry.side / side
            val x = (i % side) * entry.side / side
            val grey = data[y * entry.side + x].toInt() and 255
            0xff000000.toInt() or (grey * 0x010101)
        }
        Bitmap.createBitmap(argb, side, side, Bitmap.Config.ARGB_8888).asImageBitmap()
    }

    suspend fun galleryFile(title: String, pixels: ByteArray): File = withContext(Dispatchers.IO) {
        // The gallery activity reads asynchronously, and can pause for a permission prompt on Android 8/9.
        val cache = File(context.cacheDir, "brush-source-exports")
        Files.createDirectories(cache.toPath())
        cache.listFiles()?.filter { it.isDirectory && System.currentTimeMillis() - it.lastModified() > 7L * 24 * 60 * 60 * 1000 }
            ?.forEach { it.deleteRecursively() }
        val dir = Files.createTempDirectory(cache.toPath(), "export-").toFile()
        val file = File(dir, UserBrushSources.safeFilename(title) + ".png")
        try {
            file.outputStream().buffered().use { UserBrushSources.writePng(pixels, it) }
            file
        } catch (e: IOException) {
            dir.deleteRecursively()
            throw e
        }
    }
}

/** Turns on-disk failures into a visible result; never consume a cancelled picker coroutine. */
internal suspend fun <T> sourceAttempt(context: Context, error: String, run: suspend () -> T): T? =
    try { run() } catch (cancel: CancellationException) { throw cancel } catch (failed: Exception) {
        Toast.makeText(context, error, Toast.LENGTH_SHORT).show()
        null
    }

internal class KeepSourceActions(val shelf: SourceShelf, val save: () -> Unit, val export: () -> Unit)

/** Save or export the editor's CURRENT image, not its downsampled preview. Caller only enables these actions for real masks. */
@Composable
internal fun sourceActions(grain: Boolean, brush: String, pixels: () -> ByteArray): KeepSourceActions {
    val context = LocalContext.current
    val shelf = remember(context) { SourceShelf(context.applicationContext) }
    val scope = rememberCoroutineScope()
    val kind = if (grain) tr("Grain Source") else tr("Shape Source")
    val suggested = listOf(brush.trim(), kind).filter(String::isNotEmpty).joinToString(" - ")
    var naming by remember(grain) { mutableStateOf(false) }
    var title by remember(grain, brush) { mutableStateOf(suggested) }
    val failed = tr("Couldn't save the file")
    if (naming) AlertDialog(
        onDismissRequest = { naming = false },
        title = { Text(tr("Save to Library")) },
        text = { OutlinedTextField(value = title, onValueChange = { title = it.take(96) }, singleLine = true, label = { Text(tr("Name")) }) },
        dismissButton = { TextButton(onClick = { naming = false }) { Text(tr("Cancel")) } },
        confirmButton = {
            TextButton(enabled = title.isNotBlank(), onClick = {
                val label = title
                naming = false
                scope.launch {
                    sourceAttempt(context, failed) {
                        val value = withContext(Dispatchers.Default) { pixels() }
                        val saved = shelf.save(grain, label, value)
                        Toast.makeText(context, tr("Saved to Library") + ": " + saved.name, Toast.LENGTH_SHORT).show()
                    }
                }
            }) { Text(tr("Save")) }
        },
    )
    return KeepSourceActions(shelf, save = { title = suggested; naming = true }, export = {
        scope.launch {
            sourceAttempt(context, tr("Couldn't save to Gallery")) {
                val file = shelf.galleryFile(suggested, withContext(Dispatchers.Default) { pixels() })
                context.startActivity(SaveToGalleryActivity.intent(context, listOf(file), "image/png"))
            }
        }
    })
}
