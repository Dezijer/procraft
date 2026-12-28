# Inert brush archive metadata

Imported brushes are normally normalized into the native brush settings. Older exports rebuilt
only the keys recognized by ProCraft, dropping even a numeric field from a newer version of
another app that was otherwise harmless. A synthetic fixture with an unknown scalar 0.731
reproduced the loss through the real brush archive reader and writer.

The bounded metadata field retains eligible root fields independently of recognized controls,
texture images, rendering, and plugins. When sharing a brush, a set, or a library, it appends only
metadata not owned by the current schema. Editing a known control takes effect in the ordinary
writer; legacy aliases are reserved even when they would not be emitted. Metadata is serialized
in an optional app-private library JSON field, including for dual components and reset points.
Older library JSON lacking this field still opens with empty metadata. Painting snapshots omit it.

## Supported values and boundaries

- Null, Boolean, signed integer, finite real/date and short Unicode strings.
- Bounded inline arrays and dictionaries with ordinary string keys.
- References to supported plain values, and exact standard Foundation NSArray/NSMutableArray and
  NSDictionary/NSMutableDictionary collection records with supported descendants and string keys.
  New object identifiers are assigned when exporting; original object indices are not copied.
- At most 64 unknown root fields per brush, 1024 examined root fields, 1024 retained nodes, 16 KiB
  data budget, depth 12, 128 elements per collection, 1024 bytes per string, 128 bytes per key;
  serialized storage text is bounded to 128 KiB and revalidated on loading. Invalid/unsupported
  fields are omitted independently without disabling regular import.
- No binary blobs, arbitrary class records, custom archived objects, arbitrary UID chains or
  original object tables, external-resource retrieval, asset redistribution, executable content,
  or new interpretation of unknown controls. Unknown ZIP members are not copied. Metadata words
  are not plugin instructions. This is value-level metadata round-tripping, **not** preservation
  of a complete unknown NSKeyedArchiver graph or proof of compatibility with future controls.

Known fields remain handled by the existing file format. Inert data may still describe a feature
that ProCraft does not render, or a texture resource not actually available; this feature makes
no claims about the original application's interpretation. Verification uses only own synthetic
brush fixtures, not proprietary brush assets.

## Checks

The engine fixtures exercise real brush serialization and reading; scalar/date/text, inline arrays
and dictionaries, Foundation collections, known control edits, legacy aliases, dual components,
brush sets and brush libraries. They include deliberately unsupported synthetic binary/custom
objects and oversized values, and ensure separate stored metadata is revalidated. A native
CanvasSession import/edit/library JSON reopen/export test covers the application integration
when the full core suite can run. Android and original Procreate visual parity require separate
device tests.

Verification on baseline 54b757e3d7f393b4a9be4e2e970b21e5fc5559c1:
the original scalar regression demonstrably failed on 126d635 (None vs Some(0.731)) and passes after
the fix. All 667 default engine tests passed, 15 pre-existing/manual tests ignored, zero failed;
the explicit compatibility audit also passed 3/3 including its manual diagnostic. The new
metadata suite is 4/4. All 204 own legacy brushes have empty opaque metadata, so their old
library files do not gain unnecessary settings. The updated source composes with the new
full-pressure roundness implementation.

The full native core/Android pipeline is not a verified test result. The core integration check
with the shared offline cache stopped at the missing addr2line 0.26.1 dependency; the application
persistence test is prepared for that build. No actual original-Procreate version or phone was
used to make a blanket import/rendering-compatibility claim.
