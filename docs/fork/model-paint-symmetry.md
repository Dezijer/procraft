# Mirror painting on a 3D model

Open a textured 3D model and open **Actions → 3D**. Turn on **Mirror paint and eraser (model X)**. The default is off. Draw with a regular paint brush or the eraser: the same stroke is projected onto the other side of the model. One Undo removes both marks.

The reflection plane runs through the centre of the imported model's bounding box, perpendicular to the model's X axis. Turning or panning the camera does not move this plane. The UVs do not need to be mirrored. Each side is projected from its own viewpoint: surfaces behind another mesh are not painted unless **Paint through mesh** is enabled. Only the active texture set and editable, selected meshes can receive paint. The shape of an asymmetric mesh can make the second mark land differently or not at all.

This is a brush projection mode, not a reflection of the entire texture. It does not mirror a pasted image, a selection, a stroke in the flat UV view, or a brush that samples and changes existing paint (such as smudge or wet mixing). There are no Y, Z, radial, or adjustable-plane modes. ProCraft's own saved model artwork remembers the switch; other model interchange formats do not store this tool preference.

The original fork-specific reflected-camera and dual-footprint logic, its additional visibility cache and controls, and its symmetry-specific test fixture are designated **LicenseRef-Dezijer-Fork-Only** (see [LICENSE-FORK.md](../../LICENSE-FORK.md)). This designation does not extend to inherited projection, drawing, localization, or UI code, or to the idea of mirror painting.
