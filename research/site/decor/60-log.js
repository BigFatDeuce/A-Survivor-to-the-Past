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
