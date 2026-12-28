// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original downstream file; see LICENSE-FORK.md for the scope of this notice.
// Copyright (c) 2026 the Dezijer fork contributors.
package io.github.artcraftandroid.procraft.sources;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
import java.util.zip.CRC32;
import java.util.zip.InflaterInputStream;
import org.junit.Test;

public class SourceChecks {
    @Test
    public void sourceLibraryAndPngRoundTrip() throws Exception {
        main(new String[0]);
    }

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
                checkPng(png.toByteArray(), side, pixels);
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
    /**
     * Independently decode this test's generated 8-bit sRGB RGB fixtures.
     * Android's test compile API has no java.desktop/ImageIO; use its standard
     * stream and zlib APIs instead. This is not a general-purpose image decoder.
     */
    private static void checkPng(byte[] bytes, int side, byte[] pixels) throws IOException {
        var png = new DataInputStream(new ByteArrayInputStream(bytes));
        check(png.readLong() == 0x89504e470d0a1a0aL, "PNG signature");
        var compressed = new ByteArrayOutputStream();
        boolean headerSeen = false, srgbSeen = false, ended = false;
        while (!ended) {
            check(png.available() >= 12, "complete PNG chunk");
            int length = png.readInt();
            check(length >= 0 && length <= png.available() - 8, "PNG chunk length");
            byte[] tag = new byte[4], data = new byte[length];
            png.readFully(tag);
            png.readFully(data);
            var crc = new CRC32();
            crc.update(tag);
            crc.update(data);
            check(png.readInt() == (int) crc.getValue(), "PNG chunk CRC");
            String kind = new String(tag, StandardCharsets.US_ASCII);
            check(headerSeen || kind.equals("IHDR"), "first PNG chunk is IHDR");
            switch (kind) {
                case "IHDR": {
                    check(!headerSeen && length == 13, "PNG header");
                    var header = new DataInputStream(new ByteArrayInputStream(data));
                    check(header.readInt() == side && header.readInt() == side, "original resolution");
                    check(header.readUnsignedByte() == 8 && header.readUnsignedByte() == 2,
                        "8-bit truecolour PNG without alpha");
                    check(header.readUnsignedByte() == 0 && header.readUnsignedByte() == 0
                        && header.readUnsignedByte() == 0, "standard non-interlaced PNG");
                    headerSeen = true;
                    break;
                }
                case "sRGB":
                    check(!srgbSeen && compressed.size() == 0 && length == 1
                        && (data[0] & 255) <= 3, "PNG sRGB intent");
                    srgbSeen = true;
                    break;
                case "IDAT":
                    compressed.write(data);
                    break;
                case "IEND":
                    check(length == 0 && srgbSeen && compressed.size() > 0 && png.read() == -1,
                        "complete explicit-sRGB PNG");
                    ended = true;
                    break;
                default:
                    // A tRNS chunk would make even truecolour pixels transparent;
                    // an alternate profile could change the sRGB values.
                    check(kind.charAt(0) >= 'a' && kind.charAt(0) <= 'z'
                        && !kind.equals("tRNS") && !kind.equals("iCCP"), "unexpected PNG chunk: " + kind);
            }
        }
        byte[] previous = new byte[side * 3], row = new byte[side * 3];
        try (var decoded = new DataInputStream(new InflaterInputStream(
                new ByteArrayInputStream(compressed.toByteArray())))) {
            for (int y = 0; y < side; y++) {
                int filter = decoded.readUnsignedByte();
                check(filter <= 4, "valid PNG scanline filter");
                decoded.readFully(row);
                for (int i = 0; i < row.length; i++) {
                    int left = i >= 3 ? row[i - 3] & 255 : 0;
                    int above = previous[i] & 255;
                    int upperLeft = i >= 3 ? previous[i - 3] & 255 : 0;
                    int predictor = switch (filter) {
                        case 1 -> left;
                        case 2 -> above;
                        case 3 -> (left + above) / 2;
                        case 4 -> paeth(left, above, upperLeft);
                        default -> 0;
                    };
                    row[i] = (byte) ((row[i] & 255) + predictor);
                }
                for (int x = 0; x < side; x++) {
                    int grey = pixels[y * side + x] & 255;
                    int red = row[x * 3] & 255, green = row[x * 3 + 1] & 255, blue = row[x * 3 + 2] & 255;
                    check(red == grey && green == grey && blue == grey, "PNG sample");
                    int argb = 0xff000000 | (red << 16) | (green << 8) | blue;
                    check(argb == (0xff000000 | grey * 0x010101), "decoded opaque sRGB");
                }
                byte[] swapped = previous;
                previous = row;
                row = swapped;
            }
            check(decoded.read() == -1, "exact decoded PNG length");
        }
    }

    private static int paeth(int left, int above, int upperLeft) {
        int p = left + above - upperLeft;
        int a = Math.abs(p - left), b = Math.abs(p - above), c = Math.abs(p - upperLeft);
        return a <= b && a <= c ? left : b <= c ? above : upperLeft;
    }

    private interface Action { void run() throws Exception; }
    private static void expectException(Action action) throws Exception {
        try { action.run(); } catch (IllegalArgumentException | IOException expected) { return; }
        throw new AssertionError("exception expected");
    }
    private static void check(boolean yes, String what) { if (!yes) throw new AssertionError(what); }
}
