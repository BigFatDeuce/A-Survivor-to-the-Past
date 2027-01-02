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
