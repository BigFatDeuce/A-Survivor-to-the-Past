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

