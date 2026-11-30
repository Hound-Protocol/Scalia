// NE-01d: the screen overlay (panels and 8x8 text). Vertices in screen pixels, top-left origin; u < 0 is solid.
struct U { size: vec2f, pad: vec2f };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var glyphs: texture_2d<f32>;
@group(0) @binding(2) var pick: sampler;
struct VO { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) col: vec4f };
@vertex fn vs(@location(0) p: vec2f, @location(1) uv: vec2f, @location(2) col: vec4f) -> VO {
  var o: VO;
  o.pos = vec4f(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.uv = uv; o.col = col; return o;
}
@fragment fn fs(i: VO) -> @location(0) vec4f {
  var a = i.col.a;
  if (i.uv.x >= 0.0) { a = a * textureSampleLevel(glyphs, pick, i.uv, 0.0).r; }
  if (a <= 0.0) { discard; }
  return vec4f(i.col.rgb, a);
}
