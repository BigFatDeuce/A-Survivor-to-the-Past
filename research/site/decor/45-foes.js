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

