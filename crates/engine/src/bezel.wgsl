// Bordures du format 4:3 : une illustration de chaque cote de l'image de jeu, a la hauteur de celle-ci.
// La texture porte les deux panneaux cote a cote, leur bord interieur au milieu ; le cadre et son ombre sont dessines ici.
struct Bezel { region: vec4<f32>, half: f32, _a: f32, _b: f32, _c: f32 };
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

@fragment
fn fs(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
    let p = fc.xy - b.region.xy;
    let left = p.x < b.region.z * 0.5;
    // unites de l'illustration : 1080 de haut ; x = distance au bord de l'image de jeu
    let k = 1080.0 / b.region.w;
    let x = select(p.x - b.region.z, -p.x, left) * k;
    // bandes plus etroites qu'en 16:9 (240) : le milieu de l'illustration plutot que son bord interieur
    let shift = max(0.0, 240.0 - b.region.x * k) * 0.5;
    let d = (x + shift) / (1080.0 * b.half);
    let u = 0.5 + select(d, -d, left) * 0.5;
    var c = textureSampleLevel(art, smp, vec2<f32>(u, p.y / b.region.w), 0.0).rgb;
    // ombre portee du cadre : le passage du jeu a l'illustration reste doux
    c = c * pow(1.0 - 0.72 * exp(-max(x - 14.0, 0.0) / 38.0), 2.2);
    c = select(c, vec3<f32>(0.0), d >= 1.0);
    // cadre : filet sombre, or clair, or, filet sombre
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
