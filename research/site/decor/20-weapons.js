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

