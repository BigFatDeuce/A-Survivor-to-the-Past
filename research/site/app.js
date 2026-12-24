// Site du jeu (1.5.1) : langue, onglets, musique, armes et fusions, personnages, classements.
// DATA est rempli par research/tools/make_site.py ; les textes viennent de i18n/<langue>.json.
(() => {
  'use strict';
  const D = /*DATA*/null;
  const page = document.documentElement, calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
  page.classList.add('wait');

  // el('a.btn gold', { href }, enfants...) : un enfant est un texte, un element ou rien
  function el(tag, props, ...kids) {
    const [name, ...cls] = tag.split('.'), e = document.createElement(name);
    if (cls.length) e.className = cls.join(' ');
    for (const [k, v] of Object.entries(props || {})) {
      if (v === undefined || v === null || v === false) continue;
      if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
      else if (k.startsWith('--')) e.style.setProperty(k, v);
      else e.setAttribute(k, v === true ? '' : v);
    }
    e.append(...kids.flat(3).filter((k) => k !== null && k !== undefined && k !== false));
    return e;
  }
  const ic = (n) => el('i.ic.i-' + n, { 'aria-hidden': 'true' }), it = (n, title) => el('i.it.it-' + n, title ? { title, role: 'img', 'aria-label': title } : { 'aria-hidden': 'true' });
  // les reponses du serveur servent une minute, les fichiers du site toute la visite
  const fetched = new Map();
  function get(url, json) {
    const old = fetched.get(url);
    if (old && (!url.startsWith('/api/') || Date.now() - old.at < 60000)) return old;
    const p = fetch(url).then((r) => { if (!r.ok) throw new Error(r.status); return json ? r.json() : r.text(); });
    p.at = Date.now();
    p.catch(() => fetched.delete(url));
    fetched.set(url, p);
    return p;
  }
  const keep = { get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }, set(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* mode prive */ } } };

  // ---------------------------------------------------------------- paysage anime, dans un fil a part si le navigateur sait faire : la page reste fluide
  const decor = (() => {
    // hauteur sans la barre d'adresse des telephones (100lvh) : le paysage ne change pas de taille quand elle se cache
    const cv = $('#sky'), name = location.hash.slice(1).split('/')[0], tall = el('i'), view = () => [innerWidth, Math.max(innerHeight, tall.offsetHeight)];
    tall.style.cssText = 'position:fixed;top:0;height:100lvh;visibility:hidden;pointer-events:none';
    document.body.append(tall);
    const first = [name || 'game', calm, ...view()];
    let seen = String(view());
    let tell, held = [];
    if (cv.transferControlToOffscreen && window.Worker) {
      const w = new Worker('scene.js'), off = cv.transferControlToOffscreen();
      w.onmessage = (e) => { cv.style.width = e.data[0] + 'px'; cv.style.height = e.data[1] + 'px'; };
      w.postMessage(['start', off, ...first], [off]);
      tell = (...m) => w.postMessage(m);
    } else {
      const s = el('script', { src: 'scene.js' });
      tell = (...m) => held.push(m);
      s.onload = () => { Decor.start(cv, ...first); tell = (f, ...a) => Decor[f](...a); held.forEach((m) => tell(...m)); };
      document.head.append(s);
    }
    let resized = 0, moved = 0;
    addEventListener('resize', () => { clearTimeout(resized); resized = setTimeout(() => { if (seen !== (seen = String(view()))) tell('size', ...view()); }, 150); });
    addEventListener('pointermove', (e) => { if (e.timeStamp - moved > 40) { moved = e.timeStamp; tell('mouse', e.clientX / innerWidth * 2 - 1, e.clientY / innerHeight * 2 - 1); } }, { passive: true });
    document.addEventListener('visibilitychange', () => tell('pause', document.hidden));
    let over = 0;
    for (const a of $$('.tabs a')) {
      a.addEventListener('pointerenter', () => { over = setTimeout(() => tell('warm', a.hash.slice(1)), 90); });
      a.addEventListener('pointerleave', () => clearTimeout(over));
    }
    return (...m) => tell(...m);
  })();

  // ---------------------------------------------------------------- langue
  let T = null, lang = 'en';
  const say = (k, v = {}) => T.b[k].replace(/\{(\w+)\}/g, (m, x) => (x in v ? v[x] : m));
  const num = (n) => Number(n).toLocaleString(lang);
  function wanted() {
    const s = keep.get('lang');
    if (D.langs.includes(s)) return s;
    return (navigator.languages || [navigator.language || 'en']).map((l) => String(l).slice(0, 2).toLowerCase()).find((l) => D.langs.includes(l)) || 'en';
  }
  async function speak(code) {
    try { T = await get(`i18n/${code}.json?v=${D.vt}`, true); } catch (e) { if (code !== 'en') return speak('en'); throw e; }
    lang = code;
    page.lang = code;
    $('#lang').value = code;
    for (const e of $$('[data-i]')) { const v = T.t[e.dataset.i]; if (v !== undefined) e.innerHTML = v; }
    for (const a of $$('.slots [data-w]')) $('span', a).textContent = T.w[a.dataset.w][0];
    for (const b of $$('.book')) b.classList.toggle('mine', b.lang === code);
    for (const t of $$('.sys .tag')) t.textContent = T.t.yours;
    $('#hero-find').setAttribute('placeholder', T.t.search);
    music.label();
    page.classList.remove('wait');
    route(true);
  }
  $('#lang').addEventListener('change', (e) => { keep.set('lang', e.target.value); speak(e.target.value); });

  // ---------------------------------------------------------------- musique : douce, au premier geste du visiteur (regle des navigateurs)
  const music = (() => {
    const b = $('#music'), VOL = 0.16;
    let on = keep.get('music') !== 'off', cx = null, gain = null, src = null, hush = false;
    async function start() {
      if (cx) return;
      cx = new (window.AudioContext || window.webkitAudioContext)();
      gain = cx.createGain(); gain.gain.value = 0; gain.connect(cx.destination);
      const kinds = document.createElement('audio').canPlayType('audio/ogg; codecs="vorbis"') ? ['ogg', 'm4a'] : ['m4a', 'ogg'];
      for (const k of kinds) {
        try {
          const data = await (await fetch(`music/fairy.${k}?v=${D.vt}`)).arrayBuffer();
          const sound = await new Promise((ok, no) => cx.decodeAudioData(data, ok, no));
          src = cx.createBufferSource();
          src.buffer = sound; src.loop = true; [src.loopStart, src.loopEnd] = D.loop;
          src.connect(gain); src.start();
          return fade();
        } catch (e) { /* format suivant */ }
      }
    }
    function fade() {
      if (!src) return;
      const go = on && !hush && !document.hidden, t = cx.currentTime;
      gain.gain.cancelScheduledValues(t);
      gain.gain.setValueAtTime(gain.gain.value, t);
      gain.gain.linearRampToValueAtTime(go ? VOL : 0, t + (go ? 1.6 : 0.4));
      clearTimeout(fade.wait);
      if (go) cx.resume(); else fade.wait = setTimeout(() => { if (!on || hush || document.hidden) cx.suspend(); }, 500);
    }
    function label() {
      const s = T ? T.b[on ? 'music_on' : 'music_off'] : '';
      b.title = s; b.setAttribute('aria-label', s); b.setAttribute('aria-pressed', on);
      b.firstElementChild.className = 'ic i-' + (on ? 'note' : 'mute');
    }
    // sur un iPhone, le son n'est permis qu'au doigt releve : on redemande a chaque geste, jusqu'a ce qu'il joue
    const GESTURES = ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown'], enough = () => GESTURES.forEach((n) => removeEventListener(n, first));
    function first(e) {
      if (e.target.closest && e.target.closest('#music')) return; // le bouton s'en charge
      if (!on) return enough();
      start();
      cx.resume().then(() => { if (cx.state === 'running') enough(); }, () => {});
    }
    GESTURES.forEach((n) => addEventListener(n, first, { passive: true }));
    document.addEventListener('visibilitychange', fade);
    b.addEventListener('click', () => {
      if (!(on && !cx)) on = !on; // premier geste sur le bouton : la musique, attendue, commence
      keep.set('music', on ? 'on' : 'off');
      if (on) start();
      fade(); label();
    });
    label();
    return { label, hush(v) { hush = v; fade(); } };
  })();

  // ---------------------------------------------------------------- onglets
  const TABS = $$('main > .tab').map((s) => s.id);
  // adresses d'avant la 1.5.1
  const MOVED = { comm: 'get', world: 'scores/world', 'dl-h': 'scores', 'hs-h': 'scores/history', 'md-h': 'scores/hall', 'lg-h': 'scores/hall', archive: 'scores/archive' };
  let tab = 'game';
  function route(again) {
    let h = location.hash.slice(1);
    try { h = decodeURIComponent(h); } catch (e) { /* adresse abimee : prise telle quelle */ }
    if (h === 'main') return;
    const jump = h === 'comm' && '#comm';
    h = MOVED[h] || h;
    let [name, ...rest] = h.split('/');
    if (!TABS.includes(name)) [name, rest] = ['game', []];
    const moved = name !== tab;
    tab = name;
    for (const s of TABS) $('#' + s).hidden = s !== tab;
    for (const a of $$('.tabs a')) { if (a.hash === '#' + tab) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current'); }
    document.body.dataset.tab = tab;
    document.title = tab === 'game' ? 'A Survivor to the Past' : `${$('.tabs a[aria-current] span').textContent} - A Survivor to the Past`;
    if (moved) { decor('show', tab); cut(); if (!jump) scrollTo(0, 0); }
    weapons.stop(tab); fusions.stop(tab);
    if (tab === 'game') overture();
    const open = { weapons: weapons.open, fusions: fusions.open, chars: chars.open, scores: scores.open, log: openLog }[tab];
    if (open && T) open(rest, again === true);
    if (jump) $(jump).scrollIntoView();
  }
  addEventListener('hashchange', route);

  async function openLog() {
    const box = $('#log-list'), code = lang;
    if (box.dataset.lang === code) return;
    try { box.innerHTML = await get(`i18n/${code}-log.html?v=${D.vt}`); box.dataset.lang = code; } catch (e) { box.textContent = say('failed'); }
  }

  // choisir une arme ou un personnage change l'adresse, sans remplir l'historique du navigateur
  document.addEventListener('click', (e) => {
    const a = e.target.closest('.slots a, .grid a');
    if (!a || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    history.replaceState(null, '', a.hash);
    route();
  });
  // fleches : d'une case a sa voisine ; gauche et droite marchent meme sans etre dans la grille
  document.addEventListener('keydown', (e) => {
    const way = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key], at = document.activeElement || document.body;
    if (!way || e.altKey || e.ctrlKey || e.metaKey || at.matches('input, select, video')) return;
    const from = at.closest('.slots a, .grid a, .stages a') || (way[0] && $(`#${tab} :is(.slots, .grid) [aria-current]`));
    if (!from) return;
    const box = from.closest('.slots, .grid, .stages'), a = from.getBoundingClientRect(), mid = (r) => [r.left + r.width / 2, r.top + r.height / 2], [x, y] = mid(a);
    let best = null, score = 1e9;
    for (const l of $$('a', box)) {
      if (l === from) continue;
      const [u, v] = mid(l.getBoundingClientRect()), along = (u - x) * way[0] + (v - y) * way[1], off = Math.abs((u - x) * way[1]) + Math.abs((v - y) * way[0]);
      if (along > 4 && along + off * 3 < score) [best, score] = [l, along + off * 3];
    }
    if (best) { e.preventDefault(); best.focus(); if (!box.classList.contains('stages')) best.click(); }
  });

  // ---------------------------------------------------------------- armes et fusions : clip, zones touchees, fiche
  const mix = Object.fromEntries(D.fusions.map(([f, w, i]) => [f, { w, i }]));
  // un clip = un fichier entier, garde en memoire : le serveur ne sert pas les morceaux que Safari demande pour lire une video
  const reels = new Map();
  function reel(name) {
    if (!reels.has(name)) {
      const p = fetch(`clips/${name}.mp4?v=${D.vc}`).then((r) => { if (!r.ok) throw new Error(r.status); return r.blob(); }).then((b) => URL.createObjectURL(b));
      p.catch(() => reels.delete(name));
      reels.set(name, p);
      if (reels.size > 12) { const [old, u] = reels.entries().next().value; reels.delete(old); u.then(URL.revokeObjectURL, () => {}); }
    }
    return reels.get(name);
  }
  function arsenal(kind) {
    const box = $(`[data-kind=${kind}]`), video = $('video', box), sheet = $('.sheet', box), first = kind === 'weapons' ? D.base[0] : D.fusions[0][0];
    const veil = el('canvas', { width: 480, height: 270, hidden: true }), g = veil.getContext('2d'), wait = el('i.sand', { hidden: true, 'aria-hidden': 'true' });
    const tiny = el('canvas', { width: 480, height: 270 }), tg = tiny.getContext('2d');
    let id = '', zones = keep.get('zones') !== 'off', turn = 0, typing = 0;
    video.parentElement.append(veil, wait);
    video.addEventListener('playing', () => { veil.hidden = true; wait.hidden = true; });

    // effet mosaique de l'epoque : l'image se change en gros carres, puis revient
    function mosaic(image, from, to, ms, then) {
      const t0 = performance.now(), mine = ++mosaic.n;
      veil.hidden = false;
      (function step(now) {
        if (mine !== mosaic.n) return;
        const k = Math.min(1, Math.max(0, (now - t0) / ms)), s = Math.max(1, Math.round(from + (to - from) * k)), w = Math.ceil(480 / s), h = Math.ceil(270 / s);
        tg.drawImage(image, 0, 0, w, h);
        g.imageSmoothingEnabled = false;
        g.drawImage(tiny, 0, 0, w, h, 0, 0, w * s, h * s);
        if (k < 1) requestAnimationFrame(step); else then();
      })(t0);
    }
    mosaic.n = 0;
    const picture = (src) => new Promise((ok) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => ok(null); i.src = src; });

    const film = (w) => w + (zones ? '-zones' : '');
    async function clip(at) {
      const mine = ++turn;
      let url;
      wait.hidden = false;
      try { url = await reel(film(id)); } catch (e) { if (mine === turn) wait.hidden = true; return; }
      if (mine !== turn || tab !== kind) return;
      video.src = url;
      if (at) video.addEventListener('loadedmetadata', () => { video.currentTime = Math.min(at, video.duration - 0.1); }, { once: true });
      if (calm) { video.controls = true; veil.hidden = wait.hidden = true; } else video.play().catch(() => { video.controls = true; veil.hidden = wait.hidden = true; });
    }
    function type(p, text) {
      const mine = ++typing, a = el('span', null, calm ? text : ''), b = el('span', { 'aria-hidden': 'true' }, calm ? '' : text), t0 = performance.now();
      p.setAttribute('aria-label', text);
      p.replaceChildren(a, b);
      if (calm) return;
      (function step(now) {
        if (mine !== typing) return;
        const n = Math.min(text.length, Math.floor((now - t0) / 13));
        a.textContent = text.slice(0, n); b.textContent = text.slice(n);
        if (n < text.length) requestAnimationFrame(step);
      })(t0);
    }
    function card() {
      const [name, about] = T.w[id], parts = [], up = kind === 'weapons' ? D.fusions.filter((f) => f[1] === id) : [];
      const link = (w) => el('a', { href: `#${mix[w] ? 'fusions' : 'weapons'}/${w}` }, it(w), el('span.gm', null, T.w[w][0]));
      if (kind === 'fusions') {
        const { w, i } = mix[id];
        parts.push(el('div.merge', { 'aria-hidden': 'true' }, it(w), it(i), it(id)));
        parts.push(el('div.mix', null, el('span', null, say('of')), el('div', null, link(w)), el('div', null, it(i), el('span.gm', null, T.i[i]))));
      }
      for (const [f, , i] of up) parts.push(el('div.mix', null, el('span', null, say('fuse')), el('div', null, it(i), el('span.gm', null, T.i[i])), link(f)));
      const p = el('p.say.gm'), box = el('input', { type: 'checkbox', checked: zones });
      box.addEventListener('change', () => {
        zones = box.checked; keep.set('zones', zones ? 'on' : 'off');
        const at = video.currentTime;
        if (video.readyState > 1) { g.imageSmoothingEnabled = true; g.drawImage(video, 0, 0, 480, 270); mosaic.n++; veil.hidden = false; }
        clip(at);
      });
      sheet.replaceChildren(
        el('header', null, el('span.slot', null, it(id)), el('h3.gm', null, name)), p, ...parts,
        D.locks[id] ? el('p.lock', null, ic('lock'), el('span', null, say('locked', { a: T.foes[D.locks[id]] }))) : null || '',
        el('label.switch', null, box, el('i.box'), ic('zone'), el('span', null, say('zones'))));
      type(p, about);
    }
    async function open([want], again) {
      const next = T.w[want] && (kind === 'fusions') === !!mix[want] ? want : id || first;
      if (next === id && !again) return resume();
      const same = next === id;
      id = next;
      for (const a of $$('[data-w]', box)) { if (a.dataset.w === id) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); }
      const strip = $('.slots', box), on = $('[aria-current]', strip);
      strip.scrollLeft = on.offsetLeft - (strip.clientWidth - on.offsetWidth) / 2; // telephone : une seule rangee
      if (video.getBoundingClientRect().bottom < 200) box.scrollIntoView({ behavior: calm ? 'auto' : 'smooth' }); // choisi dans les recettes, plus bas
      card();
      if (same && video.src) return resume();
      const mine = ++turn, cover = `clips/${id}.webp?v=${D.vc}`, next2 = picture(cover);
      reel(film(id)).catch(() => {});
      const shown = video.readyState > 1;
      video.pause();
      if (!calm && shown) await new Promise((ok) => mosaic(video, 1, 30, 170, ok));
      const i = await next2;
      if (mine !== turn) return;
      video.removeAttribute('src'); video.load(); video.poster = cover;
      if (i && !calm && shown) mosaic(i, 30, 1, 210, () => { veil.hidden = true; });
      clip(0);
    }
    // l'arme sous la souris est chargee un peu avant le clic
    let over = 0;
    for (const a of $$('[data-w]', box)) {
      a.addEventListener('pointerenter', (e) => { if (e.pointerType === 'mouse') over = setTimeout(() => reel(film(a.dataset.w)).catch(() => {}), 160); });
      a.addEventListener('pointerleave', () => clearTimeout(over));
    }
    function resume() { if (video.src && !calm) video.play().catch(() => {}); else if (!video.src && id) clip(0); }
    return { open, stop(now) { if (now !== kind) { video.pause(); turn++; } } };
  }
  const weapons = arsenal('weapons'), fusions = arsenal('fusions');

  // ---------------------------------------------------------------- personnages
  const place = new Map(D.order.map((h, i) => [h[0], i]));
  function who(id, walk) {
    const i = place.get(id);
    if (i === undefined) return el('i.who.none', { 'aria-hidden': 'true' });
    return el('i.who' + (walk ? '.walk' : ''), { 'aria-hidden': 'true', '--x': i % 20, '--y': Math.floor(i / 20), '--wx': i % 10, '--wy': Math.floor(i / 10) });
  }
  const heroName = (id) => String(id).split(',').map((c) => T.chars[c] || c).join(' + ');
  const plain = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  const chars = (() => {
    const grid = $('#hero-grid'), card = $('#hero-card'), find = $('#hero-find'), groups = $('#hero-groups'), none = $('#hero-none');
    let id = '', group = -1, cells = [];
    // « +10 % Puissance » ; coeurs : 10 points de vie chacun
    function stat([k, v]) {
      const good = k === 'Cooldown' || k === 'DashCooldown' ? v < 0 : v > 0, s = v < 0 ? '\u2212' : '+', a = Math.abs(v);
      const t = k === 'MaxHp' ? num(a / 10) : k === 'Armor' || k === 'Amount' ? num(a) : k === 'Regen' ? num(a) : num(Math.round(a * 1000) / 10) + ' %';
      return el('li.' + k + (good ? '' : '.bad'), null, el('b', null, s + t), T.stats[k]);
    }
    function unlock(u) {
      if (!u) return null;
      const v = u[0] === 'Win' ? { s: T.maps[u[1]] } : u[0] === 'Slain' ? { s: T.foes[u[1]] } : { n: num(u[1] || 0) };
      return el('p.lock', null, ic(u[0] === 'Shop' || u[0] === 'Late' ? 'chest' : 'lock'), el('span', null, say(u[0], v)));
    }
    function show() {
      const [, arm, g, stats, u] = D.order[place.get(id)];
      card.replaceChildren(el('div.pop', null,
        el('div.plinth', null, who(id, true)), el('h3', null, T.chars[id]), el('p.uni', null, T.about[id] || T.groups[g]),
        el('a.arm', { href: '#weapons/' + arm }, el('span.slot', null, it(arm)), el('span', null, el('small', null, say('weapon')), el('b.gm', null, T.w[arm][0]))),
        el('ul.stats', null, stats.map(stat)), unlock(u)));
      for (const c of cells) { if (c.dataset.c === id) c.setAttribute('aria-current', 'true'); else c.removeAttribute('aria-current'); }
    }
    function sift() {
      const q = plain(find.value.trim());
      let n = 0;
      cells.forEach((c, i) => {
        const h = D.order[i], ok = (group < 0 || h[2] === group) && (!q || plain(T.chars[h[0]]).includes(q) || plain(h[5]).includes(q));
        c.hidden = !ok; n += ok;
      });
      none.hidden = n > 0; none.textContent = say('none');
      for (const b of $$('button', groups)) b.setAttribute('aria-pressed', +b.dataset.g === group);
    }
    find.addEventListener('input', sift);
    find.addEventListener('keydown', (e) => { if (e.key === 'Enter') { const c = cells.find((x) => !x.hidden); if (c) location.hash = c.hash; } });
    function open([want], again) {
      if (!cells.length) {
        cells = D.order.map((h) => el('a', { href: '#chars/' + h[0], 'data-c': h[0] }, who(h[0])));
        grid.replaceChildren(...cells);
      }
      if (again || !groups.children.length) {
        cells.forEach((c) => { c.title = T.chars[c.dataset.c]; c.setAttribute('aria-label', c.title); });
        groups.replaceChildren(...[say('every'), ...T.groups].map((n, i) => el('button', { type: 'button', 'data-g': i - 1, onclick: () => { group = i - 1; sift(); } }, n)));
        sift();
      }
      const next = place.has(want) ? want : id || D.order[0][0];
      if (next === id && !again) return;
      const asked = !id && place.has(want);
      id = next;
      show();
      if (asked) { const c = cells[place.get(id)]; grid.scrollTop = c.offsetTop - grid.offsetTop - 160; }
    }
    return { open };
  })();

  // ---------------------------------------------------------------- classements
  const scores = (() => {
    const box = $('#boards');
    let view = '', args = [], tick = 0, turn = 0;
    const note = (t) => el('p.win.note', null, t);
    const thumb = (m, cls) => el('img' + (cls || ''), { src: D.curtain.includes(m) ? 'img/curtain.png' : `img/stage/${m}.webp?v=${D.vt}`, alt: '', loading: 'lazy' });
    const clock = (t) => { t = Math.floor(t); return Math.floor(t / 60) + ':' + String(t % 60).padStart(2, '0'); };
    // Boss Rush : pas de score, un temps (une heure moins les points, en centiemes)
    const rush = (s) => { const c = 360000 - s; return `${Math.floor(c / 6000)}:${String(Math.floor(c / 100) % 60).padStart(2, '0')}.${String(c % 100).padStart(2, '0')}`; };
    const points = (map, s) => (map === 'boss_rush' ? rush(s) : num(s));
    const date = (day) => new Date(day * 864e5).toLocaleDateString(lang, { timeZone: 'UTC', year: 'numeric', month: 'long', day: 'numeric' });

    // pseudo dans la couleur de son titre ; titres 4 a 8 : cadre dore ; prestige : une Triforce qui se remplit
    function name(e) {
      const title = e.title & 15, p = Math.min(e.title >> 4, 3), n = el('b' + (title > 3 ? '.frame.f' + Math.min(title - 3, 5) : title ? '.t' + title : ''), null, e.name), o = el('span.nm', null, n);
      if (p > 0) {
        const tri = (x, y, on) => `<path d="M${x} ${y}l4 7h-8z" fill="${on ? '#ffd23c' : '#5c5868'}"/>`, s = el('span.tri' + (p > 2 ? '.full' : ''));
        s.innerHTML = `<svg width="26" height="23" viewBox="0 0 17 15" role="img" aria-label="Prestige ${p}">${tri(8.5, 0, p > 2)}${tri(4, 8, true)}${tri(13, 8, p > 1)}</svg>`;
        o.append(s);
      }
      return o;
    }
    const first = (c) => String(c).split(',')[0];
    function podium(list, map) {
      if (!list.length) return null;
      return el('div.podium', null, list.slice(0, 3).map((e, i) => el('div.s' + (i + 1), null, who(first(e.character), true), el('div.box', null, ic(['gold', 'silver', 'bronze'][i]), name(e), el('div', null, points(map, e.score))))));
    }
    function kit(e) {
      const b = e.build, group = (list, of) => (list && list.length ? el('div', null, list.map((x) => { const k = Array.isArray(x) ? x[0] : x; return of[k] ? it(k, Array.isArray(of[k]) ? of[k][0] : of[k]) : null; })) : null);
      return el('div.kit', null, b && [group(b.weapons, T.w), group(b.items, T.i), group(b.relics, T.r)], group(e.seals, T.s),
        el('span.hero-n', null, heroName(e.character)), el('span', null, [T.diffs[e.difficulty], clock(e.time)].filter(Boolean).join(' - ')));
    }
    // tableau : 10 lignes, puis toutes ; « + » ouvre l'equipement
    function board(list, map, diff, top) {
      const body = el('tbody'), more = el('div.more-b');
      function rows(all) {
        body.replaceChildren(...list.slice(0, all ? list.length : 10).flatMap((e) => {
          const plus = el('button.plus', { type: 'button', 'aria-expanded': 'false', 'aria-label': say('gear'), title: say('gear') }, '+');
          const tr = el(`tr.${e.won ? 'won' : 'lost'}.r${e.rank}`, null,
            el('td', null, e.rank), el('td.mid', null, who(first(e.character))), el('td.wide', null, name(e)),
            diff && [el('td.hero-n.opt.mid', null, heroName(e.character)), el('td.opt.mid', null, el('small', null, T.diffs[e.difficulty] || ''))], el('td.num.opt.mid', null, el('small', null, num(e.kills)), ' ', ic('skull')),
            el('td.num.pts', null, points(map, e.score)), el('td', null, plus));
          let open = null;
          const flip = () => {
            if (open) { open.remove(); open = null; } else { open = el('tr.more', null, el('td', { colspan: 8 }, kit(e))); tr.after(open); }
            plus.textContent = open ? '\u2212' : '+'; plus.setAttribute('aria-expanded', !!open); tr.classList.toggle('open', !!open);
          };
          tr.addEventListener('click', flip);
          return tr;
        }));
        more.replaceChildren(all || list.length <= 10 ? (top && list.length >= 100 && list.length < 500 ? el('button.btn', { type: 'button', onclick: top }, 'Top 500') : '')
          : el('button.btn', { type: 'button', onclick: () => rows(true) }, say('all', { x: list.length })));
      }
      rows(list.length > 100);
      return [el('table.rank' + (diff ? '.world' : ''), null, body), more];
    }
    // tableau de medailles : 10 lignes, puis toutes
    function medals(list, none) {
      if (!list.length) return note(say(none));
      const body = el('tbody'), more = el('div.more-b');
      function rows(all) {
        body.replaceChildren(...list.slice(0, all ? list.length : 10).map((e) => el('tr.r' + e.rank, null, el('td', null, e.rank), el('td.wide', null, name(e)),
          ['gold', 'silver', 'bronze'].map((m) => el('td.num', null, ic(m), num(e[m]))))));
        more.replaceChildren(all || list.length <= 10 ? '' : el('button.btn', { type: 'button', onclick: () => rows(true) }, say('all', { x: list.length })));
      }
      rows(false);
      return [el('table.rank.medals', null, body), more];
    }
    const hall = (h, icon, about, list, none) => el('div.win', null, el('h2', null, ic(icon), h), about && el('p.note', null, about), medals(list, none));

    const VIEWS = {
      async daily() {
        const asked = get('/api/daily', true), d = await asked, left = el('span');
        const beat = () => {
          const s = Math.max(0, Math.round(d.ends - (Date.now() - asked.at) / 1000)), z = (n) => String(n).padStart(2, '0');
          left.textContent = say('ends', { t: `${z(Math.floor(s / 3600))}:${z(Math.floor(s / 60) % 60)}:${z(s % 60)}` });
          if (!s) { clearInterval(tick); tick = setTimeout(() => view === 'daily' && open(['daily'], true), 5000); }
        };
        clearInterval(tick); tick = setInterval(beat, 1000); beat();
        return [el('div.win.today', null, thumb(d.map),
          el('div', null, el('h3', null, T.maps[d.map] || d.map), el('p', null, el('span.gm', null, heroName(d.character)), ' - ', T.diffs[d.difficulty]),
            el('p.seals', null, say('seals'), d.seals.map((s) => T.s[s] && it(s, T.s[s].join(' : ')))), el('p.count', null, ic('clock'), left)), who(d.character, true)),
        d.scores.length ? [podium(d.scores, d.map), el('div.win', null, board(d.scores, d.map, false))] : note(say('none_yet'))];
      },
      async world(map, players) {
        players = /^[1-4]$/.test(players) ? players : '1';
        const old = view === 'archive', root = old ? '#scores/archive' : '#scores/world', file = old && await get('archive.json', true);
        if (!D.maps.includes(map)) {
          const tops = old ? { stages: Object.fromEntries(D.maps.map((m) => [m, file.boards[m + '|1']])) } : await get('/api/tops?players=1', true);
          return el('div.stages', null, D.maps.filter((m) => !old || file.boards[m + '|1']).map((m) => {
            const e = (tops.stages[m] || [])[0];
            return el('a.win', { href: `${root}/${m}` }, el('div.pic', null, thumb(m), e && el('em', null, points(m, e.score))), el('div.cap', null, el('h3', null, T.maps[m]), el('div.top', null, e ? [ic('crown'), name(e)] : '-')));
          }));
        }
        const list = async (top) => (old ? file.boards[`${map}|${players}`] || [] : (await get(`/api/scores?map=${map}&players=${players}${top ? '&top=500' : ''}`, true)).scores);
        const rows = await list(), body = el('div.win');
        const fill = (l) => body.replaceChildren(...[board(l, map, true, old ? null : async () => fill(await list(true)))].flat());
        if (rows.length) fill(rows);
        return [el('div.win.banner', null, thumb(map), el('div', null, el('h3', null, T.maps[map]),
          el('div.chips', null, ['1', '2', '3', '4'].map((n) => el('a', { href: `${root}/${map}/${n}`, 'aria-current': n === players && 'true' }, n === '1' ? say('solo') : say('coop', { n }))))),
        el('a.btn', { href: root }, '\u2190 ' + (old ? say('archive') : say('world')))),
        rows.length ? [podium(rows, map), body] : note(say(old ? 'empty' : 'none_yet'))];
      },
      async hall() {
        const [m, l] = await Promise.all([get('/api/daily/medals', true), get('/api/legends', true)]);
        return el('div.halls', null, hall(`${say('medals')} - ${say('daily')}`, 'cup', '', m.medals, 'medals_none'), hall(say('legends'), 'crown', say('legends_about'), l.legends, 'legends_none'));
      },
      async history() {
        const { days } = await get('/api/daily/history?days=all', true), grid = el('div.days'), more = el('div.more-b');
        const day = (d) => el('article.win.day', null, el('header', null, el('h3', null, T.maps[d.map] || d.map), el('p', null, date(d.day)), el('p', null, heroName(d.character))), who(d.character),
          el('ol', null, d.scores.slice(0, 3).map((e, i) => el('li', null, ic(['gold', 'silver', 'bronze'][i]), name(e), el('em', null, num(e.score))))));
        const fill = (n) => { grid.replaceChildren(...days.slice(0, n).map(day)); more.replaceChildren(days.length > n ? el('button.btn', { type: 'button', onclick: () => fill(days.length) }, say('all', { x: days.length })) : ''); };
        fill(9);
        return [grid, more];
      },
      // 1.5.0 : classements d'avant la 1.5.0, figes (make_archive.py)
      async archive(map, players) {
        const body = await VIEWS.world(map, players);
        if (D.maps.includes(map)) return body;
        const { legends } = await get('archive.json', true);
        return [el('h2.title', null, say('archive')), body, el('div.win.under', null, el('h2', null, ic('crown'), ' ', say('legends')), medals(legends, 'legends_none'))];
      },
    };
    async function open(rest, again) {
      const next = VIEWS[rest[0]] ? rest : ['daily'];
      if (!again && next.join('/') === [view, ...args].join('/')) return;
      [view, ...args] = next;
      clearInterval(tick);
      const mine = ++turn, chip = (v, icon, label) => el('a', { href: '#scores/' + v, 'aria-current': view === v && 'true' }, ic(icon), label);
      const nav = el('div.chips', null, chip('daily', 'star', say('daily')), chip('world', 'globe', say('world')), chip('hall', 'cup', say('medals')), chip('history', 'scroll', say('history')));
      const body = el('div', null, note(say('loading')));
      box.replaceChildren(nav, body, el('p.old', null, el('a', { href: view === 'archive' ? '#scores' : '#scores/archive' }, view === 'archive' ? T.t.nav_scores : say('archive'))));
      let out;
      try { out = await VIEWS[view](...args); } catch (e) { out = note(say('failed')); }
      if (mine === turn) body.replaceChildren(...[out].flat(3).filter(Boolean));
    }
    return { open };
  })();

  // ---------------------------------------------------------------- titre : son entree en scene, une fois, quand l'accueil s'affiche (style.css, « .logo.play »)
  let played = calm;
  function overture() {
    if (played) return;
    played = true;
    const logo = $('.logo'), sheet = new Image();
    logo.classList.add('play');
    const end = () => { logo.classList.remove('play'); for (const e of $$('.part', logo)) e.remove(); };
    sheet.onerror = end;
    sheet.onload = () => { logo.append(...['g1', 'g2', 'g3', 'word', 'line', 'blade'].map((c) => el('i.part.' + c, { 'aria-hidden': 'true' }))); setTimeout(end, 2100); };
    sheet.src = 'img/title_parts.png';
  }

  // ---------------------------------------------------------------- petites choses
  // bande-annonce : rien n'est demande a YouTube avant le clic ; elle s'arrete quand on change d'onglet
  const trailer = $('#trailer');
  let film = null;
  trailer.addEventListener('click', (e) => {
    if (e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    film = el('div.film', null, el('iframe', { src: `https://www.youtube-nocookie.com/embed/${trailer.dataset.id}?autoplay=1`, title: 'A Survivor to the Past - Trailer', allow: 'autoplay; encrypted-media; picture-in-picture; fullscreen', referrerpolicy: 'strict-origin-when-cross-origin' }));
    trailer.after(film);
    trailer.hidden = true;
    music.hush(true);
  });
  function cut() {
    if (!film) return;
    film.remove(); film = null; trailer.hidden = false;
    music.hush(false);
  }
  // la horde de l'accueil s'anime quand elle est a l'ecran
  const live = $('.feat video');
  if (live && !calm && !(navigator.connection && navigator.connection.saveData)) new IntersectionObserver(async (es) => {
    if (!es[0].isIntersecting) return live.pause();
    try { if (!live.src) live.src = await reel('horde'); if (tab === 'game') await live.play(); live.hidden = false; } catch (e) { /* l'image reste */ }
  }, { threshold: 0.2 }).observe(live.parentElement);
  // l'appareil du visiteur en premier
  const ua = navigator.userAgent, mine = /android/i.test(ua) ? 'android' : /iphone|ipad/i.test(ua) || (/mac/i.test(ua) && navigator.maxTouchPoints > 1) ? 'web' : /windows/i.test(ua) ? 'windows' : /mac/i.test(ua) ? 'macos' : /linux/i.test(ua) ? 'linux' : '';
  const best = $(`.sys[data-sys="${mine}"]`);
  if (best) { best.classList.add('mine'); best.prepend(el('span.tag')); best.parentElement.prepend(best); }
  // compteurs de l'accueil
  if (!calm) new IntersectionObserver((es, o) => {
    if (!es[0].isIntersecting) return;
    o.disconnect();
    const t0 = performance.now();
    (function step(now) {
      const k = Math.min(1, Math.max(0, (now - t0) / 1100)), f = 1 - (1 - k) ** 3;
      for (const b of $$('.counts b')) b.textContent = Math.round(b.dataset.n * f);
      if (k < 1) requestAnimationFrame(step);
    })(t0);
  }).observe($('.counts'));

  setTimeout(() => page.classList.remove('wait'), 1500); // reseau lent : l'anglais, plutot que rien
  speak(wanted());
})();
