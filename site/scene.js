// Decor anime du site (1.5.1) : paysages 16 bits originaux, entierement dessines ici, un par onglet.
// Petite toile (1 point = 2 a 4 pixels d'ecran) derriere la page : couches peintes une fois, puis deplacees avec la souris.
(function () {
  'use strict';
  var TAU = Math.PI * 2;

  // ---------------------------------------------------------------- outils
  function rnd(seed) {
    return function () {
      seed = seed + 0x6D2B79F5 | 0;
      var t = Math.imul(seed ^ seed >>> 15, 1 | seed);
      t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
      return ((t ^ t >>> 14) >>> 0) / 4294967296;
    };
  }
  // couleur « #rrggbb » -> entier RGBA de la memoire d'image (petit-boutiste)
  var memo = {};
  function ink(c) {
    if (memo[c] === undefined) {
      var v = parseInt(c.slice(1), 16);
      memo[c] = ((255 << 24) | ((v & 255) << 16) | (v & 0xff00) | (v >> 16)) >>> 0;
    }
    return memo[c];
  }
  function inks(a) { return a.map(ink); }
  function layer(w, h) {
    w = Math.max(1, w | 0); h = Math.max(1, h | 0);
    var c = typeof document === 'undefined' ? new OffscreenCanvas(w, h) : document.createElement('canvas');
    c.width = w; c.height = h;
    var g = c.getContext('2d');
    g.imageSmoothingEnabled = false;
    return { c: c, g: g, w: c.width, h: c.height };
  }
  // peint chaque point : f(x, y) rend une couleur (ink) ou 0 (vide)
  function paint(w, h, f) {
    var l = layer(w, h), im = l.g.createImageData(l.w, l.h), d = new Uint32Array(im.data.buffer), i = 0;
    for (var y = 0; y < l.h; y++) for (var x = 0; x < l.w; x++, i++) d[i] = f(x, y);
    l.g.putImageData(im, 0, 0);
    return l;
  }
  // tramage ordonne 4x4, comme les degrades de l'epoque
  var BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map(function (v) { return (v + 0.5) / 16; });
  function th(x, y) { return BAYER[(y & 3) << 2 | x & 3]; }
  function ramp(cols, t, x, y) {
    t = Math.max(0, Math.min(0.9999, t)) * (cols.length - 1);
    var i = t | 0;
    return cols[t - i > th(x, y) ? i + 1 : i];
  }
  function noise(seed) {
    var r = rnd(seed), p = new Float32Array(256), q = new Uint8Array(256), i, k, v;
    for (i = 0; i < 256; i++) { p[i] = r(); q[i] = i; }
    for (i = 255; i > 0; i--) { k = r() * (i + 1) | 0; v = q[i]; q[i] = q[k]; q[k] = v; }
    function at(x, y) { return p[q[(q[x & 255] + y) & 255]]; }
    return function (x, y) {
      y = y || 0;
      var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi;
      u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v);
      var a = at(xi, yi), b = at(xi + 1, yi), c = at(xi, yi + 1), d = at(xi + 1, yi + 1);
      return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
    };
  }
  function clamp(v, a, b) { return v < a ? a : v > b ? b : v; }

  // ciel : couleurs du haut vers le bas, `at` : hauteur (0 a 1) ou chacune est pure
  function mix(a, b, f) {
    var x = parseInt(a.slice(1), 16), y = parseInt(b.slice(1), 16), o = 0;
    for (var s = 16; s >= 0; s -= 8) o = o << 8 | Math.round((x >> s & 255) + ((y >> s & 255) - (x >> s & 255)) * f);
    return '#' + ('00000' + o.toString(16)).slice(-6);
  }
  function sky(w, h, cols, at) {
    var fine = [], pos = [];
    cols.forEach(function (c, i) {
      fine.push(c); pos.push(at[i]);
      if (i < cols.length - 1) [1, 2].forEach(function (k) { fine.push(mix(c, cols[i + 1], k / 3)); pos.push(at[i] + (at[i + 1] - at[i]) * k / 3); });
    });
    cols = fine; at = pos;
    var c = inks(cols), n = c.length;
    return paint(w, h, function (x, y) {
      var t = y / h, i = 0;
      while (i < n - 2 && t > at[i + 1]) i++;
      var f = clamp((t - at[i]) / (at[i + 1] - at[i]), 0, 1);
      return f > th(x, y) ? c[i + 1] : c[i];
    });
  }
  // boules eclairees : nuages, feuillages, buissons. list : [x, y, rayon, hauteur]
  function blobs(w, h, list, cols, o) {
    o = o || {};
    var c = inks(cols), n = noise(o.seed || 1), lx = o.lx === undefined ? -0.5 : o.lx, ly = o.ly === undefined ? -0.75 : o.ly;
    var lz = Math.sqrt(Math.max(0, 1 - lx * lx - ly * ly)), grain = o.grain || 0, gf = o.freq || 0.35, bias = o.bias || 0;
    return paint(w, h, function (x, y) {
      var best = -1e9, hit = null, j = o.jag ? (n(x * 0.55, y * 0.55) - 0.5) * o.jag : 0;
      for (var i = 0; i < list.length; i++) {
        var b = list[i], dx = x - b[0], dy = y - b[1], d2 = dx * dx + dy * dy, r = b[2] + j;
        if (d2 >= r * r) continue;
        var z = Math.sqrt(r * r - d2) + (b[3] || 0);
        if (z > best) { best = z; hit = [dx / r, dy / r, Math.sqrt(1 - d2 / (r * r))]; }
      }
      if (!hit || (o.floor && y > o.floor)) return 0;
      var l = (hit[0] * lx + hit[1] * ly + hit[2] * lz) * 0.5 + 0.5 + bias + (n(x * gf + 9, y * gf) - 0.5) * grain;
      return ramp(c, l, x, y);
    });
  }
  // une chaine de montagnes : pics [x, sommet, pente gauche, pente droite], du plus loin au plus proche
  function peaks(w, h, list, o) {
    var lit = inks(o.lit), dark = inks(o.dark), snow = o.snow && inks(o.snow), n = noise(o.seed || 3);
    var edges = list.map(function (p, i) { // la crete de chaque pic, une fois par colonne
      var e = new Float32Array(w | 0);
      for (var x = 0; x < e.length; x++) e[x] = p[1] + Math.abs(x - p[0]) * (x < p[0] ? p[2] : p[3]) + (n(x * 0.16 + i * 40, 3) - 0.5) * 9 + (n(x * 0.6 + i * 9, 7) - 0.5) * 3;
      return e;
    });
    return paint(w, h, function (x, y) {
      for (var i = list.length - 1; i >= 0; i--) {
        if (y < edges[i][x]) continue;
        var p = list[i], dx = x - p[0];
        var down = y - p[1], crest = p[0] + (n(y * 0.11 + i * 17, 1) - 0.5) * (6 + down * 0.42);
        var spur = n((x - p[0]) * 0.12 + down * 0.05 * (dx < 0 ? 1 : -1) + i * 31, y * 0.045) - 0.5;
        var left = x + spur * down * 0.55 < crest, f = down / o.deep;
        if (snow && down < p[4] * (0.86 + (n(x * 0.07 + i * 5, 11) - 0.5) * 0.7) + (n(x * 0.26 + i * 5, y * 0.08 + 21) - 0.5) * 26) return left ? snow[0] : snow[1];
        return ramp(left ? lit : dark, f + (n(x * 0.3, y * 0.12 + 60) - 0.5) * 0.16, x, y);
      }
      return 0;
    });
  }
  // sapins : une rangee de silhouettes eclairees a gauche
  function pine(g, x, base, h, cols, r) {
    var tiers = Math.max(3, Math.round(h / 6)), hw = h * 0.27;
    for (var y = 0; y < h; y++) {
      var t = y / h, k = t * tiers % 1, half = Math.max(0, (0.18 + t * 0.82) * hw * (0.45 + 0.55 * k) + (r() - 0.5) * 1.2);
      if (y < 2) half = 0;
      var a = Math.round(x - half), b = Math.round(x + half), yy = Math.round(base - h + y);
      g.fillStyle = cols[1]; g.fillRect(a, yy, b - a + 1, 1);
      g.fillStyle = cols[0]; g.fillRect(a, yy, Math.max(1, Math.round((b - a) * (0.42 - k * 0.2))), 1);
      if (k > 0.72) { g.fillStyle = cols[2]; g.fillRect(Math.round(x - half * 0.2), yy, Math.round(half * 1.2), 1); }
    }
    g.fillStyle = cols[2]; g.fillRect(Math.round(x), base, 1, 2);
  }
  function pines(w, h, o) {
    var l = layer(w, h), r = rnd(o.seed);
    for (var row = 0; row < o.rows; row++) {
      var cols = o.cols[row], step = o.step[row], size = o.size[row], base = o.base[row];
      for (var x = -10; x < w + 10; x += step * (0.6 + r() * 0.8)) {
        var hh = size * (0.7 + r() * 0.6);
        pine(l.g, Math.round(x), Math.round(base + (o.curve ? o.curve(x) : 0)), Math.round(hh), cols, r);
      }
      if (o.fill) { l.g.fillStyle = o.fill[row]; if (!o.curve) l.g.fillRect(0, base, w, h - base); else for (var q = 0; q < w; q++) { var yy = Math.round(base + o.curve(q)); l.g.fillRect(q, yy, 1, h - yy); } }
    }
    return l;
  }
  // dessin d'un petit motif : lignes de lettres, une couleur par lettre (« . » : vide)
  function art(rows, pal) {
    var l = layer(rows[0].length, rows.length);
    rows.forEach(function (s, y) { for (var x = 0; x < s.length; x++) if (s[x] !== '.' && s[x] !== ' ') { l.g.fillStyle = pal[s[x]]; l.g.fillRect(x, y, 1, 1); } });
    return l;
  }
  function glow(r, color) {
    var c = ink(color) & 0xffffff;
    return paint(r * 2 + 1, r * 2 + 1, function (x, y) {
      var d = Math.sqrt((x - r) * (x - r) + (y - r) * (y - r)) / r;
      if (d >= 1) return 0;
      var a = (1 - d) * (1 - d) * 255;
      a = Math.round(a / 32 + th(x, y) - 0.5) * 32; // paliers, comme une palette
      return ((clamp(a, 0, 255) << 24) | c) >>> 0;
    });
  }
  function flipped(l) {
    var o = layer(l.w, l.h);
    o.g.translate(0, l.h); o.g.scale(1, -1); o.g.drawImage(l.c, 0, 0);
    return o;
  }
  function tinted(l, color, a) {
    l.g.globalCompositeOperation = 'source-atop'; l.g.globalAlpha = a; l.g.fillStyle = color; l.g.fillRect(0, 0, l.w, l.h);
    l.g.globalCompositeOperation = 'source-over'; l.g.globalAlpha = 1;
    return l;
  }

  // ---------------------------------------------------------------- toile et etat
  var cv, cx, W = 0, H = 0, S = 4, cur = null, name = '', made = {};
  var mx = 0, my = 0, tx = 0, ty = 0;
  function put(l, x, y) { cx.drawImage(l.c, Math.round(x), Math.round(y)); }
  function rect(c, x, y, w, h) { cx.fillStyle = c; cx.fillRect(Math.round(x), Math.round(y), w, h); }
  function disc(g, x, y, r) {
    for (var i = -r; i <= r; i++) { var hw = Math.round(Math.sqrt(r * r - i * i)); g.fillRect(x - hw, y + i, hw * 2 + 1, 1); }
  }
  // dessin couteux mais lent : refait quelques fois par seconde, comme les animations de l'epoque
  function slow(w, h, fps, draw) {
    var l = layer(w, h), k = null;
    return function (t, x, y) {
      var q = Math.floor(t * fps), real = cx;
      if (q !== k) { k = q; cx = l.g; cx.clearRect(0, 0, l.w, l.h); draw(q / fps); cx = real; }
      put(l, x, y);
    };
  }

  // nuages : quelques formes, une vitesse par couche
  function clouds(n, y0, y1, cols, o) {
    var r = rnd(o.seed), out = [];
    for (var k = 0; k < n; k++) {
      var w = Math.round(o.size * (0.6 + r() * 0.9)), h = Math.round(w * 0.42), list = [];
      for (var i = 0; i < 7; i++) {
        var f = i / 6;
        list.push([w * (0.14 + f * 0.72), h * (0.72 - Math.sin(f * Math.PI) * 0.26 * (0.6 + r() * 0.8)), h * (0.17 + Math.sin(f * Math.PI) * 0.26 * (0.7 + r() * 0.6)), r() * 3]);
      }
      out.push({ l: blobs(w, h, list, cols, { seed: o.seed + k, lx: o.lx, ly: o.ly, floor: h * 0.8, grain: 0.12 }), x: r() * 1.3, y: y0 + r() * (y1 - y0), v: o.v * (0.7 + r() * 0.6) });
    }
    return function (t, px) {
      out.forEach(function (c) {
        var span = W + c.l.w + 40, x = (c.x * span + t * c.v) % span - c.l.w - 10;
        put(c.l, x + px * (o.depth || 2), c.y);
      });
    };
  }
  // petits oiseaux au loin : un vol traverse le ciel de temps en temps
  function birds(color, y, seed) {
    var r = rnd(seed), f = [];
    for (var i = 0; i < 7; i++) f.push([i * 7 + r() * 4, Math.abs(i - 3) * 3 + r() * 3, r() * 6]);
    return function (t) {
      var x = (t * 11) % (W * 2.4) - 60;
      cx.fillStyle = color;
      f.forEach(function (b) {
        var bx = Math.round(x + b[0]), by = Math.round(y + b[1] + Math.sin(t * 0.7 + b[2]) * 2), up = Math.sin(t * 9 + b[2]) > 0;
        cx.fillRect(bx, by, 1, 1);
        cx.fillRect(bx - 1, by - (up ? 1 : 0), 1, 1); cx.fillRect(bx + 1, by - (up ? 1 : 0), 1, 1);
        if (up) { cx.fillRect(bx - 2, by - 1, 1, 1); cx.fillRect(bx + 2, by - 1, 1, 1); }
      });
    };
  }

  var scenes = {};

  // ---------------------------------------------------------------- l'aube sur la vallee
  scenes.game = function () {
    var M = 14, w = W + M * 2, hz = Math.round(H * 0.6), r = rnd(11);
    var ciel = sky(W, hz + 2, ['#26357f', '#3f56ad', '#6f80d0', '#a894d4', '#e3a3bd', '#ffc3a0', '#ffe3a6', '#fff3c8'], [0, 0.2, 0.42, 0.58, 0.72, 0.84, 0.94, 1]);
    // le soleil se leve derriere l'epee du titre (style.css : .logo)
    var tw = S > 3 && W * S >= 1600 ? 1524 : Math.min(1143, W * S - 48), sx = M + Math.round(W / 2 + tw * 0.1194 / S), sy = hz - 34;
    var far = peaks(w, hz, [[w * 0.05, hz * 0.62, 0.55, 0.6, 10], [w * 0.24, hz * 0.52, 0.62, 0.66, 14], [w * 0.47, hz * 0.6, 0.6, 0.7, 11], [w * 0.62, hz * 0.7, 0.55, 0.5, 6], [w * 0.88, hz * 0.55, 0.7, 0.6, 13], [w * 1.02, hz * 0.62, 0.6, 0.6, 10]],
      { lit: ['#d5b4dc', '#b9a4dc', '#c4b0de'], dark: ['#a493d3', '#9a90d2', '#b0a4da'], snow: ['#ffeee4', '#cdbbe6'], deep: hz * 0.5, seed: 5 });
    var mid = peaks(w, hz, [[w * 0.12, hz * 0.8, 0.5, 0.42], [w * 0.36, hz * 0.83, 0.4, 0.45], [w * 0.98, hz * 0.76, 0.5, 0.5]],
      { lit: ['#8f92cf', '#7f8fc6', '#86a0c4'], dark: ['#6a74b6', '#6780b2', '#7497b6'], deep: hz * 0.3, seed: 8 });
    // le chateau de la vallee, sur sa colline
    var ch = castle();
    var hill = blobs(190, 52, [[95, 96, 92, 0], [38, 84, 62, 0], [152, 88, 66, 0]], ['#2f4f70', '#3d667c', '#4f8486', '#6ba48a', '#94c692'], { seed: 4, grain: 0.7, freq: 0.16, jag: 2 });
    var trees = pines(w, 34, { seed: 21, rows: 2, step: [4, 5], size: [11, 14], base: [22, 30], cols: [['#5e9a92', '#477f86', '#356a78'], ['#3f8374', '#2d6765', '#225058']], fill: ['#356a78', '#225058'] });
    // le lac : le reflet de tout ce qui precede, ligne par ligne
    var lakeTop = hz, lakeH = Math.round(H * 0.24), view = layer(w, hz);
    view.g.drawImage(ciel.c, 0, 0, W, hz, 0, 0, w, hz);
    view.g.fillStyle = '#fff6d6'; disc(view.g, sx, sy, 13);
    view.g.drawImage(far.c, 0, 0); view.g.drawImage(mid.c, 0, 0);
    var cxm = Math.round(w * 0.27);
    view.g.drawImage(hill.c, cxm - 95, hz - 50); view.g.drawImage(ch.c, cxm - (ch.w >> 1), hz - 40 - ch.h);
    view.g.drawImage(trees.c, 0, hz - 30);
    var mirror = tinted(flipped(view), '#4b63b4', 0.3);
    // la prairie, un grand arbre en fleurs, des pierres
    var gh = Math.round(H * 0.3), g0 = H - gh, wob = noise(31);
    var curve = function (x) { return 16 + Math.sin(x / w * 5.2 + 0.6) * 7 + (wob(x * 0.05) - 0.5) * 6; };
    var greens = inks(['#8fd86a', '#5fbd58', '#44a052', '#348549', '#276a42', '#1c5239']), gn = noise(77), gn2 = noise(78);
    var land = paint(w, gh, function (x, y) {
      var top = curve(x);
      if (y < top) return 0;
      var d = (y - top) / (gh - 12), v = 0.1 + d * 0.86 + (gn(x * 0.07, y * 0.17) - 0.5) * 0.42;
      if (y - top < 2) v = 0.02;
      if (gn2(x * 0.5, y * 0.6) > 0.83) v -= 0.22;
      return ramp(greens, v, x, y);
    });
    var tufts = [];
    for (var i = 0; i < w / 5; i++) {
      var gx = r() * w, d = Math.pow(r(), 0.8), gy = curve(gx) + 4 + d * (gh - 22);
      tufts.push([gx, g0 + gy, 3 + d * 4 | 0, d, r() * 6, r() < 0.42 ? ['#ffffff', '#ffd6ea', '#ffe27a', '#c8b4ff'][r() * 4 | 0] : '']);
    }
    var bt = blossom(w), ruin = stones();
    var petals = [], pc = ['#ffd0e6', '#ffb2d4', '#fff0f6'];
    for (i = 0; i < 46; i++) petals.push([r() * 1.2, r(), 5 + r() * 9, 7 + r() * 9, r() * 6, pc[i % 3]]);
    var c1 = clouds(4, 8, hz * 0.34, ['#8d8fd6', '#b8a4dc', '#e6b4cf', '#ffd6c4', '#fff4e2'], { seed: 61, size: 92, v: 1.6, lx: 0.5, ly: 0.55, depth: 1 });
    var c2 = clouds(5, hz * 0.36, hz * 0.6, ['#b79ad6', '#dea9cd', '#ffc6bd', '#ffe6c6'], { seed: 71, size: 58, v: 0.9, lx: 0.5, ly: 0.6, depth: 1 });
    var flock = birds('#4a4f94', hz * 0.4, 5), halo = [glow(58, '#fff0b8'), glow(34, '#fffbe0')];
    return function (t, px, py) {
      cx.drawImage(ciel.c, 0, 0);
      var ox = -M + px * 2, ox2 = -M + px * 4, pulse = 0.8 + Math.sin(t * 0.8) * 0.12;
      cx.globalAlpha = pulse; put(halo[0], sx + ox - 58, sy - 58); cx.globalAlpha = 1; put(halo[1], sx + ox - 34, sy - 34);
      cx.fillStyle = '#fffbe6'; disc(cx, Math.round(sx + ox), sy, 13);
      c1(t, px);
      put(far, ox, py * 0.6); c2(t, px * 2); flock(t);
      put(mid, -M + px * 3, 0);
      put(hill, cxm - 95 + ox2, hz - 50); put(ch, cxm - (ch.w >> 1) + ox2, hz - 40 - ch.h); flags(cxm - (ch.w >> 1) + ox2, hz - 40 - ch.h, t);
      // l'eau
      for (var y = 0; y < lakeH; y++) {
        var k = y / lakeH, dx = Math.sin(y * 0.55 - t * 2.1) * (0.4 + k * 2.6) + Math.sin(y * 0.21 + t) * k * 2;
        cx.drawImage(mirror.c, 0, Math.min(mirror.h - 1, Math.round(y * 1.12)), w, 1, Math.round(ox2 + dx), lakeTop + y, w, 1);
      }
      for (y = 1; y < lakeH; y += 2) {
        k = y / lakeH; var seg = 5 + k * 26, a = Math.sin(t * 2.4 + y * 1.7);
        if (a > -0.55) rect(a > 0.5 ? '#fffbe6' : '#ffe2a4', sx + ox2 - seg * (0.5 + a * 0.2) + Math.sin(y * 3.1 + t) * 3, lakeTop + y, seg * (0.6 + a * 0.4), 1);
      }
      for (var q = 0; q < 26; q++) {
        var qx = (q * 97.3) % w, qy = lakeTop + 3 + (q * 53) % (lakeH - 5), qa = Math.sin(t * 1.3 + q * 2.2);
        if (qa > 0.2) rect('#cfe0ff', qx + ox2 + qa * 3, qy, 3 + qa * 5, 1);
      }
      put(trees, ox2, hz - 30);
      rect('#1b4656', 0, hz, W, 1);
      var fx = -M + px * 9;
      put(land, fx, g0);
      put(ruin, w * 0.83 + fx, g0 + curve(w * 0.86) - ruin.h + 16);
      tufts.forEach(function (f) {
        var x = Math.round(f[0] + fx), y = Math.round(f[1]), sway = Math.sin(t * 1.7 + f[0] * 0.06 + f[4] * 0.2) * (1 + f[3]);
        cx.fillStyle = f[3] > 0.5 ? '#1c5a3a' : '#2f8a4a';
        cx.fillRect(x, y - f[2], 1, f[2]); cx.fillRect(x + 2, y - f[2] + 2, 1, f[2] - 2);
        cx.fillStyle = f[3] > 0.5 ? '#4fb258' : '#a2e678';
        cx.fillRect(x + 1, y - f[2] + 1, 1, f[2] - 1); cx.fillRect(Math.round(x + 1 + sway * 0.5), y - f[2] - 1, 1, 2);
        if (f[5]) {
          var hx = Math.round(x + 1 + sway), hy = y - f[2] - 3;
          cx.fillStyle = f[5]; cx.fillRect(hx - 1, hy, 3, 1); cx.fillRect(hx, hy - 1, 1, 3);
          cx.fillStyle = '#f0b030'; cx.fillRect(hx, hy, 1, 1);
        }
      });
      bt(fx, g0 + curve(w * 0.08) + 6, t);
      petals.forEach(function (p) {
        var life = (t / p[2] * 0.6 + p[0]) % 1.2, x = (p[1] * W * 0.5 + life * W * 0.9 + Math.sin(t * 1.4 + p[4]) * p[3]) % (W + 20) - 10, y = life * H * 0.95 - 10 + Math.sin(t * 2 + p[4]) * 3;
        cx.fillStyle = p[5]; cx.fillRect(Math.round(x), Math.round(y), Math.sin(t * 5 + p[4]) > 0 ? 2 : 1, 1);
      });
    };
    function castle() {
      var l = layer(86, 66), g = l.g;
      function wall(x, y, ww, hh, big) {
        g.fillStyle = '#7d6fa4'; g.fillRect(x, y, ww, hh);
        g.fillStyle = '#b79cbc'; g.fillRect(x, y, Math.ceil(ww * 0.62), hh);
        g.fillStyle = '#f0c8b4'; g.fillRect(x, y, Math.max(1, Math.round(ww * 0.24)), hh);
        for (var i = 0; i < ww; i += 4) { g.fillStyle = i < ww * 0.3 ? '#f0c8b4' : i < ww * 0.65 ? '#b79cbc' : '#7d6fa4'; g.fillRect(x + i, y - 2, 2, 2); }
        g.fillStyle = '#6a5d92';
        for (i = 0; i < ww * hh / 26; i++) g.fillRect(x + (i * 7.3 + 2) % (ww - 2) | 0, y + 3 + (i * 11.7) % (hh - 3) | 0, 2, 1);
        g.fillStyle = '#ffe48a';
        for (i = 0; i < (big || 1); i++) { var wx = Math.round(x + (i + 0.5) * ww / (big || 1)); g.fillRect(wx, y + 5, 1, 3); }
      }
      function roof(x, y, ww, hh) {
        for (var i = 0; i < hh; i++) {
          var half = (i + 1) / hh * ww / 2, a = Math.round(x + ww / 2 - half), b = Math.round(x + ww / 2 + half);
          g.fillStyle = '#39478c'; g.fillRect(a, y + i, b - a, 1);
          g.fillStyle = '#5c74bc'; g.fillRect(a, y + i, Math.round((b - a) * 0.55), 1);
          g.fillStyle = '#93aee0'; g.fillRect(a, y + i, Math.max(1, Math.round((b - a) * 0.2)), 1);
        }
      }
      wall(6, 44, 74, 22, 6);
      wall(26, 30, 34, 36, 3); roof(24, 18, 38, 11);
      wall(37, 20, 12, 30, 1); roof(35, 6, 16, 13);
      wall(4, 34, 12, 32, 1); roof(2, 21, 16, 12);
      wall(70, 36, 12, 30, 1); roof(68, 23, 16, 12);
      wall(20, 38, 9, 28, 1); roof(18, 28, 13, 9);
      wall(58, 37, 9, 29, 1); roof(56, 27, 13, 9);
      g.fillStyle = '#4a3f70'; g.fillRect(39, 56, 9, 10); g.fillRect(40, 54, 7, 2); g.fillRect(41, 53, 5, 1);
      return l;
    }
    function flags(x, y, t) {
      [[43, 6, '#ff6a6a'], [10, 21, '#ffd45a'], [76, 23, '#ffd45a']].forEach(function (f, i) {
        rect('#5a5080', x + f[0], y + f[1] - 6, 1, 6);
        for (var k = 0; k < 5; k++) rect(f[2], x + f[0] + 1 + k, y + f[1] - 6 + Math.round(Math.sin(t * 5 - k * 0.9 + i) * 0.8), 1, 3 - (k > 3 ? 1 : 0));
      });
    }
    function blossom(w) {
      var s = clamp(H / 270, 0.8, 1.3), cw = Math.round(150 * s), ch2 = Math.round(104 * s), r = rnd(9), list = [];
      for (var i = 0; i < 30; i++) {
        var a = r() * TAU, d = Math.sqrt(r());
        list.push([cw * 0.5 + Math.cos(a) * d * cw * 0.36, ch2 * 0.52 + Math.sin(a) * d * ch2 * 0.3, (11 + r() * 11) * s, r() * 14 - Math.sin(a) * d * 8]);
      }
      var crown = blobs(cw, ch2, list, ['#7a3f86', '#a85a9c', '#d67fb4', '#f3a3c8', '#ffc9de', '#fff0f4'], { seed: 9, grain: 0.55, freq: 0.42, jag: 4, lx: 0.45, ly: -0.65 });
      var tw = Math.round(46 * s), thh = Math.round(92 * s), n = noise(14), bark = inks(['#e0a07a', '#b0705c', '#7f4a4c', '#56303e', '#3a2032']);
      var trunk = paint(tw, thh, function (x, y) {
        var t = y / thh, half = (4.5 + Math.pow(t, 3) * 13 + Math.pow(1 - t, 4) * 8) * s, c = tw / 2 + Math.sin(t * 3.4) * 4 * s, d = (x - c) / half;
        if (Math.abs(d) > 1 + (n(x * 0.3, y * 0.2) - 0.5) * 0.2) return 0;
        return ramp(bark, 0.42 - d * 0.42 + (n(x * 0.6, y * 0.09) - 0.5) * 0.8, x, y);
      });
      return function (fx, gy, t) {
        var x = Math.round(w * 0.075 + fx), sway = Math.sin(t * 0.6) * 1.2;
        put(trunk, x - tw / 2, gy - thh + 6);
        put(crown, x - cw / 2 + sway, gy - thh - ch2 * 0.46);
      };
    }
    function stones() {
      return paint(46, 34, (function () {
        var n = noise(41), c = inks(['#f0dcc8', '#c4aeb4', '#9088a4', '#686488', '#474668']), moss = inks(['#8fd86a', '#4fae56', '#2f8048']);
        var list = [[2, 6, 9, 34], [14, 14, 10, 34], [27, 1, 9, 34], [25, 0, 19, 6]];
        return function (x, y) {
          for (var i = list.length - 1; i >= 0; i--) {
            var b = list[i], jag = (n(x * 0.5, i * 9) - 0.5) * 4;
            if (x < b[0] || x >= b[0] + b[2] || y < b[1] + (i < 3 ? jag : 0) || y >= b[3]) continue;
            var u = (x - b[0]) / b[2], v = 0.2 + u * 0.6 + (n(x * 0.4 + i * 20, y * 0.4) - 0.5) * 0.7;
            if (y - b[1] < 3 + n(x * 0.7, 5) * 5 && i !== 1) return ramp(moss, u + n(x, y) * 0.3, x, y);
            if ((y + i * 3) % 9 === 0) v += 0.3;
            return ramp(c, v, x, y);
          }
          return 0;
        };
      })());
    }
  };

  // ---------------------------------------------------------------- la forge sous la montagne
  // feu : chaque point prend la valeur de celui du dessous, un peu plus froid
  function fire(w, h, cols, cool) {
    var l = layer(w, h), im = l.g.createImageData(w, h), d = new Uint32Array(im.data.buffer), v = new Float32Array(w * (h + 1)), c = [0].concat(inks(cols)), last = -1;
    return function (x, y, t) {
      var step = Math.floor(t * 18), todo = last < 0 ? h + 6 : step !== last ? 1 : 0; // deja pris au premier regard
      while (todo-- > 0) {
        last = step;
        for (var i = 0; i < w; i++) { var e = 1 - Math.abs(i - (w - 1) / 2) / (w / 2); v[w * h + i] = e > 0.12 ? 0.62 + e * 0.5 * (0.6 + Math.random() * 0.6) : 0; }
        for (var yy = 0; yy < h; yy++) for (var xx = 0; xx < w; xx++) {
          var sx = clamp(xx + (Math.random() * 3 | 0) - 1, 0, w - 1);
          v[yy * w + xx] = Math.max(0, v[(yy + 1) * w + sx] - Math.random() * cool * (0.55 + 2.2 * Math.pow(Math.abs(xx - (w - 1) / 2) / (w / 2), 2)));
          d[yy * w + xx] = c[Math.min(c.length - 1, Math.floor(v[yy * w + xx] * c.length))];
        }
        if (!todo) l.g.putImageData(im, 0, 0);
      }
      cx.drawImage(l.c, Math.round(x - w / 2), Math.round(y - h));
    };
  }
  var FLAME = ['#5a1420', '#a02a1c', '#e0561c', '#ff9a2c', '#ffd45a', '#fff6c0'];

  scenes.weapons = function () {
    var M = 14, w = W + M * 2, r = rnd(7), n = noise(3), n2 = noise(6);
    var floor = Math.round(H * 0.8), aw = Math.round(Math.min(190, w * 0.46)), ax = w >> 1, atop = Math.round(H * 0.2);
    var lamps = [[w * 0.06, H * 0.4], [w * 0.215, H * 0.36], [w * 0.785, H * 0.36], [w * 0.94, H * 0.4]];
    if (W < 220) lamps = [[w * 0.14, H * 0.34], [w * 0.86, H * 0.34]];
    var stone = inks(['#0c0818', '#150e24', '#211634', '#332142', '#4b2f4e', '#6e4654', '#99654f', '#c98f56', '#f0c878']);
    function light(x, y) {
      var l = 0.1 + Math.max(0, (y - H * 0.35) / H) * 0.32;
      for (var i = 0; i < lamps.length; i++) { var dx = x - lamps[i][0], dy = (y - lamps[i][1] + 6) * 0.9; l += 0.62 / (1 + (dx * dx + dy * dy) / 900); }
      return l;
    }
    function arch(x, y, grow) { // dans l'ouverture ?
      var hw = aw / 2 + grow, dx = Math.abs(x - ax);
      if (dx > hw || y > floor) return false;
      var top = atop + hw * 0.62;
      return y > top || Math.pow(dx / hw, 2) + Math.pow((top - y) / (hw * 0.62 + grow), 2) < 1;
    }
    var wall = paint(w, H, function (x, y) {
      if (arch(x, y, 0)) return 0;
      var ring = arch(x, y, 9), row, col, bx, by, bw = 18, bh = 9;
      if (ring) { // claveaux de l'arche
        var a = Math.atan2(y - (atop + aw * 0.31), x - ax);
        row = y > atop + aw * 0.31 ? y / 11 | 0 : 90 + Math.floor(a * 6); by = y > atop + aw * 0.31 ? y % 11 : (a * 6 - Math.floor(a * 6)) * 11; bx = 5; col = 0;
      } else { row = y / bh | 0; bx = (x + (row & 1) * 9) % bw; col = (x + (row & 1) * 9) / bw | 0; by = y % bh; }
      var v = light(x, y) + (n(col * 3.7 + row * 1.3, row * 2.9) - 0.5) * 0.16 + (n2(x * 0.45, y * 0.45) - 0.5) * 0.14 + (ring ? 0.1 : 0);
      if (by < 1 || bx < 1) v *= 0.45; else if (by < 2) v += 0.09; else if (by > (ring ? 9 : 7)) v -= 0.07;
      return ramp(stone, v, x, y);
    });
    // au fond de l'arche : la caverne et ses coulees de lave
    var deep = sky(aw + 60, floor, ['#12081c', '#1e0c26', '#3a1430', '#7a2430', '#c84a24', '#ff9a34', '#ffd070'], [0, 0.3, 0.48, 0.64, 0.8, 0.92, 1]);
    var spikes = paint(aw + 60, floor, function (x, y) {
      var a = n(x * 0.09, 1) * 46 + n(x * 0.5, 2) * 8, b = floor - n(x * 0.07, 5) * 60 - n(x * 0.4, 8) * 7 + 10;
      if (y < atop - 6 + a) return ramp(inks(['#1a0c24', '#2c1230', '#4a1c34']), (y - atop) / 60 + n(x, y) * 0.2, x, y);
      if (y > b) return ramp(inks(['#8a2c2a', '#581c2c', '#30122a', '#1c0c22']), (y - b) / 40 + n(x * 0.6, y * 0.4) * 0.3, x, y);
      return 0;
    });
    // sol de grandes dalles, puis la riviere de lave
    var fh = H - floor, slab = paint(w, 16, function (x, y) {
      var v = 0.34 + light(x, floor) * 0.7 - y * 0.026 + (n(x * 0.3, y * 0.5) - 0.5) * 0.2;
      if (y === 0) v += 0.24; if (y > 3 && (x + (y > 9 ? 15 : 0)) % 30 === 0 || y === 9) v -= 0.3;
      if (y > 12) v += 0.18;
      return ramp(stone, v, x, y);
    });
    var hot = inks(['#7a1a1c', '#b83018', '#e85a1a', '#ff8a24', '#ffb83c', '#ffe27c', '#fffbd0']), lw = 256, lava = [];
    for (var k = 0; k < 4; k++) lava.push(paint(lw, fh, (function (k) {
      return function (x, y) {
        // raccord : les derniers points glissent vers ceux d'avant le premier
        function at(x) { return n(x * 0.045 + 20 + k * 0.1, y * 0.13 + 20) * 0.72 + n2(x * 0.15 + 40, y * 0.34 + 40 + k * 0.25) * 0.36; }
        var f = clamp((x - lw + 48) / 48, 0, 1), v = at(x) * (1 - f) + at(x - lw) * f;
        return ramp(hot, v * 1.25 - 0.16 + Math.max(0, 0.5 - y / 14) * 0.6, x, y);
      };
    })(k)));
    var flames = lamps.map(function () { return fire(13, 22, FLAME, 0.085); }), aura = glow(46, '#ff9a3a'), hearth = fire(34, 34, FLAME, 0.055), big = glow(80, '#ff7a24');
    var bracket = art(['.ddddddd.', 'dllmmmmmd', '.dlmmmmd.', '..dmmmd..', '...dmd...', '...dmd...', '...dmd...', '....d....'], { d: '#20141c', m: '#5c4650', l: '#c08a5a' });
    // panoplies accrochees au mur (dessins originaux)
    var blade = art(['...w...', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', '..wsw..', 'gg.g.gg', '.ggggg.', '...b...', '...b...', '...b...', '..ggg..'], { w: '#dfe8ff', s: '#8a96c8', g: '#e8b040', b: '#6a3a3c' });
    var shield = art(['..gggggggggg..', '.gbbbbllbbbbg.', 'gbbbbbllbbbbbg', 'gbbyyyyyyyybbg', 'gbbbywwwwybbbg', 'gbbbbywwybbbbg', 'gbbbbbyybbbbbg', 'gbbbbbyybbbbbg', 'gbbbbywwybbbbg', 'gbbbywyywybbbg', 'gbbyyyyyyyybbg', '.gbbbbbbbbbbg.', '.gbbbbbbbbbbg.', '..gbbbbbbbbg..', '...gbbbbbbg...', '....gbbbbg....', '.....gggg.....'], { g: '#e8b040', b: '#38509c', l: '#6d8cd8', y: '#ffd860', w: '#fff4d0' });
    var axe = art(['..ww...ww..', '.wss.b.ssw.', 'wsss.b.sssw', 'wssssbssssw', 'wsss.b.sssw', '.wss.b.ssw.', '..ww.b.ww..', '.....b.....', '.....b.....', '.....b.....', '.....b.....', '.....b.....', '.....b.....', '.....g.....'], { w: '#e8eeff', s: '#8c98c4', b: '#7a4a3c', g: '#e8b040' });
    var anvil = art(['kkkkkkkkkkkkkkkkkkkkkk....', 'mllllllllllllllllllllmmk..', 'mmmmmmmmmmmmmmmmmmmmmmmmmk', '.kmmmmmmmmmmmmmmmmmmmkkk..', '...kkkmmmmmmmmmmkkkk......', '......kmmmmmmmmk..........', '......kmmmmmmmmk..........', '.....kmmmmmmmmmmk.........', '...kkmmmmmmmmmmmmkk.......', '..kmmmmmmmmmmmmmmmmk......', '..kkkkkkkkkkkkkkkkkk......'], { k: '#17101f', m: '#4d4466', l: '#9c90bc' });
    var embers = [];
    for (k = 0; k < 54; k++) embers.push([r(), r(), 6 + r() * 9, 3 + r() * 9, r() * 6]);
    function hammer(x, t) { // marteau-pilon : monte lentement, tombe, etincelles
      var per = 2.6, hit = Math.floor((t + 0.52) / per), p = (t + 0.52) % per / per, up = p < 0.16 ? 0 : p < 0.84 ? Math.sin((p - 0.16) / 0.68 * Math.PI / 2) : 1 - Math.pow((p - 0.84) / 0.16, 2);
      var ay = floor - anvil.h + 1, hy = ay - 3 - up * 42, q = p * per;
      rect('#1b1226', x - 4, -2, 9, hy - 14); rect('#54425e', x - 3, -2, 6, hy - 14); rect('#a07c74', x - 3, -2, 1, hy - 14);
      for (var i = 0; i < 9; i++) rect('#2c2036', x - 3, hy - 22 - i * 10, 6, 1);
      rect('#17101f', x - 14, hy - 18, 28, 18); rect('#5e5270', x - 13, hy - 17, 26, 16); rect('#8f82a4', x - 13, hy - 17, 26, 2); rect('#c9a27c', x - 13, hy - 17, 2, 16); rect('#3a3050', x + 9, hy - 15, 4, 14);
      rect('#e8b040', x - 6, hy - 12, 12, 1); rect('#e8b040', x - 6, hy - 6, 12, 1); rect('#e8b040', x - 1, hy - 11, 2, 5);
      put(anvil, x - 11, ay);
      var heat = Math.max(0.25, 1 - q / 2.2); // la lame chauffee a blanc
      rect(heat > 0.7 ? '#fffbd0' : heat > 0.45 ? '#ffc048' : '#f0641e', x - 9, ay - 2, 22, 2);
      if (q < 1.1) {
        var s = rnd(hit * 77 + 5);
        for (i = 0; i < 30; i++) {
          var an = -Math.PI * (0.08 + s() * 0.84), v = 40 + s() * 90, dx = Math.cos(an) * v * q, dy = Math.sin(an) * v * q + 130 * q * q, life = 0.35 + s() * 0.75;
          if (q < life) rect(q < life * 0.4 ? '#fffbd0' : q < life * 0.7 ? '#ffc048' : '#e0561c', x + dx, ay - 3 + dy, s() > 0.6 ? 2 : 1, 1);
        }
        if (q < 0.12) { cx.globalAlpha = 1 - q * 8; put(big, x - 80, ay - 82); cx.globalAlpha = 1; }
      }
    }
    function chain(x, len, t, o) {
      for (var i = 0; i < len; i += 7) {
        var dx = Math.sin(t * 0.9 + o) * i * i * 0.0016;
        rect('#17101f', x + dx - 2, i, 5, 6); rect('#7c6a80', x + dx - 1, i + 1, 3, 4); rect('#17101f', x + dx, i + 2, 1, 2); rect('#17101f', x + dx - 1, i + 5, 3, 3); rect('#54445e', x + dx, i + 5, 1, 3);
      }
    }
    return function (t, px, py) {
      var ox = -M + px * 5, bx = ax - (aw + 60) / 2 - M + px * 2;
      rect('#0c0818', 0, 0, W, H);
      put(deep, bx, 0);
      // coulees de lave au loin
      [[0.3, 5], [0.62, 8], [0.78, 3]].forEach(function (f, i) {
        var x = bx + f[0] * (aw + 60), y0 = atop + 26 + i * 9;
        for (var y = y0; y < floor; y += 2) {
          var ww = f[1] + Math.sin(y * 0.13 - t * 5 + i) * 1.2 + (y - y0) * 0.02, xx = x + Math.sin(y * 0.05 + i) * 2 - ww / 2;
          rect('#b83018', xx - 1, y, Math.round(ww) + 2, 2); rect('#ff8a24', xx, y, Math.round(ww), 2);
          rect(((y * 7 - Math.floor(t * 60)) % 23 + 23) % 23 < 7 ? '#fffbd0' : '#ffc048', xx + ww * 0.25, y, Math.max(1, Math.round(ww * 0.45)), 2);
        }
      });
      put(spikes, bx - px, 0);
      put(wall, ox, 0);
      if (W > 220) {
        [[0.135, 0.36], [0.865, 0.36]].forEach(function (p) {
          var x = w * p[0] + ox, y = H * p[1];
          cx.save(); cx.translate(Math.round(x), Math.round(y)); cx.rotate(0.62); cx.drawImage(blade.c, -3, -13); cx.rotate(-1.24); cx.drawImage(blade.c, -3, -13); cx.restore();
          put(shield, x - 7, y - 8);
        });
        put(axe, w * 0.28 + ox - 5, H * 0.42); put(axe, w * 0.72 + ox - 5, H * 0.42);
      }
      lamps.forEach(function (l, i) {
        var x = l[0] + ox, y = l[1], f = 0.55 + Math.sin(t * 9 + i * 2) * 0.05 + Math.sin(t * 23 + i) * 0.05;
        cx.globalAlpha = f; put(aura, x - 46, y - 54); cx.globalAlpha = 1;
        put(bracket, x - 4, y); flames[i](x, y + 3, t);
      });
      chain(w * 0.32 + ox, H * 0.2, t, 1); chain(w * 0.68 + ox, H * 0.26, t, 4); chain(w * 0.03 + ox, H * 0.24, t, 2);
      // la lave
      var ph = Math.floor(t * 2.2) % 4, off = -(t * 9 % lw);
      for (var x = off; x < W; x += lw) put(lava[ph], x, floor + 11);
      put(slab, ox, floor);
      var hx = W < 220 ? W * 0.2 : w * 0.105 + ox;
      if (W >= 220) { // le foyer, a droite
        var fx = w * 0.9 + ox;
        rect('#17101f', fx - 26, floor - 42, 52, 42); rect('#4b2f4e', fx - 24, floor - 40, 48, 40); rect('#6e4654', fx - 24, floor - 40, 48, 3); rect('#2a1830', fx - 18, floor - 30, 36, 30);
        for (var i = 0; i < 6; i++) rect('#332142', fx - 24 + (i * 17) % 44, floor - 35 + i * 6, 6, 1);
        rect('#3a1016', fx - 17, floor - 29, 34, 29);
        hearth(fx, floor, t); cx.globalAlpha = 0.6 + Math.sin(t * 11) * 0.06; put(big, fx - 80, floor - 92); cx.globalAlpha = 1;
      }
      hammer(hx, t);
      embers.forEach(function (e) {
        var life = (t / e[2] + e[0]) % 1, xx = e[1] * W + Math.sin(t * 1.1 + e[4]) * e[3], yy = floor + 20 - life * H * 0.9;
        rect(life < 0.35 ? '#ffe27c' : life < 0.65 ? '#ff8a24' : '#a03020', xx, yy, 1, 1);
      });
      for (i = 0; i < 5; i++) { // bulles
        var bt = (t * 0.5 + i * 0.37) % 1, bbx = (i * 97 + Math.floor(t * 0.5 + i * 0.37) * 61) % W;
        if (bt < 0.5) rect('#fffbd0', bbx - bt * 5, floor + 17 + i % 3 * 6 - bt * 3, 2 + bt * 8, 1 + (bt * 5 | 0));
      }
    };
  };

  // ---------------------------------------------------------------- la source enchantee
  scenes.fusions = function () {
    var M = 16, w = W + M * 2, r = rnd(19), n = noise(12), ground = Math.round(H * 0.74);
    var night = sky(W, H, ['#04101e', '#07202f', '#0c3a47', '#155a5c', '#2a806f', '#4fa884'], [0, 0.18, 0.36, 0.54, 0.7, 0.8]);
    function trunks(count, wide, cols, seed, light) {
      var rr = rnd(seed), list = [], c = inks(cols);
      for (var i = 0; i < count; i++) list.push([(i + 0.2 + rr() * 0.6) / count * w, wide * (0.6 + rr() * 0.8), (rr() - 0.5) * 0.12, rr() * 90]);
      var row = -1, at; // milieu et demi-largeur de chaque tronc sur la ligne en cours
      return paint(w, H, function (x, y) {
        if (y >= ground + 8) return 0;
        if (y !== row) {
          row = y;
          at = list.map(function (b) { return [b[0] + (y - H / 2) * b[2] + (n(y * 0.03, b[3]) - 0.5) * 14, b[1] / 2 + Math.pow(clamp((y - ground + 40) / 46, 0, 1.2), 3) * b[1] * 1.3, b[3]]; });
        }
        for (var i = at.length - 1; i >= 0; i--) {
          var b = at[i], d = (x - b[0]) / b[1];
          if (Math.abs(d) < 1.15 && Math.abs(d) < 1 + (n(x * 0.4 + b[2], y * 0.12) - 0.5) * 0.3) return ramp(c, light - d * 0.36 + (n(x * 0.5 + b[2], y * 0.07) - 0.5) * 0.7, x, y);
        }
        return 0;
      });
    }
    var t1 = trunks(Math.max(5, w / 34 | 0), 9, ['#2f8674', '#24705f', '#1b5c58', '#16504f'], 3, 0.5);
    var t2 = trunks(Math.max(3, w / 70 | 0), 19, ['#2a7a66', '#165048', '#0f3c3c', '#0a2c32', '#072229'], 8, 0.62);
    // deux grands troncs au premier plan
    function giant(tw, flip) {
      var bark = inks(['#7fd8a8', '#2f8a70', '#155048', '#0c3238', '#071f2a', '#04141e']);
      return paint(tw, H, function (x, y) {
        var u = flip ? tw - 1 - x : x, k = y / H, edge = tw * 0.5 - Math.sin(k * 3) * tw * 0.12 + Math.pow(clamp((y - ground + 70) / 90, 0, 1.4), 2) * tw * 0.23 + (n(y * 0.05, 5) - 0.5) * 9;
        if (u > edge) return 0;
        var v = 0.12 + (edge - u) / 26 + (n(u * 0.35 + y * 0.03, y * 0.05) - 0.5) * 0.6;
        return ramp(bark, v, x, y);
      });
    }
    var gw = Math.round(clamp(w * 0.2, 46, 110)), g1 = giant(gw, false), g2 = giant(gw, true);
    var leaves = [];
    for (var i = 0; i < w / 7; i++) leaves.push([r() * w, -6 + r() * 20 + Math.pow(Math.abs(r() - 0.5) * 2, 2) * 6, 9 + r() * 13, r() * 8]);
    var canopy = blobs(w, 58, leaves, ['#031019', '#06202a', '#0b3a3c', '#146052', '#2c9470'], { seed: 23, grain: 0.42, freq: 0.34, jag: 6, lx: 0.1, ly: 0.75, bias: -0.1 });
    var moss = inks(['#74dc9a', '#38a474', '#1f7a5e', '#13564c', '#0c3a3c', '#08262e']), water = inks(['#d0fff4', '#7ff0e0', '#3cc8cc', '#2496b0', '#1a6c92', '#154e76']);
    var soil = paint(w, H - ground + 14, function (x, y) {
      var top = 6 + Math.sin(x * 0.03) * 3 + n(x * 0.12, 2) * 5;
      if (y < top) return 0;
      return ramp(moss, (y - top) / 64 + (n(x * 0.12, y * 0.3) - 0.5) * 0.6 + (y - top < 2 ? -0.2 : 0.1), x, y);
    });
    // la source
    var pw = Math.round(Math.min(w * 0.62, 330)), ph = Math.round(H * 0.17), pond = paint(pw, ph, function (x, y) {
      var dx = (x - pw / 2) / (pw / 2), dy = (y - ph / 2) / (ph / 2), d = Math.sqrt(dx * dx + dy * dy) + (n(x * 0.08, y * 0.1) - 0.5) * 0.12;
      if (d > 1) return 0;
      if (d > 0.965) return ink('#b4f8d8');
      return ramp(water, Math.pow(d, 1.6) * 0.95 + (n(x * 0.1, y * 0.5) - 0.5) * 0.3, x, y);
    });
    var cap = ['....hhhhh....', '..hhlllllhh..', '.hllwllllllh.', 'hllwwllwlllmh', 'hllllllwwllmh', 'hmlllllllmmmh', '.hhmmmmmmmhh.', '...ddsssdd...', '....sssss....', '....ssss.....', '....sssss....'];
    var tints = [{ h: '#0c4a5c', l: '#48e0e0', w: '#e8fffc', m: '#2494a8', d: '#0c3a48', s: '#b0e8d8' }, { h: '#521a5e', l: '#f07ae0', w: '#fff0fc', m: '#a83ca4', d: '#38124a', s: '#e0c0e8' }, { h: '#1a3a7a', l: '#7ab0ff', w: '#f0f8ff', m: '#3c64c4', d: '#142a5a', s: '#c0d4f0' }];
    var caps = tints.map(function (p) { return art(cap, p); }), glows = [glow(26, '#48e0e0'), glow(26, '#f07ae0'), glow(26, '#7ab0ff')];
    var shrooms = [];
    [[0.17, 4], [0.2, 9], [0.145, 15], [0.8, 3], [0.835, 12], [0.86, 6], [0.3, 1], [0.7, 0]].forEach(function (p, i) { shrooms.push([p[0] * w, ground + p[1] + 4, i % 3, r() * 6]); });
    var spots = glow(5, '#d8ff9a'), dot = glow(3, '#f8ffd0'), flies = [];
    for (i = 0; i < 30; i++) flies.push([r() * W, H * (0.25 + r() * 0.55), 10 + r() * 24, 6 + r() * 16, r() * TAU, 0.2 + r() * 0.5]);
    var sparks = [];
    for (i = 0; i < 34; i++) sparks.push([(r() - 0.5) * pw * 0.8, r(), 3 + r() * 4, r() * 6]);
    var ray = paint(70, H, function (x, y) { var c = 18 + y * 0.13, d = Math.abs(x - c) / (9 + y * 0.075), a = d < 1 ? Math.round((1 - d) * (1 - y / H * 0.85) * 7 + th(x, y) * 0.8) / 7 : 0; return a > 0 ? ((clamp(a * 170, 0, 170) << 24) | (ink('#9af0c8') & 0xffffff)) >>> 0 : 0; });
    var halo = glow(30, '#fff0a0'), orbs = [glow(9, '#ff5a7a'), glow(9, '#5aa8ff')], pillar = paint(30, 40, function (x, y) {
      var base = y > 33 || y < 5, half = base ? 14 : 10, d = (x - 14.5) / half;
      if (Math.abs(d) > 1) return 0;
      var v = 0.35 + d * 0.4 + (n(x * 0.5, y * 0.5) - 0.5) * 0.5 + (y % 9 === 0 ? 0.25 : 0);
      if (y < 2 || (y > 33 && y < 35)) v = 0.05;
      return ramp(n(x * 0.4, y * 0.3 + 30) > 0.66 ? inks(['#74dc9a', '#2f8a68', '#155048']) : inks(['#c8e8dc', '#7fb0b0', '#4a7c88', '#2c5468', '#1a3448']), v, x, y);
    });
    return function (t, px, py) {
      cx.drawImage(night.c, 0, 0);
      cx.globalAlpha = 0.3 + Math.sin(t * 0.4) * 0.08;
      put(t1, -M + px * 2, 0);
      cx.globalAlpha = 1; put(t1, -M + px * 2, 0);
      [0.2, 0.42, 0.66].forEach(function (f, i) { cx.globalAlpha = 0.3 + Math.sin(t * 0.35 + i * 2) * 0.16; put(ray, f * W + px * 3, 0); });
      cx.globalAlpha = 1;
      mist(ground - 34, 22, 5, t, 0.16); put(t2, -M + px * 5, 0); mist(ground - 14, 18, 9, t, 0.2);
      put(soil, -M + px * 7, ground - 8);
      var pcx = W / 2 + px * 7, pcy = ground + 4;
      put(pond, pcx - pw / 2, pcy);
      for (var i = 0; i < 4; i++) { // rides
        var k = (t * 0.22 + i / 4) % 1, rw = k * pw * 0.46, rh = k * ph * 0.42;
        cx.globalAlpha = 1 - k;
        for (var a = 0; a < 40; a++) { var an = a / 40 * TAU; rect('#e8fffa', pcx + Math.cos(an) * rw, pcy + ph / 2 + Math.sin(an) * rh, 2, 1); }
      }
      cx.globalAlpha = 1;
      sparks.forEach(function (s) {
        var k = (t / s[2] + s[1]) % 1, x = pcx + s[0] + Math.sin(t * 1.3 + s[3]) * 5, y = pcy + ph / 2 - k * H * 0.42;
        if (k < 0.85) { rect(k < 0.5 ? '#ffffff' : '#8ff4e4', x, y, 1, 1); if (Math.sin(t * 7 + s[3]) > 0.4) { rect('#c8fff4', x - 1, y, 3, 1); rect('#c8fff4', x, y - 1, 1, 3); } }
      });
      shrooms.forEach(function (s) {
        var x = s[0] - M + px * 8, a = 0.55 + Math.sin(t * 1.1 + s[3]) * 0.25;
        cx.globalAlpha = a; put(glows[s[2]], x - 26, s[1] - 32); cx.globalAlpha = 1; put(caps[s[2]], x - 6, s[1] - 11);
      });
      // l'autel : deux lumieres tournent, se rejoignent, une etoile nait
      var axx = (W < 220 ? 0.5 : 0.76) * W + px * 7, ay = ground + 2, c = t % 7, merge = c < 4.4 ? 1 : c < 5 ? 1 - (c - 4.4) / 0.6 : 0, rad = 17 * merge, sp = t * (c < 4.4 ? 2.2 : 2.2 + (c - 4.4) * 6), oy = ay - 62 + Math.sin(t * 1.4) * 2;
      if (W >= 220) {
        var e;
        put(pillar, axx - 15, ay - 36);
        if (c < 5) orbs.forEach(function (o, i) {
          var q = sp + i * Math.PI, x = axx + Math.cos(q) * rad, y = oy + Math.sin(q) * rad * 0.45;
          for (var e = 1; e < 6; e++) rect(i ? '#5aa8ff' : '#ff5a7a', axx + Math.cos(q - e * 0.14) * rad, oy + Math.sin(q - e * 0.14) * rad * 0.45, e < 3 ? 2 : 1, 1);
          put(o, x - 9, y - 9); rect('#ffffff', x - 1, y - 1, 3, 3);
        }); else {
          var f = c - 5, z = f < 0.3 ? f / 0.3 : f > 1.6 ? Math.max(0, 1 - (f - 1.6) / 0.4) : 1, len = Math.round(9 * z + Math.sin(t * 8));
          cx.globalAlpha = z; put(halo, axx - 30, oy - 30); cx.globalAlpha = 1;
          for (e = 0; e <= len; e++) { var th2 = Math.max(0, Math.round((1 - e / Math.max(1, len)) * 2)); rect('#fff6b0', axx - th2, oy - e, th2 * 2 + 1, 1); rect('#fff6b0', axx - th2, oy + e, th2 * 2 + 1, 1); rect('#ffd84a', axx - e, oy - th2, 1, th2 * 2 + 1); rect('#ffd84a', axx + e, oy - th2, 1, th2 * 2 + 1); }
          if (f < 0.9) for (e = 0; e < 16; e++) { an = e / 16 * TAU; rect('#fff6b0', axx + Math.cos(an) * f * 44, oy + Math.sin(an) * f * 44, 1, 1); }
        }
      }
      put(g1, -M - 8 + px * 12, 0); put(g2, W + M + 8 - gw + px * 12, 0);
      put(canopy, -M + px * 9, -6 + Math.sin(t * 0.5) * 1);
      for (i = 0; i < 9; i++) { // lianes
        var lx = (i * 0.123 + 0.03) * W + px * 10, len2 = 26 + (i * 37) % 40;
        for (var y = 30; y < 30 + len2; y++) { var s2 = Math.sin(t * 0.8 + i + y * 0.03) * (y - 30) * 0.05; rect(y % 6 < 2 ? '#2c9470' : '#0f4a44', lx + s2, y, y % 6 === 0 ? 3 : 1, 1); }
      }
      flies.forEach(function (f, i) {
        var x = f[0] + Math.sin(t * f[5] + f[4]) * f[2] + Math.sin(t * f[5] * 2.3) * 4, y = f[1] + Math.cos(t * f[5] * 1.4 + f[4]) * f[3], a = Math.sin(t * 1.8 + f[4] * 3);
        if (a < -0.3) return;
        cx.globalAlpha = clamp(a + 0.4, 0, 1); put(i % 2 ? spots : dot, x - (i % 2 ? 5 : 3), y - (i % 2 ? 5 : 3)); rect('#ffffe0', x, y, 1, 1); cx.globalAlpha = 1;
      });
    };
    function mist(y, h, v, t, a) {
      if (!mist.l) mist.l = paint(512, 26, function (x, y) { var q = x / 512 * TAU, f = n(Math.cos(q) * 6 + 30, Math.sin(q) * 6 + y * 0.12 + 30), e = 1 - Math.abs(y - 13) / 13; return f * e * 1.1 - 0.12 > th(x, y) ? ink('#bff4dc') : 0; });
      cx.globalAlpha = a;
      for (var x = -(t * v % 512); x < W; x += 512) put(mist.l, x, y);
      cx.globalAlpha = 1;
    }
  };

  // ---------------------------------------------------------------- les iles du ciel (personnages venus d'autres mondes)
  scenes.chars = function () {
    var M = 16, w = W + M * 2, r = rnd(43), small = W < 220;
    var ciel = sky(W, H, ['#1f5fc0', '#3f8ee0', '#74bcf2', '#aee2fa', '#e4f7ff', '#ffffff'], [0, 0.28, 0.5, 0.68, 0.84, 1]);
    // une ile : herbe dessus, roche en pointe dessous, un arbre, une maison ou un passage
    function island(iw, ih, seed, what) {
      var n = noise(seed), top = 34, rr = rnd(seed), rock = inks(['#f0d0a8', '#c99a7c', '#a07066', '#74505c', '#4c3850']), grass = inks(['#d4f58a', '#8fdc5c', '#54b850', '#2f8f4c', '#1f6c48']);
      var body = paint(iw, top + ih, function (x, y) {
        var u = (x - iw / 2) / (iw / 2), e = 1 - u * u;
        if (e <= 0) return 0;
        var up = top + 5 - Math.sqrt(e) * 5 + (n(x * 0.2, 1) - 0.5) * 2, lip = top + 5 + Math.sqrt(e) * 4 + n(x * 0.45, 4) * 6;
        var down = top + 6 + Math.pow(e, 0.7) * ih * (0.45 + n(x * 0.13, 9) * 0.6);
        if (y < up) return 0;
        if (y < lip) return ramp(grass, (y - up) / (lip - up) * 0.75 + (n(x * 0.5, y * 0.8) - 0.5) * 0.4 + u * 0.1, x, y);
        if (y > down) return 0;
        return ramp(rock, 0.42 + u * 0.42 + (n(x * 0.24, y * 0.12) - 0.5) * 0.9 + (y - top) / ih * 0.16 - (y - lip < 2 ? -0.35 : 0), x, y);
      });
      var g = body.g, tx = iw * (what === 'home' ? 0.24 : 0.36);
      if (what !== 'arch') tree(g, tx, top + 3, 15 + rr() * 6, seed);
      if (iw > 70) tree(g, iw * 0.78, top + 4, 11, seed + 3);
      if (what === 'home') home(g, iw * 0.54 | 0, top + 4);
      if (what === 'arch') arch(g, iw * 0.5 | 0, top + 4);
      for (var i = 0; i < iw / 5; i++) { var fx = iw * (0.12 + rr() * 0.76) | 0, fy = top + 2 + rr() * 4 | 0; g.fillStyle = ['#ffffff', '#ffd84a', '#ff9ac0'][i % 3]; g.fillRect(fx, fy, 1, 1); }
      return { l: body, top: top };
    }
    function tree(g, x, y, s, seed) {
      var rr = rnd(seed + 50), list = [];
      for (var i = 0; i < 8; i++) list.push([s + (rr() - 0.5) * s, s * 0.8 + (rr() - 0.5) * s * 0.7, s * (0.34 + rr() * 0.22), rr() * 3]);
      var c = blobs(s * 2, s * 1.7 | 0, list, ['#1f6c48', '#2f8f4c', '#54b850', '#9ae060', '#e2f890'], { seed: seed, grain: 0.5, freq: 0.6, jag: 2 });
      g.fillStyle = '#74505c'; g.fillRect(x - 1 | 0, y - s * 0.7 | 0, 3, s * 0.7 | 0); g.fillStyle = '#c99a7c'; g.fillRect(x - 1 | 0, y - s * 0.7 | 0, 1, s * 0.7 | 0);
      g.drawImage(c.c, x - s | 0, y - s * 2 | 0);
    }
    function home(g, x, y) {
      g.fillStyle = '#fff0d0'; g.fillRect(x - 9, y - 12, 18, 12); g.fillStyle = '#d8b48c'; g.fillRect(x + 3, y - 12, 6, 12);
      for (var i = 0; i < 9; i++) { g.fillStyle = '#c84a48'; g.fillRect(x - 3 - i, y - 21 + i, 6 + i * 2, 1); g.fillStyle = '#ff8068'; g.fillRect(x - 3 - i, y - 21 + i, 3 + i, 1); }
      g.fillStyle = '#6a3a3c'; g.fillRect(x - 5, y - 7, 5, 7); g.fillStyle = '#58b0ee'; g.fillRect(x + 3, y - 8, 3, 3);
      g.fillStyle = '#8a5a58'; g.fillRect(x + 4, y - 23, 3, 5);
    }
    function arch(g, x, y) { // un passage entre les mondes
      var c = ['#fff4dc', '#cfc0c8', '#8f88a8', '#625c84'];
      for (var yy = 0; yy < 27; yy++) for (var xx = -13; xx <= 13; xx++) {
        var d = Math.sqrt(xx * xx + Math.pow(Math.min(0, yy - 13), 2)), inn = yy < 13 ? d : Math.abs(xx);
        if (inn > 13 || inn < 8.4) continue;
        g.fillStyle = c[clamp(Math.round((xx + 13) / 26 * 2.4 + ((yy + (xx > 0 ? 3 : 0)) % 6 === 0 ? 1 : 0)), 0, 3)]; g.fillRect(x + xx, y - 27 + yy, 1, 1);
      }
    }
    var isles = small
      ? [[0.5, 0.2, 74, 40, 21, 'arch', 1.0, 0.7], [0.16, 0.5, 50, 28, 33, 'tree', 1.5, 0.5], [0.86, 0.62, 58, 34, 45, 'home', 2, 0.9]]
      : [[0.36, 0.28, 46, 24, 12, 'tree', 0.6, 0.5], [0.655, 0.2, 40, 20, 15, 'tree', 0.5, 0.7], [0.115, 0.4, 112, 58, 21, 'home', 1.6, 0.42],
        [0.885, 0.36, 104, 60, 33, 'arch', 1.6, 0.5], [0.23, 0.74, 60, 32, 45, 'tree', 2.6, 0.62], [0.79, 0.78, 66, 34, 57, 'tree', 2.6, 0.55]];
    isles = isles.map(function (i) { return { i: island(i[2], i[3], i[4], i[5]), x: i[0], y: i[1], d: i[6], v: i[7], w: i[2], what: i[5] }; });
    var white = ['#8fc0ee', '#b8dcf8', '#dcf0fe', '#ffffff', '#ffffff'], far = clouds(6, H * 0.08, H * 0.5, white, { seed: 5, size: 70, v: 1.5, depth: 1 });
    // mer de nuages : trois bandes
    var seas = [0, 1, 2].map(function (k) {
      var list = [], hh = 74, tw = 384;
      for (var i = 0; i < 26; i++) { var x = (i + r() * 0.7) / 26 * tw, rad = 13 + r() * 15 + k * 3, y = 44 + r() * 10; [x, x - tw, x + tw].forEach(function (q) { list.push([q, y, rad, 0]); }); }
      var cols = [['#8cc4f0', '#b4dcf8', '#d8eefc', '#f2faff'], ['#9fcff4', '#c8e6fa', '#eaf6fe', '#ffffff'], ['#a8d4f6', '#d6ecfc', '#f8fcff', '#ffffff']][k];
      var l = blobs(tw, hh, list, cols, { seed: 60 + k, grain: 0.16 });
      l.g.globalCompositeOperation = 'destination-over'; l.g.fillStyle = cols[1]; l.g.fillRect(0, 48, tw, hh); l.g.globalCompositeOperation = 'source-over';
      return l;
    });
    var band = inks(['#a07cf0', '#5c9cff', '#5ce0a0', '#fff07a', '#ffb060', '#ff7a7a']), bow = paint(W, H * 0.7, function (x, y) {
      var d = Math.sqrt(Math.pow(x - W * 0.5, 2) + Math.pow(y - H * 0.86, 2)) - Math.min(W * 0.42, H * 0.7), b = Math.floor(d / 4);
      return b < 0 || b > 5 || y / (H * 0.7) - 0.62 > th(x, y) * 0.36 ? 0 : ((74 << 24) | (band[b] & 0xffffff)) >>> 0;
    });
    var gore = [inks(['#ff9a7a', '#e8504c', '#a02c48']), inks(['#fffbe8', '#ffe0a8', '#d89a78'])], ball = paint(32, 44, function (x, y) {
      var dx = (x - 15.5) / 15.5, dy = (y - 16) / 16;
      if (y < 32 && dx * dx + dy * dy < 1) { var s = Math.floor((Math.asin(clamp(dx / Math.sqrt(Math.max(0.01, 1 - dy * dy)), -1, 1)) / Math.PI + 0.5) * 6); return ramp(gore[s % 2], 0.2 + dx * 0.45 + dy * 0.3, x, y); }
      if (y >= 31 && y < 37 && (x === 9 + ((y - 31) / 2 | 0) || x === 22 - ((y - 31) / 2 | 0))) return ink('#7a5a58');
      if (y >= 37 && x > 10 && x < 21) return ink(y === 37 ? '#f0c888' : (x + y) % 2 ? '#b07848' : '#8a5838');
      return 0;
    });
    var flock = birds('#ffffff', H * 0.3, 8), flock2 = birds('#3f6ea8', H * 0.18, 18), motes = [];
    for (var i = 0; i < 26; i++) motes.push([r(), r(), 8 + r() * 10, r() * 6]);
    function fall(x, y, len, t) { // cascade qui se perd dans les nuages
      for (var k = 0; k < len; k += 2) {
        cx.globalAlpha = Math.min(1, (1 - k / len) * 1.6); rect('#bfeaff', x, y + k, 3 + k * 0.03, 2);
        if ((k * 7 + Math.floor(t * 40)) % 13 < 5) rect('#ffffff', x + k * 5 % 3, y + k, 1, 3);
      }
      cx.globalAlpha = 1;
    }
    return function (t, px, py) {
      cx.drawImage(ciel.c, 0, 0); put(bow, px, py); far(t, px); flock2(t * 0.8 + 30);
      function sea(k, y, v, d) { for (var x = -(t * v % 384) + px * d - 20; x < W; x += 384) put(seas[k], x, y + Math.sin(t * 0.4 + k) * 1.5); }
      isles.forEach(function (o, k) {
        var q, s;
        if (k === (small ? 1 : 2)) sea(0, H * 0.7, 2, 3);
        if (k === (small ? 2 : 4)) { sea(1, H * 0.78, 4, 6); if (!small) put(ball, W * 0.68 - t * 1.6 % (W * 0.5) + px * 4, H * 0.44 + Math.sin(t * 0.5) * 5); }
        var x = o.x * W - o.w / 2 + px * o.d * 4, y = o.y * H - o.i.top + Math.sin(t * o.v + k * 1.7) * 3 + py * o.d * 1.5;
        if (o.what === 'arch') for (q = 0; q < 26; q++) { // l'interieur du passage
          var hw = q < 13 ? Math.sqrt(Math.max(0, 72 - Math.pow(12 - q, 2))) : 8;
          for (s = -hw; s < hw; s += 1) { var v = Math.sin(s * 0.5 + t * 2 + q * 0.3) + Math.sin(q * 0.6 - t * 3); rect(v > 0.9 ? '#ffffff' : v > 0 ? '#a8f0ff' : '#7a8cff', x + (o.w * 0.5 | 0) + s, y + o.i.top - 22 + q, 1, 1); }
        }
        put(o.i.l, x, y);
        if (o.w > 90) fall(x + o.w * 0.86, y + o.i.top + 9, 74, t);
        if (o.what === 'home') for (q = 0; q < 5; q++) { s = (t * 0.35 + q / 5) % 1; cx.globalAlpha = 0.8 * (1 - s); rect('#ffffff', x + o.w * 0.54 + 4 + Math.sin(s * 6 + q) * 2 + s * 5, y + o.i.top - 20 - s * 18, 2 + s * 3, 2 + s * 2); cx.globalAlpha = 1; }
      });
      flock(t);
      sea(2, H * 0.88, 7, 10);
      motes.forEach(function (m) { var k = (t / m[2] + m[0]) % 1; rect('#ffffff', (m[1] * W + k * 40) % W, H * (0.95 - k * 0.8), 1, 1); });
    };
  };
  // ---------------------------------------------------------------- le monde des tenebres
  scenes.foes = function () {
    var M = 14, w = W + M * 2, r = rnd(53), small = W < 220, ground = Math.round(H * 0.8), i, k;
    var ciel = sky(W, H, ['#07050f', '#160a22', '#300e32', '#5e143a', '#9a2434', '#d4542c', '#f49a3c'], [0, 0.14, 0.3, 0.44, 0.57, 0.68, 0.79]);
    var stars = [];
    for (i = 0; i < W * H / 1500; i++) stars.push([r() * W | 0, r() * H * 0.34 | 0, r() * 6, r()]);
    // la lune rouge
    var mr = small ? 20 : 33, mn = noise(71), red = inks(['#5c1026', '#8e1a2c', '#c43434', '#f06a44', '#ffa868', '#ffd8a0']);
    var moon = paint(mr * 2 + 1, mr * 2 + 1, function (x, y) {
      var dx = (x - mr) / mr, dy = (y - mr) / mr, d = dx * dx + dy * dy;
      return d > 1 ? 0 : ramp(red, 0.92 - d * 0.3 + dx * 0.1 - dy * 0.14 - Math.pow(mn(x * 0.15 + 3, y * 0.15), 2) * 0.9 + (mn(x * 0.6, y * 0.6) - 0.5) * 0.12, x, y);
    });
    var halo = glow(mr * 3, '#ff4a30');
    var far = peaks(w, H, [[w * 0.1, H * 0.5, 0.75, 0.6], [w * 0.52, H * 0.56, 0.5, 0.62], [w * 0.9, H * 0.46, 0.66, 0.8], [w * 0.7, H * 0.6, 0.55, 0.5]],
      { lit: ['#a83a3a', '#7a2440', '#4e1640', '#341038'], dark: ['#5a1a3c', '#40123a', '#2c0c30', '#200a28'], deep: H * 0.34, seed: 12 });
    // la pyramide a degres, eclairee par la lune : a droite, le jour rouge ; a gauche, l'ombre
    var pw = Math.round(Math.min(300, w * 0.72)), ph = Math.round(H * 0.56), N = 8, stair = small ? 8 : 15, pn = noise(33), stone = inks(['#150a1c', '#26102c', '#3e1a38', '#602c40', '#8e4644', '#c47448', '#f4b468']);
    var pyramid = paint(pw, ph, function (x, y) {
      var sh = ph / N, s = y / sh | 0, up = y - Math.round(s * sh), half = pw / 2 * (0.17 + 0.83 * (s + 1) / N), dx = x - pw / 2;
      if (Math.abs(dx) > half) return 0;
      var row = y / 5 | 0, v = 0.42 + dx / half * 0.26 - up / sh * 0.2 + (pn((x + (row & 1) * 6) / 12 | 0, row * 2.3) - 0.5) * 0.2 + (pn(x * 0.4, y * 0.4) - 0.5) * 0.14;
      if (y % 5 === 0 || (x + (row & 1) * 6) % 12 === 0) v -= 0.12;
      if (up < 2) v += 0.34; else if (up === 2) v -= 0.2;
      if (half - Math.abs(dx) < 2) v += dx > 0 ? 0.3 : -0.15;
      if (Math.abs(dx) < stair) { v = y % 3 === 0 ? 0.72 : y % 3 === 1 ? 0.44 : 0.24; if (Math.abs(dx) > stair - 3) v = dx > 0 ? 0.7 : 0.5; } // l'escalier
      if (s === 1 && Math.abs(dx) < 7 && up > 3) v = Math.abs(dx) < 5 && up > 5 ? 0 : 0.8; // la porte
      return ramp(stone, v, x, y);
    });
    // sol olive et terre brulee
    var gn = noise(5), earth = inks(['#150c1a', '#251624', '#3c242a', '#58382e', '#745636', '#948040', '#c0b058']), soil = paint(w, H - ground, function (x, y) {
      var v = 0.86 - y / (H - ground) * 0.75 + (gn(x * 0.05, y * 0.16) - 0.5) * 0.5 + (gn(x * 0.4, y * 0.5) - 0.5) * 0.24;
      return ramp(earth, y < 1 ? 1 : v, x, y);
    });
    for (i = 0; i < w / 3; i++) { // herbes seches
      var gx = r() * w | 0, gy = 4 + r() * (H - ground - 8) | 0;
      soil.g.fillStyle = r() < 0.5 ? '#a89448' : '#1c1220';
      for (k = 0; k < 3; k++) soil.g.fillRect(gx + k * 2 - 2, gy - (k === 1 ? 3 : 2), 1, k === 1 ? 4 : 3);
    }
    // arbre mort : branches tordues, liseres du cote de la lune (`moonward` : -1 a gauche, 1 a droite), et un visage dans le tronc
    function tree(h, seed, moonward, face) {
      var l = layer(h * 1.5, h + 4), g = l.g, rr = rnd(seed), mid = l.w >> 1, trunk = h * 0.115, dots = [];
      function limb(x, y, a, len, th) {
        var turn = (rr() - 0.5) * 0.07, wave = rr() * 6, q;
        for (q = 0; q < len; q++) {
          dots.push([x, y, Math.max(1, th * (1 - q / len * 0.42))]);
          a = clamp(a + turn + Math.sin(q * 0.3 + wave) * 0.05 - a * 0.012, -1.3, 1.3);
          x += Math.sin(a); y -= Math.cos(a);
        }
        if (th < 1.3) return;
        for (var b = th > 6 ? 3 : 2, k = 0; k < b; k++) limb(x, y, a * 0.5 + (k - (b - 1) / 2) * (0.85 + rr() * 0.45), len * (0.55 + rr() * 0.22), th * 0.56);
      }
      limb(mid, h, moonward * 0.06, h * 0.36, trunk);
      for (var s = 0; s < 5; s++) for (var q = 0; q < 13; q++) dots.push([mid + (s - 2) * (trunk * 0.2 + q * 0.75), h - 7 + q * 0.6, 4 - q * 0.2]); // racines
      function pass(color, f) { g.fillStyle = color; dots.forEach(function (d) { f(d[0], d[1], d[2]); }); }
      pass('#120816', function (x, y, hw) { g.fillRect(Math.round(x - hw / 2) - 1, Math.round(y) - 1, Math.ceil(hw) + 2, 3); });
      pass('#2c1426', function (x, y, hw) { g.fillRect(Math.round(x - hw / 2), Math.round(y), Math.max(1, Math.round(hw)), 1); });
      pass('#1c0c1e', function (x, y, hw) { if (hw > 5 && (Math.round(y) * 7 + (hw | 0)) % 5 < 2) g.fillRect(Math.round(x + (rr() - 0.5) * hw * 0.5), Math.round(y), 1, 3); });
      ['#5e2a30', '#a04838'].forEach(function (c, big) { pass(c, function (x, y, hw) { if (hw > (big ? 4.5 : 1.8)) g.fillRect(Math.round(x + moonward * (hw / 2 - 0.5)), Math.round(y), 1, 1); }); });
      if (face) {
        var fx = Math.round(dots[Math.round(h * 0.17)][0]), fy = Math.round(h * 0.83);
        g.fillStyle = '#07040c';
        g.fillRect(fx - 6, fy - 1, 4, 5); g.fillRect(fx + 2, fy - 1, 4, 5);
        for (q = 0; q < 9; q++) g.fillRect(fx - 4 + q, fy + 8 + (q & 1), 1, 4 - (q & 1));
        l.eyes = [fx - 5, fy + 1];
      }
      return l;
    }
    var t1 = tree(Math.round(H * (small ? 0.42 : 0.6)), 21, -1, true), t2 = tree(Math.round(H * (small ? 0.24 : 0.4)), 8, 1), t3 = tree(Math.round(H * (small ? 0.18 : 0.3)), 14, 1);
    // cotes d'un geant, a demi enterrees
    var bones = layer(110, 92), bone = ['#5c3850', '#a87c78', '#e4c4a4', '#fff0d4'];
    for (i = 0; i < 5; i++) for (k = 0; k <= 60; k++) {
      var a = k / 60 * 2.35, bx = 6 + i * 13 + (1 - Math.cos(a)) * (15 + i * 1.6), by = 90 - Math.sin(a) * (54 + Math.sin(i * 0.9 + 0.6) * 22), th = 2 + Math.sin(Math.min(1, k / 26) * 1.6) * 3 - k / 26;
      bones.g.fillStyle = bone[0]; bones.g.fillRect(Math.round(bx - th / 2) - 1, Math.round(by) - 1, Math.ceil(th) + 2, 4);
    }
    for (i = 0; i < 5; i++) for (k = 0; k <= 60; k++) {
      a = k / 60 * 2.35; bx = 6 + i * 13 + (1 - Math.cos(a)) * (15 + i * 1.6); by = 90 - Math.sin(a) * (54 + Math.sin(i * 0.9 + 0.6) * 22); th = 2 + Math.sin(Math.min(1, k / 26) * 1.6) * 3 - k / 26;
      bones.g.fillStyle = bone[1]; bones.g.fillRect(Math.round(bx - th / 2), Math.round(by), Math.max(1, Math.round(th)), 3);
      bones.g.fillStyle = bone[k > 14 && k < 34 ? 3 : 2]; bones.g.fillRect(Math.round(bx + th / 2) - 1, Math.round(by), Math.max(1, Math.round(th * 0.4)), 3);
    }
    // buissons d'epines, tout devant
    var thorns = layer(w, 30), tg = thorns.g;
    for (i = 0; i < w / 15; i++) {
      var x0 = r() * w, span = 16 + r() * 26, up = 8 + r() * 14;
      for (k = 0; k <= 44; k++) {
        var f = k / 44, x = x0 + f * span, y = 29 - Math.sin(f * Math.PI) * up;
        tg.fillStyle = '#0c0612'; tg.fillRect(Math.round(x), Math.round(y), 2, 2);
        if (k % 6 === 3) { tg.fillRect(Math.round(x) + (k % 12 === 3 ? -2 : 2), Math.round(y) - 1, 2, 1); tg.fillStyle = '#4a1c30'; tg.fillRect(Math.round(x), Math.round(y), 1, 1); }
      }
    }
    // brume verdatre : un motif qui se raccorde
    var fn = noise(9), FW = 256;
    function mist(h, c, seed) {
      c = ink(c);
      return paint(FW, h, function (x, y) {
        function at(x) { return fn(x * 0.028 + seed, y * 0.11 + seed) * 0.8 + fn(x * 0.09 + seed, y * 0.24) * 0.3; }
        var f = clamp((x - FW + 60) / 60, 0, 1), v = at(x) * (1 - f) + at(x - FW) * f;
        return v - 0.36 - Math.abs(y / h - 0.5) * 0.7 > th4(x, y) * 0.5 ? c : 0;
      });
    }
    function th4(x, y) { return BAYER[(y & 3) << 2 | x & 3]; }
    var m1 = mist(34, '#8a9a5a', 20), m2 = mist(42, '#5a7a52', 60);
    function drift(l, y, v, a) {
      cx.globalAlpha = a;
      for (var x = -(((v % FW) + FW) % FW); x < W; x += FW) put(l, x, y);
      cx.globalAlpha = 1;
    }
    var cl = clouds(6, H * 0.04, H * 0.3, ['#12081c', '#2a0e2c', '#561a38', '#9a3438', '#d86440'], { seed: 44, size: 96, v: 2.1, ly: 0.72, lx: 0.3, depth: 1 });
    var fires = [fire(9, 15, ['#0e3020', '#1c6a34', '#3cb04a', '#a0e860', '#f0ffc0'], 0.1), fire(9, 15, ['#0e3020', '#1c6a34', '#3cb04a', '#a0e860', '#f0ffc0'], 0.1)], ghost = glow(22, '#58d860');
    var bats = [], ash = [], eyes = [];
    for (i = 0; i < (small ? 5 : 11); i++) bats.push([r(), 0.1 + r() * 0.34, 13 + r() * 15, r() * TAU, 5 + r() * 11, r() < 0.4 ? 2 : 1]);
    for (i = 0; i < 40; i++) ash.push([r(), r(), 5 + r() * 9, r() * TAU]);
    for (i = 0; i < (small ? 5 : 12); i++) eyes.push([i % 2 ? 1 - r() * 0.13 : r() * 0.13, ground + 9 + r() * (H - ground - 22), r() * 9, r() < 0.5 ? '#ffe24a' : '#ff5a3a']);
    function bat(x, y, big, flap) {
      x = Math.round(x); y = Math.round(y);
      cx.fillStyle = '#0c0614';
      cx.fillRect(x - big + 1, y, big * 2 - 1, big + 1);
      for (var q = 1; q <= 3 * big; q++) { var yy = y - Math.round(flap * q * 0.8) + (q === 3 * big ? 1 : 0); cx.fillRect(x - big - q + 1, yy, 1, q % 3 === 2 ? 1 : 2); cx.fillRect(x + big + q - 1, yy, 1, q % 3 === 2 ? 1 : 2); }
      if (big > 1) { cx.fillRect(x - 2, y - 1, 1, 1); cx.fillRect(x + 2, y - 1, 1, 1); }
    }
    return function (t, px) {
      var i, k, ox = -M + px * 4, mxx = W * (small ? 0.7 : 0.73) + px * 1.5, myy = H * 0.21;
      cx.drawImage(ciel.c, 0, 0);
      stars.forEach(function (s) { if (Math.sin(t * (1 + s[3]) + s[2]) > -0.2) rect('#a86a8a', s[0], s[1], 1, 1); });
      put(halo, mxx - mr * 3, myy - mr * 3); put(moon, mxx - mr, myy - mr);
      cl(t, px);
      // un eclair au loin, de temps en temps
      var bolt = t % 11, turn = Math.floor(t / 11);
      if (bolt < 0.5) {
        var b = rnd(turn * 31 + 7), x = (0.08 + b() * 0.5) * W, y = H * 0.1;
        cx.globalAlpha = 0.16 * (1 - bolt / 0.5); rect('#ffb0a0', 0, 0, W, ground); cx.globalAlpha = 1;
        if (bolt < 0.24) while (y < H * 0.62) { var nx = x + (b() - 0.5) * 15, ny = y + 5 + b() * 8; for (k = 0; k < 8; k++) rect(k & 1 ? '#fff4e0' : '#ff9a70', x + (nx - x) * k / 8, y + (ny - y) * k / 8, 1, Math.ceil((ny - y) / 8)); x = nx; y = ny; }
      }
      put(far, -M + px * 2, 0);
      var pxx = W * (small ? 0.42 : 0.3) - pw / 2 + px * 3, pyy = ground - ph + 4;
      put(pyramid, pxx, pyy);
      fires.forEach(function (f, i) {
        var x = pxx + pw / 2 + (i ? 1 : -1) * (stair + 6), y = pyy + Math.round(ph / N) * 2;
        cx.globalAlpha = 0.5 + Math.sin(t * 8 + i) * 0.06; put(ghost, x - 22, y - 28); cx.globalAlpha = 1;
        rect('#150a1c', x - 3, y - 3, 7, 4); f(x, y - 2, t);
      });
      drift(m2, ground - 27, t * 5, 0.34);
      put(t3, w * (small ? 0.7 : 0.755) + ox - t3.w / 2, ground - t3.h + 6); put(t2, w * (small ? 0.08 : 0.2) + ox - t2.w / 2, ground - t2.h + 7);
      bats.forEach(function (b) {
        var span = W + 60, x = W + 30 - (b[0] * span + t * b[2]) % span, y = b[1] * H + Math.sin(t * 1.2 + b[3]) * b[4] + Math.sin(t * 3.1 + b[3]) * 2;
        bat(x, y, b[5], Math.sin(t * 13 + b[3]) > 0 ? 1 : -0.5);
      });
      put(soil, -M + px * 7, ground);
      if (!small) put(bones, w * 0.012 + px * 7 - M + 6, ground - 80);
      var fx = Math.round(w * (small ? 0.95 : 0.93) - M + px * 7 - t1.w / 2), fy = ground + 16 - t1.h;
      put(t1, fx, fy);
      if (Math.sin(t * 0.9) > -0.93) { k = Math.sin(t * 2.4) > 0 ? '#ffd23c' : '#ff9a2c'; rect(k, fx + t1.eyes[0], fy + t1.eyes[1], 2, 2); rect(k, fx + t1.eyes[0] + 8, fy + t1.eyes[1], 2, 2); }
      eyes.forEach(function (e) {
        if (Math.sin(t * 0.7 + e[2]) < -0.55) return;
        var x = e[0] * W + px * 8, h = Math.sin(t * 2.7 + e[2] * 5) < -0.95 ? 1 : 2;
        rect(e[3], x, e[1], 2, h); rect(e[3], x + 4, e[1], 2, h);
      });
      drift(m1, ground - 4, -t * 8, 0.42);
      put(thorns, -M + px * 11, H - 30);
      ash.forEach(function (a) {
        var f = (t / a[2] / 2 + a[0]) % 1;
        rect(a[0] < 0.4 ? '#ff9a50' : a[0] < 0.7 ? '#a84038' : '#5a2438', a[1] * W + Math.sin(t * 0.8 + a[3]) * 8 - f * 26, f * H, 1, 1);
      });
    };
  };

  // ---------------------------------------------------------------- la grotte au tresor
  scenes.items = function () {
    var M = 14, w = W + M * 2, r = rnd(29), small = W < 220, lake = Math.round(H * 0.79), n = noise(13), n2 = noise(14), i, k;
    var blue = inks(['#040614', '#080e2a', '#0f1c44', '#183262', '#265280', '#3e7e9e', '#6cb4bc', '#b4f0e4']), pink = inks(['#07051a', '#120a30', '#24124c', '#401c68', '#662c86', '#9848a0', '#d078b8', '#ffc0dc']);
    var CYAN = [w * 0.17, H * 0.24], ROSE = [w * 0.76, H * 0.3], hole = small ? w * 0.3 : w * 0.1;
    // paroi de gros blocs (cellules autour de points tires au hasard), eclaires du cote des cristaux : bleus a gauche, roses a droite
    var CW = 36, CH = 27, NC = Math.ceil(w / CW) + 5, cells = [];
    for (i = 0; i < NC * (Math.ceil(H / CH) + 5); i++) cells.push([(i % NC - 2 + r() * 0.85) * CW, ((i / NC | 0) - 2 + r() * 0.85) * CH, r()]);
    function rock(x, y, v) {
      var X = x + (n(x * 0.06, y * 0.06) - 0.5) * 26, Y = y + (n(x * 0.06 + 70, y * 0.06) - 0.5) * 26, I = Math.floor(X / CW) + 2, J = Math.floor(Y / CH) + 2, a = 1e9, b = 1e9, s = cells[0];
      for (var j = J - 1; j < J + 2; j++) for (var i = I - 1; i < I + 2; i++) {
        var p = cells[j * NC + i];
        if (!p) continue;
        var d = (X - p[0]) * (X - p[0]) + (Y - p[1]) * (Y - p[1]) * 1.5;
        if (d < a) { b = a; a = d; s = p; } else if (d < b) b = d;
      }
      var c = 1 / (1 + (Math.pow(x - CYAN[0], 2) + Math.pow(y - CYAN[1], 2)) / 6400), m = 1 / (1 + (Math.pow(x - ROSE[0], 2) + Math.pow(y - ROSE[1], 2)) / 6400);
      var L = c > m ? CYAN : ROSE, lx = L[0] - s[0], ly = L[1] - s[1], len = Math.sqrt(lx * lx + ly * ly) + 20, edge = Math.sqrt(b) - Math.sqrt(a);
      var lit = ((X - s[0]) * lx + (Y - s[1]) * ly) / len / 17 - (Y - s[1]) / 60;
      v += (c + m) * 0.36 + lit * 0.17 + (s[2] - 0.5) * 0.1 + (n2(x * 0.5, y * 0.5) - 0.5) * 0.1;
      if (edge < 2) v -= 0.3; else if (edge < 4.5) v += lit > 0 ? 0.13 : -0.08;
      return ramp(m / (m + c) > th(x + 1, y + 2) * 0.4 + 0.3 ? pink : blue, v, x, y);
    }
    var wall = paint(w, H, function (x, y) { return rock(x, y, 0.05); });
    // piliers et pointes : [x, longueur, demi-largeur]
    function spikes(count, lo, hi, thick, seed) {
      var l = [], rr = rnd(seed);
      for (var i = 0; i < count; i++) l.push([(i + rr()) / count * w, lo + rr() * rr() * (hi - lo), thick * (0.6 + rr() * 0.9)]);
      return l;
    }
    function teeth(list, edge, down, v) {
      var top = new Float32Array(w | 0);
      for (var x = 0; x < top.length; x++) {
        top[x] = edge + n(x * 0.06, 40) * 9;
        list.forEach(function (s) { var d = Math.abs(x - s[0]) / s[2]; if (d < 1) top[x] = Math.max(top[x], edge + s[1] * Math.pow(1 - d, 1.7) + (1 - d) * 6); });
      }
      return paint(w, H, function (x, y) {
        var d = top[x] - (down ? y : lake - y);
        if (d < 0) return 0;
        var side = top[Math.min(top.length - 1, x + 2)] - top[Math.max(0, x - 2)];
        return rock(x, y, v + clamp(side * 0.03, -0.05, 0.16) + (n2(x * 0.45, y * 0.06) - 0.5) * 0.2 + (d < 1.5 ? 0.2 : 0));
      });
    }
    var back = spikes(small ? 7 : 15, 14, H * 0.3, 10, 5), front = spikes(small ? 5 : 10, 10, H * 0.24, 13, 17), low = spikes(small ? 5 : 11, 4, H * 0.15, 15, 9);
    var hang1 = tinted(teeth(back, 14, true, 0.14), '#060a20', 0.3), hang2 = teeth(front, 7, true, 0.2), rise = teeth(low, 9, false, 0.14);
    // un cristal : trois faces, une arete blanche
    function gem(g, x, base, h, hw, lean, cols) {
      for (var y = 0; y < h; y++) {
        var f = y / h, half = hw * (f < 0.26 ? f / 0.26 : 1 - (f - 0.26) * 0.18), c = x + lean * (1 - f), a = Math.round(c - half), b = Math.round(c + half), yy = Math.round(base - h + y), q = Math.max(1, Math.round((b - a) * 0.34));
        g.fillStyle = cols[2]; g.fillRect(a, yy, b - a + 1, 1);
        g.fillStyle = cols[1]; g.fillRect(a, yy, q * 2, 1);
        g.fillStyle = cols[0]; g.fillRect(a, yy, q, 1);
        if (f > 0.1 && f < 0.7) { g.fillStyle = '#ffffff'; g.fillRect(a + (f < 0.26 ? 1 : 0), yy, 1, 1); }
        if ((y + (h >> 1)) % 9 === 0) { g.fillStyle = cols[3]; g.fillRect(a + q, yy, b - a - q, 1); }
      }
    }
    var AQUA = ['#c8fff8', '#58d8f0', '#2884c8', '#1c5a9c'], ROSY = ['#ffd8f8', '#f080d8', '#a03cb0', '#6c2888'];
    function cluster(size, cols, seed) {
      var l = layer(size * 2.4, size * 1.25), rr = rnd(seed), list = [], stones = [];
      for (var i = 0; i < 11; i++) { var d = (i - 5) / 5; list.push([size * 1.2 + d * size * 0.52, size * (1 - Math.abs(d) * 0.62) * (0.72 + rr() * 0.42), size * (0.1 + rr() * 0.06), d * size * 0.5]); }
      list.sort(function (a, b) { return b[1] - a[1]; }).forEach(function (c) { gem(l.g, c[0], l.h, Math.round(c[1]), c[2], c[3], cols); });
      for (i = 0; i < 9; i++) stones.push([size * (0.5 + i * 0.175), l.h + 1 + rr() * 2, size * (0.1 + rr() * 0.08), rr() * 3]);
      l.g.drawImage(blobs(l.w, l.h, stones, cols === AQUA ? ['#080e2a', '#183262', '#3e7e9e', '#8ad8e0'] : ['#120a30', '#401c68', '#8040a0', '#e090d0'], { seed: seed, jag: 2, grain: 0.2 }).c, 0, 0);
      return l;
    }
    var c1 = cluster(46, AQUA, 3), c2 = cluster(38, ROSY, 8), c3 = cluster(26, AQUA, 12), c4 = flipped(cluster(34, AQUA, 21)), c5 = flipped(cluster(30, ROSY, 6));
    var ga = glow(64, '#48d0f0'), gr = glow(64, '#e060d0'), gold = glow(40, '#ffd860');
    // tout ce qui se reflete, peint une fois
    var scene = layer(w, lake), g = scene.g;
    [wall, hang1].forEach(function (l) { g.drawImage(l.c, 0, 0); });
    [[c4, w * 0.29, 12], [c5, w * 0.69, 10], [c4, w * 0.86, 4]].forEach(function (c) { if (!small || c[1] > w * 0.5) g.drawImage(c[0].c, Math.round(c[1] - c[0].w / 2), c[2]); });
    g.drawImage(hang2.c, 0, 0); g.drawImage(rise.c, 0, 0);
    [[c1, small ? 0.8 : 0.235], [c2, small ? 0.2 : 0.8], [c3, 0.45], [c3, 0.63]].forEach(function (c) { g.drawImage(c[0].c, Math.round(c[1] * w - c[0].w / 2), lake - c[0].h + 1); });
    // reflet : l'image retournee, assombrie, que l'eau deforme ligne par ligne
    var deep = H - lake, twin = layer(w, deep);
    twin.g.translate(0, deep); twin.g.scale(1, -1); twin.g.drawImage(scene.c, 0, lake - deep, w, deep, 0, 0, w, deep); twin.g.setTransform(1, 0, 0, 1, 0, 0);
    tinted(twin, '#0a1c4c', 0.42);
    // l'ilot, le coffre et le tas de rubis
    var iw = small ? 96 : 138, isle = layer(iw, 40), il = noise(88), moss = inks(['#0a1430', '#16305a', '#2a5a78', '#4a9088', '#8ad8a0', '#e0ffc0']);
    isle.g.drawImage(paint(iw, 40, function (x, y) {
      var e = 9 + Math.pow(Math.abs(x - iw / 2) / (iw / 2), small ? 2.6 : 4) * 30 + (il(x * 0.2, 2) - 0.5) * 5;
      return y < e ? 0 : ramp(moss, 0.86 - (y - e) * 0.05 + (il(x * 0.25, y * 0.3) - 0.5) * 0.5 + (y - e < 2 ? 0.2 : 0), x, y);
    }).c, 0, 0);
    var chest = art([
      '....kkkkkkkkkkkkkkkkkkkkkkkk....', '..kkyywwwwwwyyyyyyyyyyyyyyyykk..', '.kyybbbbbbbyookbbbbbbbkooybbbyyk.'.slice(0, 32), '.kybccbbbbbyokbbbbbbbbbkoybbbbyk', 'kyybcbbbbbbyokbbbbbbbbbkoybbbbok', 'kybbbbbbbbbyookbbbbbbbkooybbbbok', 'kyyyyyyyyyyyyykkkkkkkkkoooooooook'.slice(0, 32),
      'kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk', 'kfffffffffffffffffffffffffffffFk', 'kffwffffwwfffffwwwfffffffwfffFFk', 'kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk', 'kyyyyyyyyyyykyyyyyyykooooooooook', 'kybbbbbbbbbbkyykkkyokbbbbbbbbbok', 'kybnnnnnnnnnkyykkkyoknnnnnnnnbok', 'kybbbbbbbbbbkyyykyyokbbbbbbbbbok',
      'kybnnnnnnnnnkyyykyyoknnnnnnnnbok', 'kybbbbbbbbbbkoooooookbbbbbbbbbok', 'kybnnnnnnnnnnkkkkkkknnnnnnnnnbok', 'kyoooooooooooooooooooooooooooook', 'kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk'
    ], { k: '#1c0c18', y: '#ffe078', o: '#d8902c', w: '#fffbe0', b: '#b0603a', c: '#e09a60', n: '#7a3828', f: '#ffd84a', F: '#ffb030' });
    function rupee(c) { return art(['..k..', '.klk.', 'kllmk', 'klmmk', 'klmmk', 'klmdk', 'kmmdk', '.kdk.', '..k..'], { k: '#10081c', l: c[0], m: c[1], d: c[2] }); }
    var gems = [['#c8ffb0', '#48c858', '#1c7c3c'], ['#c0f0ff', '#4898f0', '#2450b0'], ['#ffd0c8', '#f05048', '#a01c34'], ['#fff8c0', '#f8c838', '#b87818']].map(rupee), heap = layer(74, 34), hr = rnd(64);
    for (i = 0; i < 150; i++) { var f = i / 149, u = (hr() - 0.5) * (0.16 + 0.84 * Math.pow(f, 0.8)); heap.g.drawImage(gems[hr() * 4 | 0].c, Math.round(35 + u * 64), Math.round(f * 25 - Math.pow(Math.abs(u) * 2, 2) * -1)); } // du sommet vers le bas : ceux de devant couvrent les autres
    // points de vie de la grotte : fees, gouttes, poussiere dans la lumiere, eclats
    var fairies = [], drops = [], dust = [], glints = [];
    for (i = 0; i < (small ? 4 : 7); i++) fairies.push([r() * TAU, i % 2 ? 0.92 - r() * 0.1 : 0.06 + r() * 0.12, 0.3 + r() * 0.36, 0.5 + r() * 0.5, i % 3]);
    if (!small) { fairies[0][1] = 0.36; fairies[0][2] = 0.15; fairies[1][1] = 0.63; fairies[1][2] = 0.17; }
    front.concat(back).forEach(function (s) { if (s[1] > 24) drops.push([s[0], s[1] + 12, 4 + r() * 5, r()]); });
    for (i = 0; i < 26; i++) dust.push([r(), r(), 9 + r() * 12, r() * TAU]);
    for (i = 0; i < 9; i++) glints.push([r(), r() * 5, 2.2 + r() * 3]);
    var FAIRY = [glow(9, '#ffb0e8'), glow(9, '#b0f0ff'), glow(9, '#ffe890')], CORE = ['#ffe8fa', '#e8fcff', '#fff8d8'], fall = small ? 20 : 34, mistl = glow(34, '#bfeaff');
    function star(x, y, k) { rect('#ffffff', x, y, 1, 1); if (k > 0.3) { rect('#fff4c0', x - 1, y, 3, 1); rect('#fff4c0', x, y - 1, 1, 3); } if (k > 0.7) { rect('#fff4c0', x - 2, y, 5, 1); rect('#fff4c0', x, y - 2, 1, 5); } }
    return function (t, px) {
      var ox = -M + px * 5, i, x, y, q;
      cx.drawImage(scene.c, Math.round(ox), 0);
      // les cristaux respirent
      var p1 = 0.42 + Math.sin(t * 0.9) * 0.12, p2 = 0.42 + Math.sin(t * 0.9 + 2.4) * 0.12;
      cx.globalAlpha = p1; put(ga, (small ? 0.8 : 0.235) * w + ox - 64, lake - 86); put(ga, 0.29 * w + ox - 64, -30);
      cx.globalAlpha = p2; put(gr, (small ? 0.2 : 0.8) * w + ox - 64, lake - 82); put(gr, 0.69 * w + ox - 64, -34);
      cx.globalAlpha = 1;
      // la cascade, a droite
      var wx = w * (small ? 0.9 : 0.945) + ox;
      rect('#123a6c', wx - fall / 2 - 1, 0, fall + 2, lake + 2);
      for (i = 0; i < fall; i++) {
        var v = 88 + (i * 37 % 11) * 5, gap = 17 + i * 7 % 13, o = (t * v + i * 29) % gap;
        rect(i < 2 || i > fall - 3 ? '#2c6aa4' : i % 5 === 1 ? '#3c84c0' : '#2a64a0', wx - fall / 2 + i, 0, 1, lake + 2);
        for (y = o - gap; y < lake; y += gap) { rect('#8ad4f0', wx - fall / 2 + i, y, 1, 7); if (i % 3 === 0) rect('#f0fcff', wx - fall / 2 + i, y + 2, 1, 3); }
      }
      // l'eau
      for (y = 0; y < deep; y++) {
        var s = Math.sin(y * 0.55 - t * 2.1) * (0.6 + y * 0.06) + Math.sin(y * 0.21 + t * 1.3) * 1.2;
        cx.drawImage(twin.c, 0, y, w, 1, Math.round(ox + s), lake + y, w, 1);
      }
      for (x = 0; x < W; x += 5) rect(Math.sin(x * 0.21 + t * 1.6) + Math.sin(x * 0.083 - t * 0.9) > 0.1 ? '#b8f4f4' : '#4a98bc', x, lake, 5, 1);
      for (i = 0; i < 46; i++) { q = (i * 0.618) % 1; y = lake + 3 + q * q * (deep - 4); x = ((i * 71 + Math.sin(t * 0.6 + i) * 9 + px * 6) % W + W) % W; if (Math.sin(t * 1.7 + i * 2.3) > 0.1) rect(i % 4 ? '#3c80b4' : '#a8f0f4', x, y, 3 + q * 9, 1); }
      for (i = 0; i < 24; i++) { q = (t * 1.6 + i * 0.417) % 1; cx.globalAlpha = 1 - q; rect('#f0fcff', wx + ((i * 53 % 40) / 40 - 0.5) * (fall + 10) * (1 + q * 0.4), lake + 1 - Math.sin(q * 3.1) * 9 * ((i % 3 + 1) / 3) + q * 3, 2, 1); }
      cx.globalAlpha = 0.5; put(mistl, wx - 34, lake - 30); cx.globalAlpha = 1;
      // le rayon de lumiere et l'ilot
      var hx = hole + ox;
      for (y = 0; y < lake + 4; y += 2) { q = y / lake; cx.globalAlpha = 0.2 - q * 0.08; rect('#fff2b8', hx - 9 - q * 25, y, 18 + q * 50, 2); cx.globalAlpha = 0.12; rect('#fffbe0', hx - 4 - q * 12, y, 8 + q * 24, 2); }
      cx.globalAlpha = 1;
      dust.forEach(function (d) { var f = (t / d[2] + d[0]) % 1; rect(Math.sin(t * 2 + d[3]) > 0 ? '#fff8d0' : '#c8b878', hx + (d[1] - 0.5) * (18 + f * 46) + Math.sin(t * 0.7 + d[3]) * 3, f * lake, 1, 1); });
      put(isle, hx - 46, lake - 18);
      if (!small) put(heap, hx + 1, lake - 36);
      cx.globalAlpha = 0.62 + Math.sin(t * 1.7) * 0.12; put(gold, hx - 53, lake - 66); cx.globalAlpha = 1;
      put(chest, hx - 29, lake - 28);
      glints.forEach(function (g, i) { var f = (t + g[1]) % (g[2] + 1.4); if (f < 0.5) star(hx - 26 + g[0] * (small ? 26 : 92), lake - 27 + (i * 37 % 19), 1 - Math.abs(f - 0.25) * 4); });
      // une goutte tombe, l'eau fait des ronds
      drops.forEach(function (d) {
        var f = (t + d[3] * d[2]) % d[2], time = Math.sqrt((lake - d[1]) / 150), x = d[0] + ox;
        if (f < time) rect('#c8f8ff', x, d[1] + 150 * f * f, 1, 2);
        else if (f < time + 1.1) { q = (f - time) / 1.1; cx.globalAlpha = 1 - q; var hw = 2 + q * 12; rect('#c8f8ff', x - hw, lake + 7, hw * 0.7, 1); rect('#c8f8ff', x + hw * 0.3, lake + 7, hw * 0.7, 1); rect('#c8f8ff', x - hw * 0.5, lake + 6 - q, hw, 1); rect('#c8f8ff', x - hw * 0.5, lake + 8 + q, hw, 1); cx.globalAlpha = 1; }
      });
      fairies.forEach(function (f) {
        function at(t) { return [f[1] * W + Math.sin(t * f[3] + f[0]) * 21 + Math.sin(t * f[3] * 2.3 + f[0]) * 6 + px * 8, f[2] * H + Math.sin(t * f[3] * 1.7 + f[0] * 2) * 13 + Math.sin(t * 3.4 + f[0]) * 2]; }
        for (var q = 7; q > 0; q--) { var o = at(t - q * 0.11); cx.globalAlpha = 0.7 - q * 0.09; rect(CORE[f[4]], o[0], o[1] + q * 0.7, 1, 1); }
        var p = at(t), up = Math.sin(t * 26 + f[0]) > 0;
        cx.globalAlpha = 0.9; put(FAIRY[f[4]], p[0] - 9, p[1] - 9); cx.globalAlpha = 1;
        rect('#ffffff', p[0] - 3, p[1] - (up ? 3 : 1), 2, 2); rect('#ffffff', p[0] + 2, p[1] - (up ? 3 : 1), 2, 2);
        rect(CORE[f[4]], p[0], p[1] - 1, 1, 3); rect('#ffffff', p[0], p[1] - 1, 1, 1);
      });
    };
  };

  // ---------------------------------------------------------------- les sommets et l'aurore
  scenes.scores = function () {
    var M = 14, w = W + M * 2, r = rnd(29), hz = Math.round(H * 0.72), n = noise(17), i;
    var ciel = sky(W, H, ['#050818', '#0a1233', '#14235a', '#23437c', '#3f7098', '#7fb0b8'], [0, 0.2, 0.42, 0.58, 0.7, 0.8]);
    var stars = [];
    for (i = 0; i < W * H / 620; i++) stars.push([r() * W | 0, Math.pow(r(), 1.3) * hz * 0.85 | 0, r() * 6, r()]);
    var strip = paint(8, 92, function (x, y) {
      var k = y / 92, a = k < 0.78 ? Math.pow(k / 0.78, 1.8) : 1 - (k - 0.78) / 0.22;
      a = Math.round((a * 0.85 + th(x, y) * 0.12) * 9) / 9;
      return ((clamp(a * 205, 0, 255) << 24) | (ink(k < 0.42 ? mix('#8a5cf0', '#3cc0d0', k / 0.42) : mix('#3cc0d0', '#5cffa0', (k - 0.42) / 0.58)) & 0xffffff)) >>> 0;
    });
    var far = peaks(w, H, [[w * 0.02, hz * 0.52, 0.8, 0.7, 60], [w * 0.2, hz * 0.6, 0.7, 0.8, 50], [w * 0.4, hz * 0.7, 0.7, 0.6, 40], [w * 0.6, hz * 0.66, 0.6, 0.75, 44], [w * 0.8, hz * 0.5, 0.8, 0.7, 62], [w * 1.0, hz * 0.6, 0.8, 0.7, 50]],
      { lit: ['#5a86b8', '#3f6a9e', '#31588c'], dark: ['#2c4c80', '#254272', '#213c6a'], snow: ['#c4e4f0', '#5f88b8'], deep: hz * 0.6, seed: 15 });
    var near = peaks(w, H, [[w * 0.9, hz * 0.34, 1.0, 0.95, 78], [w * 0.1, hz * 0.4, 0.95, 1.05, 74], [w * 0.3, hz * 0.8, 0.7, 0.7, 40], [w * 0.7, hz * 0.82, 0.7, 0.7, 40]],
      { lit: ['#7a98c8', '#48689e', '#34508a'], dark: ['#2a3f78', '#1e2f62', '#182752'], snow: ['#ffffff', '#86a8d8'], deep: hz * 0.75, seed: 26 });
    var hill = function (x) { return Math.sin(x * 0.018 + 1) * 8 + Math.sin(x * 0.05) * 3; };
    var drift = inks(['#ffffff', '#e4f2fc', '#bcd8f0', '#90b4dc', '#6488bc', '#42609a']), snow = paint(w, H - hz + 26, function (x, y) {
      var top = 12 + hill(x);
      return y < top ? 0 : ramp(drift, (y - top) / 90 + (n(x * 0.03, y * 0.1) - 0.5) * 0.7 + (n(x * 0.5, y * 0.7) - 0.5) * 0.1, x, y);
    });
    function white(g, x, base, h) { // sapin sous la neige
      pine(g, x, base, h, ['#4c86a0', '#234c6c', '#173450'], r);
      var tiers = Math.max(3, Math.round(h / 6));
      for (var k = 0; k < tiers; k++) {
        var yy = Math.round(base - h + (k + 0.55) / tiers * h), half = Math.round((0.18 + (k + 0.4) / tiers * 0.82) * h * 0.2);
        g.fillStyle = '#ffffff'; g.fillRect(x - half, yy - 1, half + 1, 1); g.fillRect(x - half + 1, yy, Math.max(1, half - 1), 1);
        g.fillStyle = '#b4d0ec'; g.fillRect(x + 1, yy, half, 1);
      }
      g.fillStyle = '#ffffff'; g.fillRect(x, Math.round(base - h), 1, 3);
    }
    var wood = layer(w, H), list = [];
    for (i = 0; i < w / 9; i++) { var tx = r() * w | 0, c = Math.abs(tx / w - 0.5) * 2; if (r() < 0.25 + c * 0.9) list.push([tx, 16 + c * 20 + r() * 14 | 0, r() * 26 | 0]); }
    list.sort(function (a, b) { return a[2] - b[2]; }).forEach(function (p) { white(wood.g, p[0], Math.round(hz - 10 + hill(p[0]) + p[2]), p[1]); });
    // refuge : une fenetre allumee dans la nuit
    var hut = art([
      '..........................', '...........wwww...........', '.........wwwwwwww.........', '.......wwwwwwwwwwww..kk...', '.....wwwwwwwwwwwwwwwwkk...', '...wwwwwwwwwwwwwwwwwwwww..',
      '..wwbwwwbbwwwwbbwwwbbwwww.', '...bbbbbbbbbbbbbbbbbbbb...', '...bdddddddddddddddddeb...', '...bmmmmmmmmmmmmmmmmmeb...', '...bdyyydddkkkkddyyydeb...', '...bmyoymmmkaakmmyoymeb...',
      '...bdyyydddkaakddyyydeb...', '...bmmmmmmmkaakmmmmmmeb...', '...bdddddddkaakddddddeb...', '..wwwwwwwwwwwwwwwwwwwwww..'],
      { w: '#ffffff', b: '#4a6a98', k: '#2a2038', d: '#7a5450', m: '#94685c', e: '#54384a', y: '#ffd860', o: '#fff8d0', a: '#54303a' });
    var moon = glow(44, '#cfe8ff'), warm = glow(20, '#ffc860'), flakes = [];
    for (i = 0; i < 130; i++) flakes.push([r(), r(), r(), r() * 6]);
    return function (t, px, py) {
      var i, k, x;
      cx.drawImage(ciel.c, 0, 0);
      stars.forEach(function (s) {
        var a = Math.sin(t * (0.8 + s[3] * 2) + s[2]);
        if (a < -0.6) return;
        rect(a > 0.6 ? '#ffffff' : '#8fb0e0', s[0], s[1], 1, 1);
        if (a > 0.93 && s[3] > 0.8) { rect('#cfe8ff', s[0] - 1, s[1], 3, 1); rect('#cfe8ff', s[0], s[1] - 1, 1, 3); }
      });
      var sh = t % 9; // etoile filante
      if (sh < 0.7) for (i = 0; i < 12; i++) { cx.globalAlpha = 1 - i / 12; rect('#ffffff', W * 0.25 + Math.floor(t / 9) * 131 % (W * 0.4) + sh * 190 - i * 3, H * 0.06 + sh * 70 - i * 1.1, 2, 1); }
      cx.globalAlpha = 1;
      var mxx = W * 0.5 + px * 1.5, myy = H * 0.15;
      put(moon, mxx - 44, myy - 44); cx.fillStyle = '#f4fbff'; disc(cx, Math.round(mxx), Math.round(myy), 13);
      cx.fillStyle = '#cfe0f4'; disc(cx, Math.round(mxx + 4), Math.round(myy - 3), 3); disc(cx, Math.round(mxx - 5), Math.round(myy + 4), 2); disc(cx, Math.round(mxx + 3), Math.round(myy + 7), 1);
      // l'aurore : deux rideaux de bandes verticales
      for (k = 0; k < 2; k++) for (x = -4; x < W; x += 3) {
        var u = x * 0.012 + k * 3, y = H * (0.02 + k * 0.1) + Math.sin(u * 1.7 + t * 0.21) * 17 + Math.sin(u * 4.3 - t * 0.34) * 7;
        var a = 0.34 + 0.34 * Math.sin(u * 2.4 + t * 0.3 + k) + 0.22 * Math.sin(u * 13 + t * 0.9);
        if (a < 0.06) continue;
        cx.globalAlpha = Math.min(0.85, a); cx.drawImage(strip.c, 0, 0, 3, 92, x, Math.round(y), 3, Math.round(H * (0.3 + 0.1 * Math.sin(u * 3 + t * 0.2))));
      }
      cx.globalAlpha = 1;
      put(far, -M + px * 2, py); put(near, -M + px * 4, 0);
      if (W >= 220) { // le drapeau du plus haut sommet
        var fx = -M + px * 4 + w * 0.9, fy = hz * 0.34 - 13;
        rect('#2a2038', fx, fy, 1, 15);
        for (i = 0; i < 9; i++) rect(i < 1 ? '#c03850' : '#ff5a6a', fx + 1 + i, fy + Math.round(Math.sin(t * 6 - i * 0.7) * (0.4 + i * 0.12)), 1, 5);
      }
      put(snow, -M + px * 8, hz - 26); put(wood, -M + px * 8, 0);
      var hw = (W < 220 ? 0.5 : 0.17) * w, hx = hw - M + px * 8, hy = hz + 14 + hill(hw);
      cx.globalAlpha = 0.75 + Math.sin(t * 3) * 0.08; put(warm, hx - 25, hy - 26); put(warm, hx - 9, hy - 26); cx.globalAlpha = 1; put(hut, hx - 13, hy - 14);
      for (i = 0; i < 7; i++) { k = (t * 0.22 + i / 7) % 1; cx.globalAlpha = 0.6 * (1 - k); rect('#dcecf8', hx + 9 + k * 14 + Math.sin(k * 9 + i) * 2, hy - 15 - k * 34, 2 + k * 4, 2 + k * 3); }
      cx.globalAlpha = 1;
      flakes.forEach(function (f) {
        var y = (f[1] + t * (0.05 + f[2] * 0.09)) % 1 * (H + 8) - 4, x = (f[0] * W + Math.sin(t * 0.8 + f[3]) * 9 + t * (3 + f[2] * 9)) % (W + 6) - 3, s = f[2] > 0.82 ? 2 : 1;
        rect(f[2] > 0.4 ? '#ffffff' : '#a8c8e8', x, y, s, s);
      });
    };
  };
  // ---------------------------------------------------------------- le village au crepuscule
  scenes.log = function () {
    var M = 14, w = W + M * 2, r = rnd(37), small = W < 220, street = Math.round(H * 0.86), i;
    var ciel = sky(W, H, ['#0e1036', '#1f1c5a', '#432a7c', '#7c3f8e', '#c25c8c', '#f58a84', '#ffc48c'], [0, 0.2, 0.38, 0.52, 0.64, 0.74, 0.86]);
    var stars = [];
    for (i = 0; i < W * H / 1100; i++) stars.push([r() * W | 0, r() * H * 0.42 | 0, r() * 6, r()]);
    // toits au loin
    function skyline(base, lo, hi, step, cols, seed) {
      var rr = rnd(seed), l = layer(w, H), g = l.g;
      for (var x = -10; x < w;) {
        var ww = step * (0.7 + rr() * 0.8) | 0, hh = lo + rr() * (hi - lo) | 0, rh = ww * (0.45 + rr() * 0.4) | 0, y = Math.round(base - hh), k;
        g.fillStyle = cols[1]; g.fillRect(x, y, ww, H - y);
        for (k = 0; k < rh; k++) {
          var half = k / rh * (ww / 2 + 2);
          g.fillStyle = cols[0]; g.fillRect(Math.round(x + ww / 2 - half), y - rh + k, Math.round(half), 1);
          g.fillStyle = cols[2]; g.fillRect(Math.round(x + ww / 2), y - rh + k, Math.round(half), 1);
        }
        if (rr() < 0.6) { g.fillStyle = cols[2]; g.fillRect(x + ww * 0.7 | 0, y - rh * 0.7 | 0, 3, rh * 0.5 | 0); }
        for (k = 0; k < 3; k++) if (rr() < 0.55) { g.fillStyle = cols[3]; g.fillRect(x + 3 + rr() * (ww - 7) | 0, y + 4 + rr() * hh * 0.5 | 0, 2, 3); }
        x += ww - 1;
      }
      return l;
    }
    var s1 = skyline(H * 0.72, 14, 30, 17, ['#a45490', '#8a4688', '#74397c', '#ffcf80'], 3), s2 = skyline(H * 0.8, 22, 44, 27, ['#6a3a84', '#532d74', '#43246a', '#ffd86a'], 9);
    // maisons a colombages, au premier plan
    var DARK = '#3e2444', PANES = [[0.24, 0.16], [0.74, 0.16], [0.24, 0.56]];
    function house(hw, hh, seed, blue) {
      var rh = Math.round(hw * 0.52), l = layer(hw + 16, hh + rh + 14), g = l.g, x0 = 8, y0 = rh + 14, n = noise(seed), k, x;
      var wall = inks(blue ? ['#e8b088', '#b87c80', '#7c5078'] : ['#d8a8a0', '#a07494', '#6a4a80']), tile = blue ? ['#6a86d0', '#46589c', '#303c78'] : ['#e87a5c', '#b04a50', '#7a3050'];
      g.drawImage(paint(hw, hh, function (x, y) { return ramp(wall, x / hw * 0.8 + (y < 5 ? 0.35 : 0) + (n(x * 0.3, y * 0.3) - 0.5) * 0.35, x, y); }).c, x0, y0);
      function bar(x, y, ww, hh2, c) { g.fillStyle = c || DARK; g.fillRect(Math.round(x), Math.round(y), ww, hh2); }
      bar(x0, y0, 2, hh); bar(x0 + hw - 2, y0, 2, hh); bar(x0 + (hw >> 1) - 1, y0, 2, hh); bar(x0, y0 + hh * 0.42, hw, 2); bar(x0, y0, hw, 2);
      for (k = 0; k < hh * 0.42; k++) { bar(x0 + 2 + k * 0.7, y0 + k, 1, 1); bar(x0 + hw - 3 - k * 0.7, y0 + k, 1, 1); }
      for (k = 0; k < rh; k++) {
        var half = Math.round((k + 1) / rh * (hw / 2 + 6)), mid = x0 + (hw >> 1);
        for (x = -half; x < half; x++) { var edge = (x + (k / 3 | 0) * 3 + 600) % 6 === 0 || k % 3 === 2; bar(mid + x, y0 - rh + k, 1, 1, tile[(x > half * 0.3 ? 1 : 0) + (edge ? 1 : 0)]); }
      }
      bar(x0 - 6, y0, hw + 12, 1);
      var cx0 = Math.round(x0 + hw * 0.72), cy0 = Math.round(y0 - rh * 0.98), ch = Math.round(rh * 0.62);
      bar(cx0, cy0, 6, ch, '#8a5a70'); bar(cx0, cy0, 2, ch, '#c08a88'); bar(cx0 - 1, cy0, 8, 2);
      PANES.forEach(function (p) {
        var x = Math.round(x0 + hw * p[0] - 4), y = Math.round(y0 + hh * p[1]);
        bar(x - 1, y - 1, 11, 12); bar(x, y, 9, 10, '#ffd86a'); bar(x + 1, y + 1, 3, 4, '#fff4c0'); bar(x + 4, y, 1, 10); bar(x, y + 4, 9, 1); bar(x - 1, y + 11, 11, 2, '#c0504c');
        for (var q = 0; q < 5; q++) bar(x + q * 2, y + 10 - (q & 1), 1, 2, '#74c060');
      });
      var dx = Math.round(x0 + hw * 0.62), dy = Math.round(y0 + hh * 0.52);
      bar(dx, dy, 13, hh); bar(dx + 1, dy + 1, 11, hh, '#8a4a48'); bar(dx + 9, y0 + hh * 0.78, 1, 2, '#ffd86a');
      return { l: l, chim: [cx0 + 3, cy0], ridge: y0 - rh, mid: x0 + (hw >> 1), y0: y0, hh: hh, hw: hw };
    }
    var h1 = house(62, 58, 5, false), h2 = house(50, 46, 8, true), h3 = house(58, 50, 12, false);
    // la tour de l'horloge : ses aiguilles remontent le temps
    var tw = 40, tower = layer(tw + 12, Math.round(H * 0.74)), g = tower.g, tn = noise(8), brick = inks(['#e8b4a0', '#b888a0', '#7e5c92', '#503c78', '#372a5c']);
    g.drawImage(paint(tw, tower.h - 34, function (x, y) {
      var v = 0.16 + x / tw * 0.66 + (tn(x * 0.25, y * 0.3) - 0.5) * 0.35;
      if (y % 9 === 0 || (x + ((y / 9 | 0) & 1) * 7) % 14 === 0) v += 0.25;
      return ramp(brick, v, x, y);
    }).c, 6, 34);
    for (i = 0; i < 34; i++) { var hf = Math.round((i + 1) / 34 * 26); g.fillStyle = '#46589c'; g.fillRect(26 - hf, i, hf, 1); g.fillStyle = '#303c78'; g.fillRect(26, i, hf, 1); if (i % 4 === 3) { g.fillStyle = '#232c5c'; g.fillRect(26 - hf, i, hf * 2, 1); } }
    g.fillStyle = '#ffd84a'; g.fillRect(25, 0, 2, 3); g.fillStyle = DARK; g.fillRect(4, 34, tw + 4, 2);
    disc(g, 26, 54, 15); g.fillStyle = '#e8b040'; disc(g, 26, 54, 14); g.fillStyle = '#fff4d0'; disc(g, 26, 54, 12);
    g.fillStyle = '#7a4a5c'; for (i = 0; i < 12; i++) g.fillRect(Math.round(26 + Math.cos(i / 12 * TAU) * 10), Math.round(54 + Math.sin(i / 12 * TAU) * 10), 1, 1);
    [[14, 84], [30, 84], [14, 108], [30, 108]].forEach(function (p) { g.fillStyle = DARK; g.fillRect(p[0] - 1, p[1] - 1, 9, 13); g.fillStyle = '#ffd86a'; g.fillRect(p[0], p[1], 7, 11); g.fillStyle = DARK; g.fillRect(p[0] + 3, p[1], 1, 11); });
    var pn = noise(51), stone = inks(['#c08aa8', '#8a5c94', '#644480', '#46306a', '#2e2050']), pave = paint(w, H - street, function (x, y) {
      var row = y / 5 | 0, v = 0.25 + y / 60 + (pn((x + row * 5) / 11 | 0, row * 3) - 0.5) * 0.4;
      if (y < 1) v = 0.05;
      if (y % 5 === 0 || (x + row * 5) % 11 === 0) v += 0.35;
      return ramp(stone, v, x, y);
    });
    var moon = glow(56, '#ffe2c0'), lampGlow = glow(26, '#ffd070'), winGlow = glow(15, '#ffc850');
    var cl = clouds(5, H * 0.1, H * 0.42, ['#5c3488', '#8c4a94', '#c8648e', '#ff9c8c'], { seed: 81, size: 84, v: 1.3, ly: 0.7, lx: 0.2, depth: 1 });
    var bugs = [];
    for (i = 0; i < 12; i++) bugs.push([r() * TAU, 4 + r() * 8, r() * 3 + 1]);
    var cat = art(['.k...k....', '.kk.kk....', '.kkkkk....', '.kykyk....', '.kkkkkkk..', '..kkkkkkk.', '..kkkkkkkk', '..kk..kkkk'], { k: '#241838', y: '#ffe060' });
    return function (t, px) {
      var i, q, x, y;
      cx.drawImage(ciel.c, 0, 0);
      stars.forEach(function (s) { if (Math.sin(t * (1 + s[3]) + s[2]) > -0.4) rect(s[3] > 0.7 ? '#ffffff' : '#a89ad8', s[0], s[1], 1, 1); });
      var mxx = W * 0.62 + px * 1.5, myy = H * 0.24;
      put(moon, mxx - 56, myy - 56); cx.fillStyle = '#fff2dc'; disc(cx, Math.round(mxx), Math.round(myy), 19);
      cx.fillStyle = '#f4d4bc'; disc(cx, Math.round(mxx - 6), Math.round(myy - 5), 4); disc(cx, Math.round(mxx + 6), Math.round(myy + 4), 5); disc(cx, Math.round(mxx - 4), Math.round(myy + 9), 2);
      cl(t, px);
      if (!small) { // le moulin
        var wx = W * 0.4 + px * 2, wy = H * 0.5;
        for (i = 0; i < 40; i++) { var hw = 5 + i * 0.16; rect('#74397c', wx - hw, wy + i, Math.round(hw * 2), 1); rect('#a45490', wx - hw, wy + i, Math.round(hw), 1); }
        for (i = 0; i < 7; i++) rect('#532d74', wx - i, wy - 7 + i, i * 2 + 1, 1);
        rect('#ffcf80', wx - 1, wy + 13, 2, 3);
        for (i = 0; i < 4; i++) {
          var an = t * 0.5 + i * TAU / 4, c = Math.cos(an), s = Math.sin(an);
          for (q = 2; q < 23; q += 0.7) { rect('#43246a', wx + c * q, wy + s * q, 1, 1); if (q > 6) [1.6, 2.6, 3.6].forEach(function (o) { rect(Math.floor(q) % 4 && o < 3.4 ? '#e8a0c0' : '#74397c', wx + c * q - s * o, wy + s * q + c * o, 1, 1); }); }
        }
      }
      put(s1, -M + px * 2, 0); put(s2, -M + px * 4, 0);
      var ox = -M + px * 9, list = small ? [[h1, -0.12], [h2, 0.62]] : [[h1, 0.02], [h2, 0.16], [h3, 0.745]];
      list.forEach(function (o, k) {
        var h = o[0], x = o[1] * w + ox, y = street - h.l.h + 1;
        put(h.l, x, y);
        for (var i = 0; i < 8; i++) { var q = (t * 0.17 + i / 8 + k * 0.3) % 1; cx.globalAlpha = 0.55 * (1 - q); rect('#d8b0d0', x + h.chim[0] - 2 + q * 16 + Math.sin(q * 8 + i) * 2, y + h.chim[1] - 4 - q * 40, 3 + q * 5, 3 + q * 4); }
        cx.globalAlpha = 0.5 + Math.sin(t * 2.2 + k * 2) * 0.08;
        PANES.forEach(function (p) { put(winGlow, x + 8 + h.hw * p[0] - 15, y + h.y0 + h.hh * p[1] - 10); });
        cx.globalAlpha = 1;
      });
      if (!small) {
        x = 0.9 * w + ox - 26; y = street - tower.h + 1;
        put(tower, x, y);
        var a1 = -t * 0.5, a2 = -t * 0.042;
        for (i = 0; i < 10; i++) rect(DARK, x + 26 + Math.sin(a1) * i, y + 54 - Math.cos(a1) * i, 1, 1);
        for (i = 0; i < 6; i++) rect('#c0304c', x + 25.5 + Math.sin(a2) * i, y + 53.5 - Math.cos(a2) * i, 2, 2);
        var cxx = 0.16 * w + ox + h2.mid - 5, cy = street - h2.l.h + h2.ridge - 6; // un chat sur le toit
        put(cat, cxx, cy);
        for (i = 0; i < 9; i++) rect('#241838', cxx + 9 + i * 0.5, cy + 6 - i + Math.sin(t * 1.8 + i * 0.4) * i * 0.3, 1, 2);
      }
      put(pave, ox, street);
      // guirlande de fanions et reverberes
      var x1 = 0.03 * w + ox + 30, x2 = (small ? 0.9 : 0.93) * w + ox, fy = street - (small ? 74 : 88);
      for (i = 0; i <= 60; i++) {
        var f = i / 60, gx = x1 + (x2 - x1) * f, gy = fy + Math.sin(f * Math.PI) * 26 + Math.sin(t * 1.3 + f * 7) * 1.5;
        rect('#2e2050', gx, gy, Math.ceil((x2 - x1) / 60), 1);
        if (i % 3 === 1) for (q = 0; q < 5; q++) rect(['#ff6a6a', '#ffd45a', '#6ac8ff', '#8fe070'][(i / 3 | 0) % 4], gx + q * 0.5 + Math.sin(t * 3 + i) * q * 0.2, gy + 1 + q, 5 - q, 1);
      }
      (small ? [0.5] : [0.265, 0.7]).forEach(function (p, k) {
        var x = p * w + ox, y = street + 5;
        rect('#241838', x, y - 48, 2, 48); rect('#6a4a80', x, y - 48, 1, 48); rect('#241838', x - 2, y - 2, 6, 2);
        cx.globalAlpha = 0.85 + Math.sin(t * 7 + k * 3) * 0.05; put(lampGlow, x - 25, y - 79); cx.globalAlpha = 1;
        rect('#241838', x - 3, y - 58, 8, 10); rect('#fff0b0', x - 2, y - 57, 6, 8); rect('#241838', x - 2, y - 60, 6, 2);
        bugs.forEach(function (b, i) { if (i % 2 === k) rect('#fff8d8', x + 1 + Math.cos(t * b[2] + b[0]) * b[1], y - 53 + Math.sin(t * b[2] * 1.3 + b[0]) * b[1] * 0.7, 1, 1); });
      });
    };
  };
  // ---------------------------------------------------------------- le rivage au couchant
  scenes.get = function () {
    var M = 16, w = W + M * 2, r = rnd(53), small = W < 220, hz = Math.round(H * 0.56), shore = Math.round(H * 0.8), n = noise(44), i;
    var ciel = sky(W, hz + 1, ['#24246a', '#4c3490', '#8a4698', '#d85c86', '#ff8a64', '#ffba64', '#ffe696'], [0, 0.24, 0.44, 0.62, 0.78, 0.9, 1]);
    var sx = Math.round(W * 0.5), sea = sky(W, shore - hz + 30, ['#ffd27c', '#e88a74', '#a85c8c', '#6a4a94', '#40508c', '#2f6a94', '#3f9aa4', '#8fd8c4'], [0, 0.06, 0.16, 0.3, 0.46, 0.62, 0.8, 0.94]);
    var cl = clouds(4, 6, hz * 0.4, ['#5c3c94', '#9a4c98', '#e06a88', '#ff9c74', '#ffd890'], { seed: 91, size: 104, v: 1.2, ly: 0.8, lx: 0.1, depth: 1 });
    var cl2 = clouds(5, hz * 0.5, hz * 0.8, ['#c0588c', '#f07c74', '#ffb06c', '#ffe08c'], { seed: 97, size: 54, v: 0.7, ly: 0.8, lx: 0, depth: 1 });
    var isles = peaks(w, hz + 2, [[w * 0.3, hz * 0.88, 0.32, 0.3], [w * 0.36, hz * 0.92, 0.3, 0.26], [w * 0.68, hz * 0.9, 0.24, 0.3]], { lit: ['#a85a90', '#94508c'], dark: ['#7c4688', '#6c4086'], deep: 30, seed: 4 });
    // la falaise et son phare
    var turf = inks(['#d8e070', '#7cb050', '#3f7c4c', '#28584a']), rock = inks(['#ffb684', '#c87874', '#8a5078', '#583a6c', '#342858']);
    var cw = Math.round(small ? 52 : 116), chh = Math.round(H * 0.36), cliff = paint(cw, chh, function (x, y) {
      var u = x / cw, top = 6 + Math.pow(1 - u, 3) * chh * 0.7 + (n(x * 0.12, 3) - 0.5) * 7;
      if (y < top || x < (n(y * 0.12, 8) - 0.5) * 12 + 4 + y * 0.02) return 0;
      if (y < top + 3 + n(x * 0.4, 6) * 5) return ramp(turf, (y - top) / 7 + n(x, y) * 0.2, x, y);
      return ramp(rock, 0.14 + u * 0.4 + (n(x * 0.1, y * 0.22) - 0.5) * 0.9 + (y - top) / chh * 0.35, x, y);
    });
    var red = inks(['#ff9a7c', '#e0505c', '#983054']), pale = inks(['#fffaea', '#e8c8c4', '#a484a4']), light = paint(24, 76, function (x, y) {
      var half = 6 + (y - 18) * 0.075, d = (x - 11.5) / half, off = Math.abs(x - 11.5);
      if (y < 7) return off < y + 0.6 ? ink(x < 11 ? '#ff7a6a' : '#b03850') : 0;
      if (y < 16) return off < 6 ? ink(off > 5 || x === 11 ? '#48305c' : '#fff6c0') : 0;
      if (y < 18) return off < 9 ? ink('#48305c') : 0;
      return Math.abs(d) > 1 ? 0 : ramp(((y - 18) / 12 | 0) % 2 ? red : pale, 0.45 + d * 0.5, x, y);
    });
    // la plage
    var grain = inks(['#8a6a84', '#e0a880', '#ffd498', '#ffe6b0', '#f4c088', '#c88c78']), sand = paint(w, H - shore + 20, function (x, y) {
      var top = 14 + Math.sin(x * 0.013 + 0.6) * 5;
      return y < top ? 0 : ramp(grain, (y - top) / 62 + 0.12 + (n(x * 0.06, y * 0.2) - 0.5) * 0.3 + (n(x * 0.9, y * 0.9) - 0.5) * 0.16, x, y);
    });
    var hull = art([
      'b..........................................b', 'bbb......................................bbb', '.bdbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbdb.', '.bdlllllllllllllllllllllllllllllllllllllddb.', '..bdmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmddb..',
      '..bdmyymmyymmyymmyymmyymmyymmyymmyymmyyddb..', '...bdmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmddb...', '....bddddddddddddddddddddddddddddddddddb....', '.....bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.....'], { b: '#2c1a3c', d: '#5c3048', m: '#8a4a50', l: '#d88a60', y: '#ffd86a' });
    var chest = art(['...kkkkkkkkkkkkkk...', '..kgbbbbbbbbbbbbgk..', '.kgbllbbbbbbbbbbbgk.', '.kgblbbbbbbbbbbbbgk.', 'kgbbbbbbbbbbbbbbbbgk', 'kggggggggyyggggggggk', 'kkkkkkkkgykgkkkkkkkk', 'kgbbbbbbgyygbbbbbbgk', 'kgbllbbbbggbbbbbbbgk', 'kgblbbbbbbbbbbbbbbgk', 'kgbbbbbbbbbbbbbbbbgk', 'kggggggggggggggggggk', '.kkkkkkkkkkkkkkkkkk.'],
      { k: '#2c1a3c', g: '#e8a83c', y: '#fff0a0', b: '#a0484c', l: '#e07c68' });
    var star = art(['...o...', '...o...', 'ooooooo', '.oolo..', '..ooo..', '.oo.oo.', '.o...o.'], { o: '#ff7a5c', l: '#ffc89c' }), shell = art(['..www..', '.wpwpw.', 'wpwpwpw', 'wpwpwpw', '.wpwpw.', '..www..'], { w: '#fff4e8', p: '#f0a8b0' });
    var halo = glow(72, '#fff0a8'), lamp = glow(24, '#fff6c0'), BARK = ['#e89a78', '#b06c64', '#8a5460', '#74465c', '#5c3854', '#472c4c'];
    function palm(x, y, h, t, dir) {
      var i, q, k, bx = x;
      for (i = 0; i < h; i++) {
        k = i / h; bx = x + dir * Math.pow(k, 1.7) * h * 0.34 + Math.sin(t * 0.6) * k * k * 2;
        for (q = 0; q < 6 - k * 2.4; q++) rect(i % 5 === 0 ? BARK[5] : BARK[q], bx + q - 2, y - i, 1, 1);
      }
      for (i = 0; i < 9; i++) {
        var a = -Math.PI * (i / 8) + Math.sin(t * 0.9 + i) * 0.05, len = h * (i === 4 ? 0.2 : 0.52 + (i % 3) * 0.06), sun = i > 4;
        for (q = 0; q < len; q++) {
          k = q / len;
          var fx = bx + Math.cos(a) * q, fy = y - h + Math.sin(a) * q * 0.72 + k * k * len * 0.72 + Math.sin(t * 1.4 + i + k * 3) * k * 1.6, leaf = Math.sin(k * Math.PI) * 5 + 1;
          rect('#1f5c50', fx, fy, 1, Math.round(leaf)); rect(sun ? '#3f9458' : '#2f7c54', fx, fy, 1, Math.round(leaf * 0.55)); if (q % 2) rect(sun ? '#b8d860' : '#5cb05c', fx, fy, 1, 1);
        }
      }
      rect('#5c3040', bx - 3, y - h + 1, 3, 3); rect('#74465c', bx + 1, y - h + 2, 3, 3); rect('#5c3040', bx - 1, y - h + 3, 3, 3);
    }
    function grown(h, dir, phase) {
      var ox = Math.round(h * (dir > 0 ? 0.4 : 0.9)), lh = Math.round(h * 1.5), draw = slow(h * 1.5, lh, 12, function (t) { palm(ox, lh - 3, h, t + phase, dir); });
      return function (t, x, y) { draw(t, x - ox, y - lh + 3); };
    }
    var tall = grown(small ? 84 : Math.round(H * 0.52), 1, 0), short = grown(Math.round(H * 0.4), -0.5, 2);
    var surf = slow(w, 46, 15, function (t) { // les vagues sur le sable
      for (var ww = 0; ww < 2; ww++) {
        var ph = (t * 0.16 + ww * 0.5) % 1, reach = Math.sin(ph * Math.PI) * 13 - 3;
        for (var xx = 0; xx < w; xx += 2) {
          var edge = Math.round(14 + Math.sin(xx * 0.013 + 0.6) * 5 + reach + Math.sin(xx * 0.09 + ww * 2 + t * 0.4) * 2);
          if (ww === 0) rect('#5cb4b4', xx, 8, 2, Math.max(0, edge - 8));
          cx.globalAlpha = 0.95 - ph * 0.5; rect('#fffaf0', xx, edge, 2, 1 + (xx * 7 % 5 < 2 ? 1 : 0)); rect('#c8f0e4', xx, edge - 2, 2, 1); cx.globalAlpha = 1;
        }
      }
    });
    var gulls = [];
    for (i = 0; i < 5; i++) gulls.push([r() * TAU, 20 + r() * 40, 0.2 + r() * 0.2, r()]);
    return function (t, px) {
      var i, k, q, y, x0 = sx + px * 1.5;
      cx.drawImage(ciel.c, 0, 0);
      cx.globalAlpha = 0.9 + Math.sin(t * 0.7) * 0.08; put(halo, x0 - 72, hz - 80); cx.globalAlpha = 1;
      cx.fillStyle = '#fff6cc'; disc(cx, Math.round(x0), hz - 8, 22);
      cl(t, px); cl2(t, px * 2); put(isles, -M + px * 2, 0);
      cx.drawImage(sea.c, 0, hz);
      for (y = 1; y < shore - hz + 8; y++) { // reflets du soleil et houle
        k = y / (shore - hz);
        var a = Math.sin(t * 2 + y * 2.3) * 0.5 + Math.sin(t * 1.1 + y * 0.7) * 0.5, seg = 20 - k * 6 + a * 8;
        if (y % 2) rect(a > 0.1 ? '#fff6cc' : '#ffcf80', x0 - seg / 2 + Math.sin(y * 1.9 + t) * (2 + k * 5), hz + y, Math.round(seg), 1);
        if (y % 5 === 2) for (q = 0; q < W / 40; q++) rect(k < 0.3 ? '#ffb48c' : k < 0.6 ? '#8c8cc4' : '#8fd8d8', (q * 67 + y * 29 + t * (3 + k * 9)) % (W + 20) - 10, hz + y, Math.round(3 + k * 9 + Math.sin(t + q + y) * 2), 1);
      }
      // le voilier
      var bx = Math.round((small ? W * 0.5 : W * 0.29) + Math.sin(t * 0.05) * W * 0.05 + px * 3), by = Math.round(hz + 14 + Math.sin(t * 1.1) * 1.4), tilt = Math.round(Math.sin(t * 0.9));
      rect('#2c1a3c', bx - 1, by - 46, 2, 47); rect('#2c1a3c', bx - 15, by - 34, 1, 35);
      function sail(x, y, rows, w0, slope, puff, red0, red1, pale) {
        for (var i = 0; i < rows; i++) {
          var ww = Math.round(w0 + i * slope + Math.sin(i / rows * Math.PI) * puff + Math.sin(t * 1.6) * 0.8);
          rect(pale, x, y + i, ww, 1); rect('#e8a490', x + Math.round(ww * 0.62), y + i, ww - Math.round(ww * 0.62), 1); if (i > red0 && i < red1) rect('#d8505c', x, y + i, ww, 1);
        }
      }
      sail(bx + 2 + tilt, by - 42, 30, 7, 0.36, 5, 11, 16, '#ffe8c8'); sail(bx - 14 + tilt, by - 31, 24, 4, 0.3, 4, 8, 12, '#f8d4b8');
      for (i = 0; i < 7; i++) rect('#ffd45a', bx + 1 + i, by - 48 + Math.round(Math.sin(t * 5 - i) * 0.7), 1, 3);
      put(hull, bx - 22, by - 2); for (i = 0; i < 9; i++) rect('#fff0d8', bx - 20 + i * 5 + Math.sin(t * 3 + i) * 2, by + 6, 3, 1);
      // le phare et son faisceau
      var lx = W - (small ? 26 : cw * 0.4) + px * 5, ly = hz - chh * 0.52 + 14, beam = t * 0.55, c = Math.cos(beam), L = c * W * 0.75, yy = ly - 56;
      put(cliff, W - cw + M - 4 + px * 5, hz - chh * 0.52); put(light, lx - 12, ly - 68);
      cx.globalAlpha = 0.18 + 0.2 * Math.abs(c); cx.fillStyle = '#fff6c0';
      for (i = 0; i < 40; i++) { k = i / 40; var hh = 2 + k * 15; cx.fillRect(Math.round(c < 0 ? lx + L * (k + 0.025) : lx + L * k), Math.round(yy - hh / 2 + Math.sin(beam) * k * 7), Math.ceil(Math.abs(L) / 40) + 1, Math.round(hh)); }
      cx.globalAlpha = 1; put(lamp, lx - 24, yy - 24);
      gulls.forEach(function (g) {
        var a = t * g[2] + g[0], gx = W * (0.3 + g[3] * 0.5) + Math.cos(a) * g[1] * 1.6, gy = hz * 0.5 + Math.sin(a * 1.3) * g[1] * 0.4, up = Math.sin(t * 6 + g[0]) > 0 ? 2 : 0;
        rect('#fff4e4', gx - 3, gy - up, 2, 1); rect('#fff4e4', gx - 1, gy, 3, 1); rect('#fff4e4', gx + 2, gy - up, 2, 1);
      });
      put(sand, -M + px * 7, shore - 20); surf(t, -M + px * 7, shore - 20);
      var ox = px * 9;
      put(star, W * 0.36 + ox, H - 22); put(shell, W * 0.62 + ox, H - 16); put(shell, W * 0.2 + ox, H - 12);
      if (!small) {
        put(chest, W * 0.83 + ox, H - 40);
        var g2 = Math.round(Math.sin(t * 2.2) * 2), gx = Math.round(W * 0.83 + 14 + ox), gy = H - 38;
        if (g2 > 0) { rect('#ffffff', gx - g2, gy, 1 + 2 * g2, 1); rect('#ffffff', gx, gy - g2, 1, 1 + 2 * g2); }
      }
      tall(t, W * (small ? 0.06 : 0.09) + ox, H - 14); if (!small) short(t, W * 0.035 + ox, H - 6);
    };
  };
  // ---------------------------------------------------------------- boucle
  // app.js lance ce fichier dans un fil a part (OffscreenCanvas), ou dans la page si le navigateur ne sait pas faire
  var still = false, paused = false, last = 0;
  // le paysage reste derriere le texte : chacun perd de sa lumiere, les plus clairs davantage (plein jour, nuages, neige)
  var DIM = { game: 0.32, chars: 0.46, scores: 0.32, get: 0.34 };
  var tick = typeof requestAnimationFrame === 'function' ? requestAnimationFrame.bind(null) : function (f) { setTimeout(function () { f(performance.now()); }, 33); };

  function size(vw, vh) {
    var s = Math.max(2, Math.round(vh / 270));
    if (vw / s > 720) s = Math.ceil(vw / 720);
    var w = Math.ceil(vw / s), h = Math.ceil(vh / s);
    if (w === W && s === S && Math.abs(h - H) < 30 && cur) return; // barre d'adresse d'un telephone : rien a refaire
    S = s; W = w; H = h;
    cv.width = W; cv.height = H;
    (api.fit || postMessage)([W * S, H * S, S]);
    cx = cv.getContext('2d'); cx.imageSmoothingEnabled = false;
    made = {};
    turn(name);
    if (still) frame(20);
  }
  function turn(n) {
    name = n;
    if (!made[n]) made[n] = scenes[n]();
    cur = made[n];
  }
  // changement de paysage : l'image se ferme en rond, puis s'ouvre sur le suivant
  var iris = null, CLOSE = 240, OPEN = 420;
  function show(n) {
    if (!scenes[n]) n = 'game';
    if (still) { turn(n); frame(20); return; }
    if (iris) iris.to = n; else if (n !== name) iris = { to: n, t0: 0 };
  }
  function hole(r) {
    var x = W >> 1, y = H >> 1;
    cx.fillStyle = '#080614';
    for (var i = 0; i < H; i++) {
      var d = i - y, hw = Math.abs(d) < r ? Math.round(Math.sqrt(r * r - d * d)) : -1;
      if (hw < 0) cx.fillRect(0, i, W, 1);
      else if (hw < x + 1) { cx.fillRect(0, i, x - hw, 1); cx.fillRect(x + hw, i, W - x - hw, 1); }
    }
  }
  function frame(t) {
    mx += (tx - mx) * 0.06; my += (ty - my) * 0.06;
    cur(t, -mx - Math.sin(t * 0.11) * 0.35, -my);
    // flou d'une vieille tele : chaque point se fond dans ses voisins (l'ecran l'agrandit ensuite en douceur)
    cx.globalAlpha = 0.5; cx.drawImage(cv, 1, 0); cx.drawImage(cv, 0, 1);
    cx.globalAlpha = DIM[name] || 0.16; cx.fillStyle = '#08081c'; cx.fillRect(0, 0, W, H);
    cx.globalAlpha = 1;
  }
  function loop(ms) {
    tick(loop);
    if (paused || ms - last < (iris ? 15 : 30)) return;
    last = ms;
    if (iris) {
      if (!iris.t0) iris.t0 = ms;
      var k = (ms - iris.t0) / CLOSE, far = Math.sqrt(W * W + H * H) / 2 + 2;
      if (!iris.open && k >= 1) { turn(iris.to); iris.open = 1; iris.t0 = ms = last = performance.now(); k = 0; }
      if (iris.open) k = (ms - iris.t0) / OPEN;
      frame(ms / 1000 + 20);
      hole(iris.open ? far * k * k : far * (1 - k) * (1 - k));
      if (iris.open && k >= 1) { var next = iris.to; iris = null; if (next !== name) show(next); }
      return;
    }
    frame(ms / 1000 + 20);
  }
  var api = {
    start: function (canvas, n, calm, vw, vh) { cv = canvas; name = scenes[n] ? n : 'game'; still = calm; size(vw, vh); if (!still) loop(performance.now()); },
    show: show,
    size: size,
    mouse: function (x, y) { tx = x; ty = y; },
    pause: function (v) { paused = v; },
    warm: function (n) { if (scenes[n] && !made[n] && !iris && !still) made[n] = scenes[n](); } // l'onglet survole est pret avant le clic
  };
  if (typeof document === 'undefined') self.onmessage = function (e) { api[e.data[0]].apply(null, e.data.slice(1)); };
  else window.Decor = api;
})();
