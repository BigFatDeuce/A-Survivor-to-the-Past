  // ---------------------------------------------------------------- boucle
  // app.js lance ce fichier dans un fil a part (OffscreenCanvas), ou dans la page si le navigateur ne sait pas faire
  var still = false, paused = false, last = 0;
  // le paysage reste derriere le texte : chacun perd de sa lumiere, les plus clairs davantage (plein jour, nuages, neige)
  var DIM = { game: 0.32, chars: 0.46, scores: 0.32, get: 0.34 };
  var tick = typeof requestAnimationFrame === 'function' ? requestAnimationFrame.bind(null) : function (f) { setTimeout(function () { f(performance.now()); }, 33); };

  function size(vw, vh) {
    var s = Math.max(2, Math.round(vh / 270));
    if (vw / s > 720) s = Math.ceil(vw / 720);
    var w = Math.ceil(vw / s), h = Math.ceil(vh / s);
    if (w === W && s === S && Math.abs(h - H) < 30 && cur) return; // barre d'adresse d'un telephone : rien a refaire
    S = s; W = w; H = h;
    cv.width = W; cv.height = H;
    (api.fit || postMessage)([W * S, H * S, S]);
    cx = cv.getContext('2d'); cx.imageSmoothingEnabled = false;
    made = {};
    turn(name);
    if (still) frame(20);
  }
  function turn(n) {
    name = n;
    if (!made[n]) made[n] = scenes[n]();
    cur = made[n];
  }
  // changement de paysage : l'image se ferme en rond, puis s'ouvre sur le suivant
  var iris = null, CLOSE = 240, OPEN = 420;
  function show(n) {
    if (!scenes[n]) n = 'game';
    if (still) { turn(n); frame(20); return; }
    if (iris) iris.to = n; else if (n !== name) iris = { to: n, t0: 0 };
  }
  function hole(r) {
    var x = W >> 1, y = H >> 1;
    cx.fillStyle = '#080614';
    for (var i = 0; i < H; i++) {
      var d = i - y, hw = Math.abs(d) < r ? Math.round(Math.sqrt(r * r - d * d)) : -1;
      if (hw < 0) cx.fillRect(0, i, W, 1);
      else if (hw < x + 1) { cx.fillRect(0, i, x - hw, 1); cx.fillRect(x + hw, i, W - x - hw, 1); }
    }
  }
  function frame(t) {
    mx += (tx - mx) * 0.06; my += (ty - my) * 0.06;
    cur(t, -mx - Math.sin(t * 0.11) * 0.35, -my);
    // flou d'une vieille tele : chaque point se fond dans ses voisins (l'ecran l'agrandit ensuite en douceur)
    cx.globalAlpha = 0.5; cx.drawImage(cv, 1, 0); cx.drawImage(cv, 0, 1);
    cx.globalAlpha = DIM[name] || 0.16; cx.fillStyle = '#08081c'; cx.fillRect(0, 0, W, H);
    cx.globalAlpha = 1;
  }
  function loop(ms) {
    tick(loop);
    if (paused || ms - last < (iris ? 15 : 30)) return;
    last = ms;
    if (iris) {
      if (!iris.t0) iris.t0 = ms;
      var k = (ms - iris.t0) / CLOSE, far = Math.sqrt(W * W + H * H) / 2 + 2;
      if (!iris.open && k >= 1) { turn(iris.to); iris.open = 1; iris.t0 = ms = last = performance.now(); k = 0; }
      if (iris.open) k = (ms - iris.t0) / OPEN;
      frame(ms / 1000 + 20);
      hole(iris.open ? far * k * k : far * (1 - k) * (1 - k));
      if (iris.open && k >= 1) { var next = iris.to; iris = null; if (next !== name) show(next); }
      return;
    }
    frame(ms / 1000 + 20);
  }
  var api = {
    start: function (canvas, n, calm, vw, vh) { cv = canvas; name = scenes[n] ? n : 'game'; still = calm; size(vw, vh); if (!still) loop(performance.now()); },
    show: show,
    size: size,
    mouse: function (x, y) { tx = x; ty = y; },
    pause: function (v) { paused = v; },
    warm: function (n) { if (scenes[n] && !made[n] && !iris && !still) made[n] = scenes[n](); } // l'onglet survole est pret avant le clic
  };
  if (typeof document === 'undefined') self.onmessage = function (e) { api[e.data[0]].apply(null, e.data.slice(1)); };
  else window.Decor = api;
})();
