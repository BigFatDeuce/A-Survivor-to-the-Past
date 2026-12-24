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

