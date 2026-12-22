// All colour math is gamma-encoded, matching egui's own painting.
struct Camera {
 view: vec4<f32>, // centre longitude, centre Miller y, pixels per degree, pixels per point
 field: vec4<f32>, // top, span, natural terrain amount, flags (1 sRGB target, 2 field ready)
 extra: vec4<f32>, // vignette strength, clip units per pixel (x, y)
}
struct Style { fill: vec4<f32>, edge: vec4<f32>, stripe: vec4<f32>, traits: vec4<f32> }
struct Styles { values: array<Style,512> }
@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<uniform> styles: Styles;
@group(0) @binding(2) var distances: texture_2d<f32>;
@group(0) @binding(3) var ground: texture_2d<f32>;
@group(0) @binding(4) var wrapping: sampler;
@group(1) @binding(0) var surface: texture_2d<f32>;
@group(1) @binding(1) var clamping: sampler;
struct Tile { window: vec4<f32> } // west, north, width, height
@group(1) @binding(2) var<uniform> tile: Tile;

const WATER = 511u;
const COAST = 65535u;

struct Fill {
 @builtin(position) position: vec4<f32>,
 @location(0) map: vec2<f32>,
 @location(1) ndc: vec2<f32>,
 @location(2) @interpolate(flat) country: u32,
}
@vertex fn vs(@location(0) position: vec2<f32>, @location(1) country: u32, @builtin(instance_index) copy: u32) -> Fill {
 var o: Fill;
 let m = position + vec2<f32>((f32(copy) - 1.0) * 360.0, 0.0);
 o.ndc = (m - camera.view.xy) * camera.view.z * camera.extra.yz;
 o.position = vec4<f32>(o.ndc, 0.0, 1.0);
 o.map = position;
 o.country = country;
 return o;
}
fn luma(c: vec3<f32>) -> f32 { return dot(c, vec3<f32>(0.30, 0.59, 0.11)); }
fn latitude(y: f32) -> f32 {
 return degrees(2.5 * (atan(exp(0.8 * radians(y))) - 0.7853981634));
}
fn field_at(m: vec2<f32>) -> vec2<f32> {
 return textureSampleLevel(distances, wrapping, vec2<f32>((m.x + 180.0) / 360.0, (camera.field.x - m.y) / camera.field.y), 0.0).xy;
}
fn present(color: vec3<f32>, ndc: vec2<f32>, alpha: f32) -> vec4<f32> {
 let r = length(ndc * vec2<f32>(0.80, 0.74));
 var c = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * (1.0 - camera.extra.x * smoothstep(0.45, 1.12, r));
 if (u32(camera.field.w) & 1u) == 1u {
  c = select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
 }
 return vec4<f32>(c * alpha, alpha);
}
fn ring(px: f32, at: f32, width: f32) -> f32 {
 return 1.0 - smoothstep(width * 0.5, width * 0.5 + 0.9, abs(px - at));
}

@fragment fn fs(v: Fill) -> @location(0) vec4<f32> {
 let scale = camera.view.z;
 let ppp = camera.view.w;
 let ready = (u32(camera.field.w) & 2u) == 2u;
 let lat = latitude(v.map.y);
 let q = vec2<f32>((v.map.x - tile.window.x) / tile.window.z, (tile.window.y - lat) / tile.window.w);
 let tex = textureSample(surface, clamping, (q * 512.0 + 1.0) / 514.0).rgb;
 let low = textureSample(ground, wrapping, vec2<f32>((v.map.x + 180.0) / 360.0, (90.0 - lat) / 180.0));
 let d = field_at(v.map);
 let light = field_at(v.map + vec2<f32>(-2.2, 2.2) * ppp / scale);
 let stripes = (v.map.x + v.map.y) * scale / (11.0 * ppp);
 let style = styles.values[min(v.country, 511u)];
 if v.country == WATER {
  // Ink-blue water; the sea bed survives as a faint relief.
  let depth = luma(tex);
  let relief = depth - low.a;
  var c = mix(vec3<f32>(0.060, 0.112, 0.168), vec3<f32>(0.112, 0.200, 0.268), smoothstep(0.16, 0.46, depth));
  c += vec3<f32>(0.75, 0.95, 1.05) * clamp(relief, -0.16, 0.16) * 0.42;
  if ready && d.y <= 0.0 {
   let shore = -d.y * scale / ppp;
   let near = smoothstep(5.0, 18.0, scale / ppp);
   let shelf = exp(-shore / clamp(1.5 * scale / ppp, 9.0, 64.0));
   c = mix(c, vec3<f32>(0.205, 0.345, 0.405), shelf * mix(0.38, 0.60, near));
   // Engraver's waterlines: evenly inked at the shore, dissolving offshore.
   var lines = 0.0;
   lines += ring(shore, 4.0, 0.7) * 0.30;
   lines += ring(shore, 9.0, 0.6) * 0.20;
   lines += ring(shore, 15.5, 0.5) * 0.13;
   lines += ring(shore, 23.5, 0.4) * 0.07;
   c = mix(c, vec3<f32>(0.50, 0.66, 0.70), lines * mix(0.35, 0.85, near));
   // Land lit from the north-west casts a short shadow on the water.
   c *= 1.0 - 0.50 * smoothstep(-0.6, 1.6, light.y * scale / ppp);
  }
  let grid = abs(fract(vec2<f32>(v.map.x, lat) / 15.0 + 0.5) - 0.5) * 15.0 * scale / ppp;
  c += vec3<f32>(0.028, 0.036, 0.038) * (1.0 - smoothstep(0.3, 1.1, min(grid.x, grid.y)));
  return present(c, v.ndc, 1.0);
 }
 var coast = 1000.0;
 var border = 1000.0;
 if ready {
  border = d.x * scale / ppp;
  coast = max(d.y, 0.0) * scale / ppp;
 }
 // Shoreline texels of the image already hold sea; lean on the land average there.
 let texel = tile.window.z / 512.0 * scale / ppp;
 let inland = smoothstep(0.4, 2.2, coast / max(texel, 0.75));
 let soil = mix(low.rgb, tex, inland);
 let relief = clamp((luma(tex) - luma(low.rgb)) * inland, -0.32, 0.32);
 let grey = vec3<f32>(luma(soil));
 var natural = mix(grey, soil, 0.80) * vec3<f32>(1.00, 0.97, 0.90) * 0.94 + 0.015;
 // Terrain mode keeps more of the land cover, printed a little darker.
 let printed = clamp((mix(grey, soil, 1.12) - 0.5) * 1.10 + 0.43, vec3<f32>(0.0), vec3<f32>(1.0)) * vec3<f32>(1.0, 0.97, 0.89);
 natural = mix(natural, printed + relief * 0.35, camera.field.z);

 var paint = style.fill.rgb;
 let band = smoothstep(0.0, 0.10, abs(fract(stripes) - 0.5) - 0.25 + 0.05);
 paint = mix(paint, style.stripe.rgb, band * style.stripe.a);
 // Paradox-style inward glow: saturated at the frontier, calm in the interior.
 let reach = clamp(1.05 * scale / ppp, 7.0, 44.0);
 let frontier = max(exp(-border / reach), 0.40 * exp(-coast / (reach * 0.6)));
 let parchment = mix(vec3<f32>(0.70, 0.66, 0.57), natural * 1.12, 0.45);
 let muted = mix(vec3<f32>(luma(paint)), paint, 0.82);
 let calm = mix(muted, parchment, 0.40);
 let deep = mix(vec3<f32>(luma(paint)), paint, 1.18) * 0.74;
 var political = mix(calm, deep, frontier);
 political *= 1.0 + relief * 1.55;
 var c = mix(natural, political, style.fill.a * mix(1.0, 0.45 + 0.75 * frontier, camera.field.z));
 // Bevel: a lit north-west shore and a shaded south-east one.
 if ready {
  c += vec3<f32>(0.10, 0.095, 0.07) * (1.0 - smoothstep(0.0, 1.4, light.y * scale / ppp + 0.9)) ;
 }
 let rim = exp(-min(border, coast) / clamp(0.24 * scale / ppp, 2.4, 8.0));
 c = mix(c, style.edge.rgb, clamp(style.edge.a * rim, 0.0, 1.0));
 c *= 1.0 + style.traits.z;
 return present(c, v.ndc, 1.0);
}

struct Stroke {
 @builtin(position) position: vec4<f32>,
 @location(0) side: f32,
 @location(1) ndc: vec2<f32>,
 @location(2) @interpolate(flat) half: f32,
 @location(3) @interpolate(flat) ink: vec4<f32>,
}
fn normal(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
 let d = b - a;
 let l = length(d);
 if l < 1e-5 { return vec2<f32>(0.0); }
 return vec2<f32>(-d.y, d.x) / l;
}
fn stroke(a0: vec2<f32>, b0: vec2<f32>, p0: vec2<f32>, n0: vec2<f32>, ids: u32, index: u32, hot: bool) -> Stroke {
 var o: Stroke;
 o.position = vec4<f32>(2.0, 2.0, 0.0, 1.0);
 let scale = camera.view.z;
 let ppp = camera.view.w;
 let left = ids & 0xffffu;
 let right = ids >> 16u;
 let one = styles.values[min(left, 511u)];
 var width = 0.0;
 var ink = vec4<f32>(0.0);
 var priority = one.traits.y;
 var glow = one.edge;
 var same = false;
 if right != COAST {
  let two = styles.values[min(right, 511u)];
  same = one.traits.x == two.traits.x;
  if two.traits.y > priority { priority = two.traits.y; glow = two.edge; }
 }
 let near = clamp((scale / ppp - 5.0) / 25.0, 0.0, 1.0);
 if hot {
  if priority < 0.5 || same || left == WATER { return o; }
  width = mix(1.5, 2.6, near);
  ink = vec4<f32>(glow.rgb, 0.95);
  if right != COAST && priority < 1.5 { ink.a = 0.8; }
 } else if left == WATER {
  width = 0.9; ink = vec4<f32>(0.05, 0.09, 0.12, mix(0.35, 0.7, near));
 } else if right == COAST {
  width = mix(0.9, 1.7, near); ink = vec4<f32>(0.030, 0.045, 0.062, mix(0.72, 0.95, near));
 } else if same {
  width = 0.7; ink = vec4<f32>(0.05, 0.05, 0.05, 0.16);
 } else {
  width = mix(0.9, 1.9, near); ink = vec4<f32>(0.075, 0.060, 0.050, mix(0.62, 0.88, near));
 }
 // Each segment picks its nearest world copy.
 let shift = vec2<f32>(round((camera.view.x - a0.x) / 360.0) * 360.0, 0.0);
 let a = (a0 + shift - camera.view.xy) * scale;
 let b = (b0 + shift - camera.view.xy) * scale;
 let n = normal(a, b);
 var end = b;
 var joint = normal(b, (n0 + shift - camera.view.xy) * scale);
 if index == 0u || index == 1u || index == 3u {
  end = a;
  joint = normal((p0 + shift - camera.view.xy) * scale, a);
 }
 var side = 1.0;
 if index == 0u || index == 2u || index == 5u { side = -1.0; }
 var miter = n + joint;
 let l = length(miter);
 if l > 0.7 { miter = miter / l; miter = miter / max(dot(miter, n), 0.6); } else { miter = n; }
 let half = (width * 0.5 + 0.8) * ppp;
 let p = end + miter * half * side;
 o.ndc = p * camera.extra.yz;
 o.position = vec4<f32>(o.ndc, 0.0, 1.0);
 o.side = side * half;
 o.half = width * 0.5 * ppp;
 o.ink = ink;
 return o;
}
@vertex fn vs_line(@location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) p: vec2<f32>, @location(3) n: vec2<f32>, @location(4) ids: u32, @builtin(vertex_index) index: u32) -> Stroke {
 return stroke(a, b, p, n, ids, index, false);
}
@vertex fn vs_hot(@location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) p: vec2<f32>, @location(3) n: vec2<f32>, @location(4) ids: u32, @builtin(vertex_index) index: u32) -> Stroke {
 return stroke(a, b, p, n, ids, index, true);
}
@fragment fn fs_line(v: Stroke) -> @location(0) vec4<f32> {
 let cover = 1.0 - smoothstep(v.half - 0.5, v.half + 0.6, abs(v.side));
 return present(v.ink.rgb, v.ndc, v.ink.a * cover);
}
