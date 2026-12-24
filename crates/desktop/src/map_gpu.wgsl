// All colour math is gamma-encoded, matching egui's own painting.
struct Camera {
 view: vec4<f32>, // centre longitude, centre Miller y, pixels per degree, pixels per point
 field: vec4<f32>, // top, span, natural terrain amount, flags (1 sRGB target, 2 field ready)
 extra: vec4<f32>, // vignette strength, clip units per pixel (x, y)
 life: vec4<f32>, // seconds within the ambient period, that period, fine detail (0 or 1)
}
struct Style { fill: vec4<f32>, edge: vec4<f32>, stripe: vec4<f32>, traits: vec4<f32> }
struct Styles { values: array<Style,512> }
@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<uniform> styles: Styles;
@group(0) @binding(2) var distances: texture_2d<f32>;
@group(0) @binding(3) var ground: texture_2d<f32>;
@group(0) @binding(4) var wrapping: sampler;
@group(0) @binding(5) var swell: texture_2d<f32>; // height, slope east, slope north
@group(0) @binding(6) var repeating: sampler;
@group(1) @binding(0) var surface: texture_2d<f32>;
@group(1) @binding(1) var clamping: sampler;
struct Tile { window: vec4<f32> } // west, north, width, height
@group(1) @binding(2) var<uniform> tile: Tile;

const SEA = 510u; // open water below everything
const WATER = 511u; // lakes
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

// Two scales of swell drift apart. Each tile keeps a steady size on screen at any zoom,
// and whole tiles span the globe, so nothing jumps at the date line.
fn swell_at(m: vec2<f32>, n: f32) -> vec3<f32> {
 // The drift belongs to the octave, so zooming hands one over to the next unseen.
 let way = select(vec2<f32>(9.0, 5.0), vec2<f32>(-11.0, 7.0), fract(n * 0.5) > 0.25);
 return textureSampleLevel(swell, repeating, m / 360.0 * exp2(n) + way * camera.life.x / camera.life.y, 0.0).xyz;
}
fn waves(m: vec2<f32>, zoom: f32) -> vec3<f32> {
 let octave = log2(max(zoom * 360.0 / 420.0, 1.0));
 let n = floor(octave);
 let t = fract(octave);
 return swell_at(m, n) * (1.0 - t) + swell_at(m, n + 1.0) + swell_at(m, n + 2.0) * t - 1.0;
}
@fragment fn fs(v: Fill) -> @location(0) vec4<f32> {
 let scale = camera.view.z;
 let ppp = camera.view.w;
 let ready = (u32(camera.field.w) & 2u) == 2u;
 let zoom = scale / ppp;
 let detail = camera.life.z;
 let d = field_at(v.map);
 // Land is painted over the sea; do no work where it certainly will be.
 if ready && v.country == SEA && d.y > max(0.35, 6.0 / zoom) { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
 let lat = latitude(v.map.y);
 let q = vec2<f32>((v.map.x - tile.window.x) / tile.window.z, (tile.window.y - lat) / tile.window.w);
 let uv = (q * 512.0 + 1.0) / 514.0;
 let level = log2(512.0 / (tile.window.z * scale));
 let tex = textureSampleLevel(surface, clamping, uv, level - 0.35 * detail).rgb;
 let low = textureSampleLevel(ground, wrapping, vec2<f32>((v.map.x + 180.0) / 360.0, (90.0 - lat) / 180.0), 0.0);
 let light = field_at(v.map + vec2<f32>(-2.2, 2.2) / zoom);
 if v.country == WATER || v.country == SEA {
  // Night-blue water, lighter over the shelf; the sea bed survives as faint relief.
  let depth = luma(tex);
  let relief = depth - low.a;
  var c = mix(vec3<f32>(0.045, 0.078, 0.125), vec3<f32>(0.082, 0.140, 0.205), smoothstep(0.16, 0.46, depth));
  c += vec3<f32>(0.75, 0.95, 1.05) * clamp(relief, -0.16, 0.16) * 0.34;
  // Lakes are shallow: a clearer blue than the deep sea.
  if v.country == WATER { c = mix(c, vec3<f32>(0.090, 0.185, 0.265), 0.75); }
  var sea = vec3<f32>(0.0);
  if detail > 0.5 && v.country == SEA {
   sea = waves(v.map, zoom);
   // Long swell under a low north-west light, with rare glints on its crests.
   let lit = dot(sea.yz, vec2<f32>(-0.7, 0.7));
   c *= 1.0 + 0.34 * lit;
   c += vec3<f32>(0.20, 0.30, 0.36) * smoothstep(0.42, 0.95, lit) * 0.30;
  }
  if ready && d.y <= 0.0 {
   let shore = -d.y * scale / ppp;
   let near = smoothstep(5.0, 18.0, scale / ppp);
   let shelf = exp(-shore / clamp(1.5 * scale / ppp, 9.0, 64.0));
   c = mix(c, vec3<f32>(0.130, 0.300, 0.420), shelf * mix(0.42, 0.66, near));
   // Shallows catch the light right at the shore.
   c += vec3<f32>(0.10, 0.22, 0.28) * exp(-shore / mix(2.2, 5.0, near)) * mix(0.35, 0.75, near);
   if detail > 0.5 {
    // Faint surf lines roll in and dissolve before the open sea.
    let phase = shore * 0.62 + sea.x * 2.6 + camera.life.x / camera.life.y * 6.2831853 * 170.0;
    c += vec3<f32>(0.16, 0.22, 0.24) * smoothstep(0.55, 1.0, sin(phase)) * exp(-shore / 11.0) * near * 0.55;
   }
   // Land lit from the north-west casts a short shadow on the water.
   c *= 1.0 - 0.50 * smoothstep(-0.6, 1.6, light.y * scale / ppp);
  }
  return present(c, v.ndc, 1.0);
 }
 let stripes = (v.map.x + v.map.y) * scale / (11.0 * ppp);
 let style = styles.values[min(v.country, 511u)];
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
 var relief = clamp((luma(tex) - luma(low.rgb)) * inland, -0.32, 0.32);
 if detail > 0.5 {
  // Ridges against their surroundings, so mountains stay crisp at every zoom.
  let soft = luma(textureSampleLevel(surface, clamping, uv, level + 2.6).rgb);
  relief = clamp(relief * 0.85 + (luma(tex) - soft) * inland * 0.95, -0.36, 0.36);
 }
 let grey = vec3<f32>(luma(soil));
 var natural = mix(grey, soil, 0.80) * vec3<f32>(0.97, 0.98, 0.98) * 0.92 + 0.015;
 // Terrain mode keeps more of the land cover, printed a little darker.
 let printed = clamp((mix(grey, soil, 1.12) - 0.5) * 1.10 + 0.43, vec3<f32>(0.0), vec3<f32>(1.0)) * vec3<f32>(0.98, 0.98, 0.95);
 natural = mix(natural, printed + relief * 0.35, camera.field.z);

 var paint = style.fill.rgb;
 let band = smoothstep(0.0, 0.10, abs(fract(stripes) - 0.5) - 0.25 + 0.05);
 paint = mix(paint, style.stripe.rgb, band * style.stripe.a);
 // Paradox-style inward glow: saturated at the frontier, calm in the interior.
 let reach = clamp(1.05 * scale / ppp, 7.0, 44.0);
 let frontier = max(exp(-border / reach), 0.40 * exp(-coast / (reach * 0.6)));
 let vivid = mix(vec3<f32>(luma(paint)), paint, 1.10);
 let calm = mix(vivid, natural * 1.05, mix(0.20, 0.34, smoothstep(18.0, 70.0, zoom))) * 0.86;
 let deep = mix(vec3<f32>(luma(paint)), paint, 1.32) * 0.62;
 var political = mix(calm, deep, frontier);
 // Warm slopes in the sun, cool ones in the shade.
 political *= 1.0 + relief * vec3<f32>(1.55, 1.42, 1.22);
 var c = mix(natural, political, style.fill.a * mix(1.0, 0.45 + 0.75 * frontier, camera.field.z));
 // Bevel: a lit north-west shore and a shaded south-east one.
 if ready {
  c += vec3<f32>(0.10, 0.095, 0.07) * (1.0 - smoothstep(0.0, 1.4, light.y * zoom + 0.9));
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
 // Not `half`: that is a Metal type, and the name reaches the Metal shader unchanged.
 @location(2) @interpolate(flat) reach: f32,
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
 var weight = one.traits.w;
 if right != COAST {
  let two = styles.values[min(right, 511u)];
  same = one.traits.x == two.traits.x;
  weight = max(weight, two.traits.w);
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
  width = mix(0.8, 1.3, near); ink = vec4<f32>(0.62, 0.78, 0.86, mix(0.30, 0.55, near));
 } else if same {
  width = 0.7; ink = vec4<f32>(0.05, 0.05, 0.05, 0.16);
 } else {
  // Borders of the powers carry more ink than those between small states.
  width = mix(0.9, 1.9, near) * mix(0.72, 1.18, weight);
  ink = vec4<f32>(0.030, 0.040, 0.060, mix(0.62, 0.86, near) * mix(0.82, 1.0, weight));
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
 o.reach = width * 0.5 * ppp;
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
 let cover = 1.0 - smoothstep(v.reach - 0.5, v.reach + 0.6, abs(v.side));
 return present(v.ink.rgb, v.ndc, v.ink.a * cover);
}
