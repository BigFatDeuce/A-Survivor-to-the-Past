// Contours de l'ecran, de chaque cote d'une image de jeu plus etroite que lui.
// `fs` : illustration, la texture porte les deux panneaux cote a cote, leur bord interieur au milieu.
// `fs_crt` : paysage anime (`scenery.rs`), peint pour tout l'ecran, vu sur un televiseur cathodique.
// `edges` : bord interieur de la partie a montrer en 16:9, depuis le bord exterieur de chaque panneau (gauche, droite).
struct Bezel { region: vec4<f32>, edges: vec2<f32>, sw: f32, sh: f32 };
@group(0) @binding(0) var art: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var<uniform> b: Bezel;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn linear(c: vec3<f32>) -> vec3<f32> {
    return pow(c / 255.0, vec3<f32>(2.2));
}

// Cadre de l'image de jeu, a `x` de son bord (unites : 1080 de haut) : ombre portee, puis filet sombre, or clair, or, filet sombre.
fn frame(c0: vec3<f32>, x: f32) -> vec4<f32> {
    // l'ombre adoucit le passage du jeu au contour
    var c = c0 * pow(1.0 - 0.72 * exp(-max(x - 14.0, 0.0) / 38.0), 2.2);
    if (x < 3.0) {
        c = linear(vec3<f32>(8.0, 6.0, 10.0));
    } else if (x < 6.0) {
        c = linear(vec3<f32>(240.0, 206.0, 110.0));
    } else if (x < 10.0) {
        c = linear(vec3<f32>(172.0, 118.0, 44.0));
    } else if (x < 14.0) {
        c = linear(vec3<f32>(18.0, 12.0, 14.0));
    }
    return vec4<f32>(c, 1.0);
}

@fragment
fn fs(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
    let p = fc.xy - b.region.xy;
    let left = p.x < b.region.z * 0.5;
    // unites de l'illustration : 1080 de haut ; x = distance au bord de l'image de jeu
    let k = 1080.0 / b.region.w;
    let x = select(p.x - b.region.z, -p.x, left) * k;
    let bar = b.region.x * k;
    let px = vec2<f32>(textureDimensions(art, 0));
    let dim = px * 1080.0 / px.y;
    let w = dim.x * 0.5;
    // la bande montre l'illustration jusqu'a `edges` (un peu moins si elle est plus etroite qu'en 16:9, 240) ; plus large, elle en
    // decouvre davantage vers l'interieur ; plus large que le panneau, l'illustration grandit : jamais de bande noire
    let e = select(b.edges.y, b.edges.x, left) - max(0.0, 240.0 - bar) * 0.5;
    let z = max(1.0, bar / w);
    let d = clamp((bar - x) / z + max(0.0, e - bar), 0.5, w - 0.5);
    let u = select(dim.x - d, d, left) / dim.x;
    let v = 0.5 + (p.y / b.region.w - 0.5) / z;
    return frame(textureSampleLevel(art, smp, vec2<f32>(u, v), 0.0).rgb, x);
}

fn dot_at(p: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(art, smp, p / vec2<f32>(b.sw, b.sh), 0.0).rgb;
}

@fragment
fn fs_crt(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
    let p = fc.xy;
    let q = p.x - b.region.x;
    let x = select(q - b.region.z, -q, q < b.region.z * 0.5) * 1080.0 / b.sh;
    // un point du paysage = S pixels d'ecran ; flou horizontal du faisceau, halo des zones claires
    let S = b.sh / 360.0;
    let o = vec2<f32>(S * 0.55, 0.0);
    var c = dot_at(p) * 0.5 + dot_at(p - o) * 0.25 + dot_at(p + o) * 0.25;
    let g = vec2<f32>(S * 2.2, 0.0);
    let glow = (dot_at(p - g) + dot_at(p + g) + dot_at(p - g.yx) + dot_at(p + g.yx)) * 0.25;
    c = c + max(glow - vec3<f32>(0.3), vec3<f32>(0.0)) * 0.3;
    // lignes de balayage, plus fines la ou l'image est claire ; masque rouge, vert, bleu
    let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let dark = mix(0.55, 0.3, clamp(l * 1.5, 0.0, 1.0)) * clamp((S - 1.0) * 0.5, 0.0, 1.0);
    c = c * mix(1.0 - dark, 1.0, 0.5 + 0.5 * cos(6.2831853 * (fract(p.y / S) - 0.5)));
    if (S >= 2.9) {
        let m = i32(fc.x) % 3;
        c = c * select(vec3<f32>(0.8), vec3<f32>(1.0), vec3<bool>(m == 0, m == 1, m == 2));
    }
    // bords de l'ecran plus sombres, et l'ensemble en retrait derriere le jeu
    let uv = p / vec2<f32>(b.sw, b.sh) * 2.0 - 1.0;
    c = c * (1.0 - 0.3 * uv.y * uv.y * uv.y * uv.y - 0.25 * pow(abs(uv.x), 12.0)) * 0.92;
    return frame(c, x);
}
