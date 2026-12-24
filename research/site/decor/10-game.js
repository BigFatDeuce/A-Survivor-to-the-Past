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

