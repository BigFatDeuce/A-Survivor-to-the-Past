(function () {
  var L = window.I18N || {};
  var sel = document.getElementById('lang');
  function pick() {
    try { var s = localStorage.getItem('lang'); if (s && L[s]) return s; } catch (e) {}
    var want = (navigator.languages || [navigator.language || 'en']);
    for (var i = 0; i < want.length; i++) {
      var c = String(want[i]).slice(0, 2).toLowerCase();
      if (L[c]) return c;
    }
    return 'en';
  }
  function apply(code) {
    var d = L[code]; if (!d) return;
    document.documentElement.lang = code;
    var els = document.querySelectorAll('[data-i]');
    for (var i = 0; i < els.length; i++) {
      var k = els[i].getAttribute('data-i');
      if (d[k] !== undefined) els[i].innerHTML = d[k];
    }
    var caps = document.querySelectorAll('img[data-alt]');
    for (var j = 0; j < caps.length; j++) {
      var a = d[caps[j].getAttribute('data-alt')];
      if (a !== undefined) caps[j].alt = a.replace(/<[^>]*>/g, '');
    }
    sel.value = code;
  }
  sel.addEventListener('change', function () {
    try { localStorage.setItem('lang', sel.value); } catch (e) {}
    apply(sel.value);
    board.lang();
    hall.lang();
    history.lang();
    archiveTitle();
  });

  // Classement mondial (/api/scores du worker), charge quand la section devient visible
  // pseudo avec la couleur de son titre ; titres 4 a 8 : cadre dore autour du pseudo (offrandes du jeu 1.1.5)
  function nameCell(tr, e) {
    var who = tr.insertCell(), title = e.title & 15, p = Math.min(e.title >> 4, 3), f = document.createElement('span');
    f.textContent = e.name;
    f.className = title > 3 ? 'frame f' + Math.min(title - 3, 5) : title ? 't' + title : '';
    who.appendChild(f);
    // 1.5.0 : prestige (16 par triangle) : Triforce, en bas a gauche, en bas a droite, puis en haut
    if (p > 0) {
      var tri = function (x, y, on) { return '<path d="M' + x + ' ' + y + 'l4 7h-8z" fill="' + (on ? '#ffd23c' : '#5c5868') + '"/>'; };
      f = document.createElement('span');
      f.className = 'tri' + (p > 2 ? ' full' : '');
      f.innerHTML = '<svg width="17" height="15" viewBox="0 0 17 15" role="img" aria-label="Prestige ' + p + '">' + tri(8.5, 0, p > 2) + tri(4, 8, true) + tri(13, 8, p > 1) + '</svg>';
      who.appendChild(f);
    }
  }

  // 1.5.0 : archive.html (data-archive) : classements d'avant la 1.5.0, figes dans archive.json (make_archive.py)
  var old = document.getElementById('archive'), oldData = null;
  function archiveTitle() {
    var h = old || document.getElementById('archive-link');
    if (h) h.textContent = (L[sel.value] || L.en).board.archive;
  }

  // 1.2.3 : palmares du defi du jour (/api/daily/medals) ; 1.3.0 : Legendes d'Hyrule (/api/legends, medailles
  // des classements des stages) ; top 10 ici, top 500 sur hall.html (data-all)
  function hallTable(id, url, field, title, about, none, detail) {
    var tb = document.getElementById(id);
    if (!tb) return { lang: function () {} };
    var all = tb.hasAttribute('data-all'), data = null, st = 'idle';
    if (old) url = 'archive.json';
    function render() {
      var t = (L[sel.value] || L.en).board, b = tb.tBodies[0];
      document.getElementById(id + '-h').textContent = title(t) + (all && !old ? ' — Top 500' : '');
      document.getElementById(id + '-h-player').textContent = t.player;
      document.getElementById(id + '-msg').textContent = st === 'loading' ? t.loading : st === 'failed' ? t.failed
        : data && !data[field].length ? t[none] : about ? t[about] : '';
      b.textContent = '';
      if (data) data[field].slice(0, all ? 500 : 10).forEach(function (e) {
        var tr = b.insertRow();
        tr.insertCell().textContent = e.rank;
        nameCell(tr, e);
        tr.insertCell().textContent = t[detail].replace('{g}', e.gold).replace('{s}', e.silver)
          .replace('{b}', e.bronze).replace('{n}', e.played);
      });
    }
    function load() {
      st = 'loading'; render();
      fetch(url).then(function (r) { if (!r.ok) throw r; return r.json(); })
        .then(function (d) { data = d; st = 'done'; render(); })
        .catch(function () { st = 'failed'; render(); });
    }
    render();
    if (all || !('IntersectionObserver' in window)) load();
    else new IntersectionObserver(function (es, o) { if (es[0].isIntersecting) { o.disconnect(); load(); } }).observe(tb);
    return { lang: render };
  }
  var halls = [
    hallTable('md', '/api/daily/medals', 'medals', function (t) { return t.medals + ' (' + t.daily + ')'; }, '', 'medals_none', 'medals_detail'),
    hallTable('lg', '/api/legends', 'legends', function (t) { return t.legends; }, 'legends_about', 'legends_none', 'legends_detail')
  ];
  var hall = { lang: function () { halls.forEach(function (h) { h.lang(); }); } };

  // 1.3.3 : podiums de tous les defis du jour termines (/api/daily/history?days=all), du plus recent au plus ancien
  var history = (function () {
    var tb = document.getElementById('hs');
    if (!tb) return { lang: function () {} };
    var data = null, st = 'idle';
    function render() {
      var code = sel.value, d = L[code] || L.en, t = d.board, b = tb.tBodies[0];
      var name = function (c) { return t.chars[c] || L.en.board.chars[c] || c; };
      document.getElementById('hs-h').textContent = t.history + ' (' + t.daily + ')';
      document.getElementById('hs-h-date').textContent = d.ui_date;
      document.getElementById('hs-h-stage').textContent = t.stage;
      document.getElementById('hs-h-char').textContent = t.char;
      document.getElementById('hs-msg').textContent = st === 'loading' ? t.loading : st === 'failed' ? t.failed : '';
      b.textContent = '';
      if (data) data.days.forEach(function (day) {
        var tr = b.insertRow();
        tr.insertCell().textContent = new Date(day.day * 86400000).toLocaleDateString(code, { timeZone: 'UTC', year: 'numeric', month: 'short', day: 'numeric' });
        tr.insertCell().textContent = t.maps[day.map] || day.map;
        tr.insertCell().textContent = name(day.character);
        for (var k = 0; k < 3; k++) {
          var e = day.scores[k];
          if (!e) { tr.insertCell(); continue; }
          nameCell(tr, e);
          var td = tr.cells[tr.cells.length - 1], sc = document.createElement('small');
          td.className = (td.className ? td.className + ' ' : '') + 'pod';
          sc.textContent = e.score.toLocaleString(code);
          td.appendChild(sc);
        }
      });
    }
    function load() {
      st = 'loading'; render();
      fetch('/api/daily/history?days=all').then(function (r) { if (!r.ok) throw r; return r.json(); })
        .then(function (d) { data = d; st = 'done'; render(); })
        .catch(function () { st = 'failed'; render(); });
    }
    render();
    if (!('IntersectionObserver' in window)) load();
    else new IntersectionObserver(function (es, o) { if (es[0].isIntersecting) { o.disconnect(); load(); } }).observe(tb);
    return { lang: render };
  })();

  var board = (function () {
    var lb = document.getElementById('lb');
    if (!lb) return { lang: function () {} };
    function $(id) { return document.getElementById(id); }
    var map = $('lb-map'), mode = $('lb-mode'), msg = $('lb-msg'), body = lb.tBodies[0];
    // top 10 ici, top 500 sur hall.html (data-all, sans le defi du jour)
    var data = null, status = 'idle', all = lb.hasAttribute('data-all');
    // 1.2.3 : top 10 du defi du jour en cours (/api/daily), difficulte toujours Heros
    var dl = $('dl'), dbody = dl && dl.tBodies[0], daily = null, dstatus = 'idle';
    function T() { return (L[sel.value] || L.en).board; }
    function chars(id) {
      return String(id).split(',').map(function (c) { return T().chars[c] || L.en.board.chars[c] || c; }).join(' + ');
    }
    // 1.5.0 : Boss Rush : pas de score, un temps (une heure moins les points, en centiemes)
    function rushTime(s) { var c = 360000 - s; return Math.floor(c / 6000) + ':' + ('0' + Math.floor(c / 100) % 60).slice(-2) + '.' + ('0' + c % 100).slice(-2); }
    function time(t) { t = Math.floor(t); return Math.floor(t / 60) + ':' + ('0' + t % 60).slice(-2); }
    function cell(tr, text, cls) { var td = tr.insertCell(); td.textContent = text; if (cls) td.className = cls; return td; }
    function options(s, items, keep) {
      var v = s.value; s.textContent = '';
      items.forEach(function (it) { var o = document.createElement('option'); o.value = it[0]; o.textContent = it[1]; s.appendChild(o); });
      if (keep && v) s.value = v;
      if (s.selectedIndex < 0) s.selectedIndex = 0;
    }
    function render() {
      var t = T();
      $('lb-l-stage').textContent = t.stage; $('lb-l-mode').textContent = t.mode;
      ['player', 'char', 'score', 'time', 'kills', 'diff'].forEach(function (k) { $('lb-h-' + k).textContent = t[k]; });
      if (map.value === 'boss_rush') $('lb-h-score').textContent = t.time;
      $('lb-legend').textContent = t.legend;
      options(map, Object.keys(t.maps).filter(function (k) { return !old || !oldData || oldData.boards[k + '|1']; }).map(function (k) { return [k, t.maps[k]]; }), true);
      var modes = [['1', t.solo]];
      for (var n = 2; n <= 4; n++) modes.push([String(n), t.coop.replace('{n}', n)]);
      options(mode, modes, true);
      body.textContent = '';
      msg.textContent = status === 'loading' ? t.loading : status === 'failed' ? t.failed : '';
      if (all) $('world').textContent = (L[sel.value] || L.en).ui_scores_h + (old ? '' : ' — Top 500');
      var sep = sel.value === 'fr' ? ' : ' : ': ';
      if (dbody) {
      $('dl-h').textContent = t.daily;
      ['player', 'char', 'score', 'time', 'kills'].forEach(function (k) { $('dl-h-' + k).textContent = t[k]; });
      dbody.textContent = '';
      $('dl-msg').textContent = dstatus === 'loading' ? t.loading : dstatus === 'failed' ? t.failed
        : daily ? t.stage + sep + (t.maps[daily.map] || daily.map) + ' · ' + t.char + sep + chars(daily.character)
          + (daily.scores.length ? '' : ' — ' + t.empty) : '';
      if (daily) daily.scores.slice(0, 10).forEach(function (e) { row(dbody, e, false); });
      }
      if (!data) return;
      if (!data.scores.length) msg.textContent = t.empty;
      data.scores.slice(0, all ? 500 : 10).forEach(function (e) { row(body, e, true); });
    }
    function row(tb, e, diff) {
      var t = T();
      {
        var tr = tb.insertRow();
        tr.className = e.won ? 'won' : 'lost';
        cell(tr, e.rank);
        nameCell(tr, e);
        cell(tr, chars(e.character));
        cell(tr, diff && map.value === 'boss_rush' ? rushTime(e.score) : e.score.toLocaleString(sel.value), 'num');
        cell(tr, e.won ? t.won : time(e.time), e.won ? 'num run-won' : 'num');
        cell(tr, e.kills.toLocaleString(sel.value), 'num');
        if (diff) cell(tr, t.diffs[e.difficulty] || '');
      }
    }
    function load() {
      status = 'loading'; data = null; render();
      if (old) {
        (oldData ? Promise.resolve(oldData) : fetch('archive.json').then(function (r) { if (!r.ok) throw r; return r.json(); }))
          .then(function (d) { oldData = d; data = { scores: d.boards[map.value + '|' + mode.value] || [] }; status = 'done'; render(); })
          .catch(function () { status = 'failed'; render(); });
        return;
      }
      var q = 'map=' + encodeURIComponent(map.value) + '&players=' + mode.value;
      fetch('/api/scores?' + q + (all ? '&top=500' : '')).then(function (r) { if (!r.ok) throw r; return r.json(); })
        .then(function (d) { data = d; status = 'done'; render(); })
        .catch(function () { status = 'failed'; render(); });
    }
    map.addEventListener('change', load);
    mode.addEventListener('change', load);
    render();
    var started = false;
    function start() {
      if (started) return;
      started = true; load();
      if (!dbody) return;
      dstatus = 'loading';
      fetch('/api/daily').then(function (r) { if (!r.ok) throw r; return r.json(); })
        .then(function (d) { daily = d; dstatus = 'done'; render(); })
        .catch(function () { dstatus = 'failed'; render(); });
    }
    if (!all && 'IntersectionObserver' in window) {
      new IntersectionObserver(function (es, o) { if (es[0].isIntersecting) { o.disconnect(); start(); } }).observe(dl || lb);
    } else start();
    return { lang: render };
  })();
  apply(pick());
  board.lang();
  hall.lang();
  history.lang();
  archiveTitle();
})();
