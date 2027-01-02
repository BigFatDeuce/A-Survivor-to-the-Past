// Filtres video : l'image du jeu (texture intermediaire) vers l'ecran.
// Les effets suivent la grille des pixels du jeu (`post.scale` pixels ecran par pixel du jeu).
struct Post { region: vec4<f32>, scale: f32, mode: u32, src: f32, hue: f32, tint: f32, _q0: f32, _q1: f32, _q2: f32 };
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var<uniform> post: Post;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn texel(p: vec2<f32>) -> vec3<f32> {
    let size = vec2<i32>(ceil(post.region.zw / post.src));
    let t = clamp(vec2<i32>(floor(p / post.src)), vec2<i32>(0), size - vec2<i32>(1));
    return textureLoad(scene, t, 0).rgb;
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// place dans une ligne du jeu : 0 au centre, 0,5 entre deux lignes ; a 2 pixels par ligne, un clair et un sombre
fn line_at(y: f32) -> f32 {
    return abs(fract(y / post.scale + select(0.0, 0.25, post.scale == 2.0)) - 0.5);
}

// faisceau d'un tube cathodique : une ligne s'epaissit avec sa lumiere, les blancs se rejoignent ; `thin`, `thick` : largeurs
fn beam(y: f32, c: vec3<f32>, thin: f32, thick: f32) -> vec3<f32> {
    // pas de lignes quand un pixel du jeu fait 1 pixel ecran (moirage)
    if (post.scale < 2.0) {
        return c;
    }
    let d = line_at(y);
    let w = mix(vec3<f32>(thin), vec3<f32>(thick), sqrt(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0))));
    let k = vec3<f32>(-0.5) / (w * w);
    // la ligne, et ce que sa voisine deborde
    return c * (exp(k * d * d) + exp(k * (1.0 - d) * (1.0 - d)));
}

// flou horizontal doux : `w`, l'ecart entre deux points, en pixels du jeu
fn soft(p: vec2<f32>, w: f32) -> vec3<f32> {
    let o = vec2<f32>(max(1.0, post.scale * w), 0.0);
    return texel(p) * 0.4 + (texel(p - o) + texel(p + o)) * 0.24 + (texel(p - o * 2.0) + texel(p + o * 2.0)) * 0.06;
}

// lumiere qui deborde des zones claires
fn halo(p: vec2<f32>, r: f32) -> vec3<f32> {
    let o = vec2<f32>(post.scale * r);
    let n = vec2<f32>(o.x, -o.y);
    let g = (texel(p - o) + texel(p + o) + texel(p - n) + texel(p + n)) * 0.25;
    return g * g;
}

// luminophores rouge, vert, bleu : colonnes d'un ou deux pixels de l'ecran selon sa finesse ; la lumiere moyenne ne change pas, sinon
// un petit ecran, qui n'en a pas la place, serait trop clair
fn phosphor(x: f32, dark: f32) -> vec3<f32> {
    if (post.scale < 3.0) {
        return vec3<f32>(1.0);
    }
    let m = i32(floor(x / select(1.0, 2.0, post.scale >= 6.0))) % 3;
    return select(vec3<f32>(dark), vec3<f32>(1.0), vec3<bool>(m == 0, m == 1, m == 2)) * (3.0 / (1.0 + 2.0 * dark));
}

// les memes, coupes en fentes decalees d'une colonne a l'autre (bornes d'arcade, televiseurs)
fn slots(c: vec2<f32>, dark: f32, gap: f32) -> vec3<f32> {
    if (post.scale < 3.0) {
        return vec3<f32>(1.0);
    }
    let q = vec2<i32>(floor(c / select(1.0, 2.0, post.scale >= 6.0)));
    let odd = (q.x / 3) & 1;
    return phosphor(c.x, dark) * select(1.0, gap, ((q.y + odd * 2) & 3) == 0) * (4.0 / (3.0 + gap));
}

// verre bombe : la place dans l'image (xy), et son bord arrondi (z : 0 hors du tube)
fn glass(p: vec2<f32>, bend: vec2<f32>) -> vec3<f32> {
    let size = post.region.zw;
    var uv = p / size * 2.0 - 1.0;
    uv = uv * (1.0 + bend * uv.yx * uv.yx);
    let q = (uv * 0.5 + 0.5) * size;
    // distance au bord d'un rectangle aux coins ronds
    let r = size.y * 0.035;
    let d = max(abs(q - size * 0.5) - size * 0.5 + r, vec2<f32>(0.0));
    return vec3<f32>(q, smoothstep(0.0, 1.5, r - length(d)));
}

// assombrissement vers les coins
fn corners(q: vec2<f32>, k: f32) -> f32 {
    let uv = q / post.region.zw * 2.0 - 1.0;
    return 1.0 - k * dot(uv, uv);
}

// un pixel d'ecran LCD : la moyenne de ce qu'il couvre, donc jamais deux couleurs dans la meme case
fn cell(p: vec2<f32>) -> vec3<f32> {
    let q = (floor(p / post.scale) + 0.5) * post.scale;
    let o = max(post.scale * 0.25, 0.25);
    return (texel(q + vec2<f32>(-o, -o)) + texel(q + vec2<f32>(o, -o)) + texel(q + vec2<f32>(-o, o)) + texel(q + vec2<f32>(o, o))) * 0.25;
}

// grille d'ecran LCD : lisere sombre au bord de chaque pixel du jeu
fn lcd_grid(p: vec2<f32>, dark: f32) -> f32 {
    if (post.scale < 2.0) {
        return 1.0;
    }
    let f = fract(p / post.scale) * post.scale;
    let w = select(1.0, 2.0, post.scale >= 8.0);
    let edge = f.x < w || f.y < w;
    let d = select(dark, mix(1.0, dark, 0.5), post.scale < 3.0);
    return select(1.0, d, edge);
}

// sous-pixels rouge, vert, bleu d'une case, a peine visibles
fn stripes(p: vec2<f32>, k: f32) -> vec3<f32> {
    if (post.scale < 3.0) {
        return vec3<f32>(1.0);
    }
    let m = i32(fract(p.x / post.scale) * 3.0);
    return select(vec3<f32>(1.0 - k), vec3<f32>(1.0 + k), vec3<bool>(m == 0, m == 1, m == 2));
}

// les quatre tons d'un ecran sans couleur (de 0, sombre, a 3) pour la case de `p` ; le rouge compte peu, pour que les coeurs et les
// monstres se detachent de l'herbe
fn tone(p: vec2<f32>) -> f32 {
    var l = pow(clamp(dot(cell(p), vec3<f32>(0.06, 0.82, 0.12)), 0.0, 1.0), 1.0 / 2.2);
    l = clamp((l - 0.1) * 1.45, 0.0, 1.0);
    return clamp(floor(l * 3.0 + bayer4(vec2<i32>(floor(p / post.scale))) * 0.4 + 0.1), 0.0, 3.0);
}

// le ton d'une case, plus l'ombre que les pixels allumes jettent sur le fond de l'ecran
fn dots(p: vec2<f32>, pal: array<vec3<f32>, 4>, gap: f32) -> vec3<f32> {
    var tones = pal;
    let mine = tone(p);
    var c = srgb_to_linear(tones[i32(mine)]);
    if (post.scale >= 2.0) {
        let over = tone(p - vec2<f32>(post.scale * 0.5));
        c = c * (1.0 - 0.09 * max(mine - over, 0.0));
        // entre les pixels, le fond clair se devine
        c = mix(srgb_to_linear(tones[3]) * 0.9, c, lcd_grid(p, gap));
    }
    return c;
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    return pow(c, vec3<f32>(2.2));
}

fn bayer4(c: vec2<i32>) -> f32 {
    var m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    let i = (c.y & 3) * 4 + (c.x & 3);
    return (m[i] + 0.5) / 16.0;
}

@fragment
fn fs(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
    let p = fc.xy - post.region.xy;
    let S = post.scale;
    var c = texel(p);
    switch post.mode {
        case 1u: {
            // composite : la lumiere reste assez nette, la couleur bave sur les cotes
            let o = vec2<f32>(max(1.0, S * 0.5), 0.0);
            let near = texel(p - o) + texel(p + o);
            let far = texel(p - o * 3.0) + texel(p + o * 3.0);
            let sharp = c * 0.56 + near * 0.22;
            let wide = c * 0.3 + near * 0.22 + far * 0.13;
            c = max(wide + vec3<f32>(luma(sharp) - luma(wide)), vec3<f32>(0.0));
            c = beam(p.y, max(mix(vec3<f32>(luma(c)), c, 1.05), vec3<f32>(0.0)), 0.36, 0.56) * 1.04;
        }
        case 2u: {
            // televiseur cathodique : verre bombe, fentes, halo
            let g = glass(p, vec2<f32>(0.04, 0.055));
            if (g.z <= 0.0) {
                return vec4<f32>(0.0, 0.0, 0.0, 1.0);
            }
            c = soft(g.xy, 0.4) + halo(g.xy, 1.6) * 0.16;
            c = beam(g.y, c, 0.27, 0.5) * slots(fc.xy, 0.62, 0.78);
            c = c * corners(g.xy, 0.1) * 1.14 * g.z;
        }
        case 3u: {
            // pixels nets, lignes franches
            c = beam(p.y, c, 0.27, 0.46) * 1.22;
        }
        case 4u: {
            // LCD 32 bits sans retroeclairage : couleurs ternies, grille de pixels
            // (d'apres les couleurs mesurees par Pokefan531 et hunterk, domaine public, adoucies d'un tiers)
            let m = mat3x3<f32>(vec3<f32>(0.937, 0.067, 0.105), vec3<f32>(0.13, 0.766, 0.095), vec3<f32>(-0.067, 0.167, 0.80));
            c = clamp(m * cell(p), vec3<f32>(0.0), vec3<f32>(1.0));
            // le noir d'un ecran eclaire par la piece n'est jamais noir
            c = mix(vec3<f32>(0.016, 0.017, 0.013), c, lcd_grid(p, 0.72)) * stripes(p, 0.05) + vec3<f32>(0.006, 0.006, 0.004);
        }
        case 5u: {
            // quatre tons de vert
            c = dots(p, array<vec3<f32>, 4>(vec3<f32>(0.07, 0.18, 0.10), vec3<f32>(0.20, 0.38, 0.16), vec3<f32>(0.44, 0.58, 0.13), vec3<f32>(0.68, 0.79, 0.19)), 0.86);
        }
        case 6u: {
            // 16 bits par la prise Peritel : couleurs franches, pixels a peine fondus, lignes fines
            let o = vec2<f32>(max(1.0, S * 0.34), 0.0);
            c = c * 0.64 + (texel(p - o) + texel(p + o)) * 0.18;
            c = beam(p.y, c, 0.32, 0.56) * phosphor(fc.x, 0.88) * 1.1;
        }
        case 7u: {
            // tube a grille : ecran presque plat, colonnes de couleur, lignes tres nettes
            let g = glass(p, vec2<f32>(0.0, 0.014));
            if (g.z <= 0.0) {
                return vec4<f32>(0.0, 0.0, 0.0, 1.0);
            }
            let o = vec2<f32>(max(1.0, S * 0.3), 0.0);
            c = texel(g.xy) * 0.6 + (texel(g.xy - o) + texel(g.xy + o)) * 0.2 + halo(g.xy, 1.2) * 0.1;
            c = beam(g.y, c, 0.22, 0.44) * phosphor(fc.x, 0.5) * 1.28 * g.z;
        }
        case 8u: {
            // borne d'arcade : tube tres bombe, fentes marquees, lumiere qui deborde
            let g = glass(p, vec2<f32>(0.05, 0.068));
            if (g.z <= 0.0) {
                return vec4<f32>(0.0, 0.0, 0.0, 1.0);
            }
            c = soft(g.xy, 0.3) + halo(g.xy, 2.2) * 0.34;
            c = mix(vec3<f32>(luma(c)), c, 1.15);
            c = beam(g.y, max(c, vec3<f32>(0.0)), 0.26, 0.5) * slots(fc.xy, 0.56, 0.66);
            c = c * corners(g.xy, 0.16) * 1.2 * g.z;
        }
        case 9u: {
            // LCD 32 bits retroeclaire : couleurs vives, blancs froids, grille fine (meme source que le 4)
            let m = mat3x3<f32>(vec3<f32>(0.96, 0.0325, 0.001), vec3<f32>(0.11, 0.89, -0.03), vec3<f32>(-0.07, 0.0775, 1.029));
            c = clamp(m * cell(p), vec3<f32>(0.0), vec3<f32>(1.0)) * 0.98;
            c = c * lcd_grid(p, 0.74) * stripes(p, 0.07) * 1.06 + vec3<f32>(0.004, 0.006, 0.010);
        }
        case 10u: {
            // quatre tons de gris
            c = dots(p, array<vec3<f32>, 4>(vec3<f32>(0.09, 0.10, 0.09), vec3<f32>(0.31, 0.34, 0.29), vec3<f32>(0.55, 0.59, 0.49), vec3<f32>(0.79, 0.83, 0.70)), 0.86);
        }
        default: {}
    }
    if (post.tint > 0.0) {
        // etoile : rotation des teintes autour de l'axe gris (luminosite gardee)
        let k = vec3<f32>(0.57735);
        let a = post.hue;
        let r = c * cos(a) + cross(k, c) * sin(a) + k * dot(k, c) * (1.0 - cos(a));
        c = mix(c, clamp(r, vec3<f32>(0.0), vec3<f32>(1.0)), post.tint);
    }
    return vec4<f32>(c, 1.0);
}
