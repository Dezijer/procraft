// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original downstream file; see LICENSE-FORK.md for the scope of this notice.
// Copyright (c) 2026 the Dezijer fork contributors.
package io.github.artcraftandroid.procraft.sources;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import javax.imageio.ImageIO;

public class SourceChecks {
    public static void main(String[] args) throws Exception {
        File root = Files.createTempDirectory("brush-source-check").toFile();
        try {
            UserBrushSources library = new UserBrushSources(root);
            for (int side : new int[] {256, 512, 1024}) {
                byte[] pixels = new byte[side * side];
                new Random(side).nextBytes(pixels);
                var shape = library.save(false, "Ink / Tuší 🎨", pixels);
                var grain = library.save(true, "Ink / Tuší 🎨", pixels);
                check(shape.name.equals("Ink / Tuší 🎨"), "human display name");
                check(library.save(false, "rename duplicate?", pixels).id.equals(shape.id), "dedup");
                var reopened = new UserBrushSources(root);
                check(reopened.list(false).stream().anyMatch(x -> x.id.equals(shape.id)), "list after reopen");
                check(Arrays.equals(pixels, reopened.read(false, shape)), "pixel-exact shape");
                check(Arrays.equals(pixels, reopened.read(true, grain)), "pixel-exact grain");
                ByteArrayOutputStream png = new ByteArrayOutputStream();
                UserBrushSources.writePng(pixels, png);
                var decoded = ImageIO.read(new ByteArrayInputStream(png.toByteArray()));
                check(decoded.getWidth() == side && decoded.getHeight() == side, "original resolution");
                for (int y = 0; y < side; y++) for (int x = 0; x < side; x++) {
                    int grey = pixels[y*side+x] & 255;
                    check(decoded.getRaster().getSample(x,y,0) == grey, "PNG sample");
                    check(decoded.getRGB(x,y) == (0xff000000 | grey * 0x010101), "decoded opaque sRGB");
                }
            }
            check(library.list(false).size() == 3 && library.list(true).size() == 3, "categories");
            var grainOnly = library.save(true, "../outside", new byte[256*256]);
            expectException(() -> library.read(false, grainOnly));
            expectException(() -> library.save(false, "bad", new byte[10]));
            expectException(() -> library.save(false, "bad", new byte[300*300]));
            expectException(() -> library.save(false, "bad", new byte[2048*2048]));
            check(UserBrushSources.safeFilename("../test").indexOf('/') < 0, "sanitised export");
            var entry = library.list(false).get(0);
            var path = Files.walk(root.toPath()).filter(p -> p.getParent().endsWith("shapes") && p.getFileName().toString().startsWith(entry.id)).findFirst().orElseThrow();
            Files.write(path, new byte[]{1,2,3}); // damage must not poison the other library entries
            check(library.list(false).size() == 2, "truncated entries ignored");
            expectException(() -> library.read(false, entry));
            System.out.println("PASS: 3 source sizes, 2 libraries, persistence, dedup, invalid data, exact PNG samples.");
        } finally {
            try (var files = Files.walk(root.toPath())) { for (var file : files.sorted(Comparator.reverseOrder()).toList()) Files.delete(file); }
        }
    }
    private interface Action { void run() throws Exception; }
    private static void expectException(Action action) throws Exception {
        try { action.run(); } catch (IllegalArgumentException | IOException expected) { return; }
        throw new AssertionError("exception expected");
    }
    private static void check(boolean yes, String what) { if (!yes) throw new AssertionError(what); }
}
