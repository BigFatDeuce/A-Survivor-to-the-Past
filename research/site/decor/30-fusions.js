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

