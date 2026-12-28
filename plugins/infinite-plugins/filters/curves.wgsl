// Curves, as a filter layer: red, green and blue each through its own curve, then the lightness
// moved as the gamma curve moves it, and the alpha through its curve (rows 1, 2, 3, 0 and 4 of
// what the curves editor set).
// Original fork interpolation helper: LicenseRef-Dezijer-Fork-Only; see LICENSE-FORK.md.
// The table's 256 samples define a continuous curve. Interpolate only here: the
// released table() interface remains nearest-neighbour for all existing plugins.
// Otherwise the two rounding steps can change even pixels under identity curves.
fn fl_curve(row: i32, x: f32) -> f32 {
    let at = clamp(x, 0.0, 1.0) * 255.0;
    let lo = floor(at);
    let hi = min(lo + 1.0, 255.0);
    return mix(table(row, lo / 255.0).r, table(row, hi / 255.0).r, at - lo);
}

fn pixel(colour: vec4<f32>, at: vec2<f32>) -> vec4<f32> {
    var rgb = vec3<f32>(fl_curve(1, colour.r), fl_curve(2, colour.g), fl_curve(3, colour.b));
    let y = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    rgb = rgb + (fl_curve(0, y) - y);
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), fl_curve(4, colour.a));
}
