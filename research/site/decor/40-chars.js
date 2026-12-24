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
