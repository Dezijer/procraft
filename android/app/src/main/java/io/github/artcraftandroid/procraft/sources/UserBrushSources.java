// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original downstream file; see LICENSE-FORK.md for the scope of this notice.
// Copyright (c) 2026 the Dezijer fork contributors.
package io.github.artcraftandroid.procraft.sources;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.*;
import java.util.zip.CRC32;
import java.util.zip.DeflaterOutputStream;

/** App-private copies: a brush may be deleted and its GrainStore entries collected independently. */
public final class UserBrushSources {
    private final File root;
    public UserBrushSources(File root) { this.root = root; }
    public static final class Entry {
        public final String id, name;
        public final int side;
        private Entry(String id, String name, int side) { this.id = id; this.name = name; this.side = side; }
    }

    private File dir(boolean grain) { return new File(root, grain ? "grains" : "shapes"); }
    private static int side(int size) {
        switch (size) {
            case 256*256: return 256;
            case 512*512: return 512;
            case 1024*1024: return 1024;
            default: throw new IllegalArgumentException("Unsupported brush source dimensions");
        }
    }
    private static String id(byte[] bytes) {
        byte[] digest;
        try { digest = MessageDigest.getInstance("SHA-256").digest(bytes); }
        catch (NoSuchAlgorithmException e) { throw new AssertionError(e); }
        StringBuilder hex = new StringBuilder();
        for (byte b : digest) hex.append(Character.forDigit((b & 255) >> 4,16)).append(Character.forDigit(b & 15,16));
        return hex.toString();
    }
    /** Header lengths and dimensions are bounded before allocating. Versions use a new folder. */
    private static Entry header(DataInputStream in, File f) throws IOException {
        int side = in.readUnsignedShort(), n = in.readUnsignedShort();
        if ((side != 256 && side != 512 && side != 1024) || n < 1 || n > 1024 || f.length() != 4L + n + side*side)
            throw new IOException("Invalid brush source header");
        byte[] name = new byte[n];
        in.readFully(name);
        return new Entry(f.getName().substring(0,64), new String(name,StandardCharsets.UTF_8),side);
    }
    public List<Entry> list(boolean grain) throws IOException {
        File directory = dir(grain);
        if (!directory.exists()) return Collections.emptyList();
        File[] files = directory.listFiles((d, n) -> n.matches("[0-9a-f]{64}\\.mask"));
        if (files == null) throw new IOException("Cannot read brush source library");
        List<Entry> out = new ArrayList<>();
        for (File f : files) try (DataInputStream in = new DataInputStream(new BufferedInputStream(new FileInputStream(f)))) {
            out.add(header(in,f));
        } catch (IOException ignored) { /* A missing or damaged entry doesn't hide the rest. */ }
        out.sort(Comparator.comparing((Entry e) -> e.name,String.CASE_INSENSITIVE_ORDER).thenComparing(e -> e.id));
        return out;
    }
    public byte[] read(boolean grain, Entry entry) throws IOException {
        File f = new File(dir(grain), entry.id + ".mask");
        try (DataInputStream in = new DataInputStream(new BufferedInputStream(new FileInputStream(f)))) {
            Entry actual = header(in,f);
            byte[] pixels = new byte[actual.side * actual.side];
            in.readFully(pixels);
            if (!actual.id.equals(id(pixels))) throw new IOException("Damaged brush source");
            return pixels;
        }
    }
    public Entry save(boolean grain, String label, byte[] pixels) throws IOException {
        int n = side(pixels.length);
        String name = label.replaceAll("[\\p{Cntrl}]", " ").trim();
        if (name.codePointCount(0,name.length()) > 96) name = name.substring(0,name.offsetByCodePoints(0,96));
        if (name.isEmpty()) throw new IllegalArgumentException("Empty source name");
        byte[] title = name.getBytes(StandardCharsets.UTF_8);
        String key = id(pixels);
        File directory = dir(grain), f = new File(directory,key + ".mask");
        synchronized (UserBrushSources.class) {
            Files.createDirectories(directory.toPath());
            if (f.isFile()) {
                try (DataInputStream in = new DataInputStream(new BufferedInputStream(new FileInputStream(f)))) {
                    Entry existing = header(in,f);
                    read(grain, existing); // never report a damaged previous save as successful
                    return existing;
                } catch (IOException damaged) { /* replace atomically below */ }
            }
            File temp = File.createTempFile(".source-", ".tmp", directory);
            try {
                try (DataOutputStream out = new DataOutputStream(new BufferedOutputStream(new FileOutputStream(temp)))) {
                    out.writeShort(n); out.writeShort(title.length); out.write(title); out.write(pixels);
                }
                Files.move(temp.toPath(), f.toPath(), StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING);
            } finally { temp.delete(); }
            return new Entry(key,name,n);
        }
    }
    public static String safeFilename(String label) {
        String clean = label.replaceAll("[^\\p{L}\\p{N} _-]+", "_").trim();
        if (clean.length() > 48) clean = clean.substring(0,clean.offsetByCodePoints(0,Math.min(48,clean.codePointCount(0,clean.length()))));
        return clean.isEmpty() ? "Brush" : clean;
    }

    /** A lossless, opaque greyscale mask, white = paint. No view scaling, compositing or colour conversion. */
    public static void writePng(byte[] pixels, OutputStream stream) throws IOException {
        int n = side(pixels.length);
        DataOutputStream out = new DataOutputStream(stream);
        out.writeLong(0x89504e470d0a1a0aL);
        ByteArrayOutputStream header = new ByteArrayOutputStream(13);
        DataOutputStream h = new DataOutputStream(header);
        h.writeInt(n); h.writeInt(n); h.write(new byte[]{8,2,0,0,0});
        chunk(out,"IHDR",header.toByteArray());
        // Explicit sRGB triples: some readers interpret a one-channel PNG as a linear-gray
        // profile and gamma-convert its mask values when returning RGB for re-import.
        chunk(out,"sRGB",new byte[]{0});
        ByteArrayOutputStream encoded = new ByteArrayOutputStream();
        try (DeflaterOutputStream z = new DeflaterOutputStream(encoded)) {
            byte[] row = new byte[1 + n*3]; // zero filter + RGB triples
            for (int y=0; y<n; y++) {
                for (int x=0; x<n; x++) {
                    byte v = pixels[y*n+x];
                    row[1+x*3] = row[2+x*3] = row[3+x*3] = v;
                }
                z.write(row);
            }
        }
        chunk(out,"IDAT",encoded.toByteArray()); chunk(out,"IEND",new byte[0]);
    }
    private static void chunk(DataOutputStream out, String type, byte[] bytes) throws IOException {
        byte[] tag = type.getBytes(StandardCharsets.US_ASCII);
        CRC32 crc = new CRC32(); crc.update(tag); crc.update(bytes);
        out.writeInt(bytes.length); out.write(tag); out.write(bytes); out.writeInt((int)crc.getValue());
    }
}
