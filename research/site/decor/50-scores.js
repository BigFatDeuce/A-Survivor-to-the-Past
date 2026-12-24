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
