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
    // ce calque de cette hauteur porte aussi le filtre de vieille tele
    const cv = $('#sky'), name = location.hash.slice(1).split('/')[0], tall = el('i.crt'), view = () => [innerWidth, Math.max(innerHeight, tall.offsetHeight)];
    cv.after(tall);
    let row = 3;
    const fit = ([w, h, s]) => {
      if (w) { cv.style.width = w + 'px'; cv.style.height = h + 'px'; row = s; }
      // une ligne par rangee du dessin, un nombre entier de points d'ecran : elles sont toutes pareilles
      const q = devicePixelRatio || 1;
      tall.style.setProperty('--row', Math.max(3, Math.round(row * q)) / q + 'px');
      tall.style.setProperty('--dot', Math.max(1, Math.round(q)) / q + 'px');
    };
    fit([]);
    const first = [name || 'game', calm, ...view()];
    let seen = String(view());
    let tell, held = [];
    if (cv.transferControlToOffscreen && window.Worker) {
      const w = new Worker('scene.js'), off = cv.transferControlToOffscreen();
      w.onmessage = (e) => fit(e.data);
      w.postMessage(['start', off, ...first], [off]);
      tell = (...m) => w.postMessage(m);
    } else {
      const s = el('script', { src: 'scene.js' });
      tell = (...m) => held.push(m);
      s.onload = () => { Decor.fit = fit; Decor.start(cv, ...first); tell = (f, ...a) => Decor[f](...a); held.forEach((m) => tell(...m)); };
      document.head.append(s);
    }
    let resized = 0, moved = 0;
    addEventListener('resize', () => { clearTimeout(resized); resized = setTimeout(() => { fit([]); if (seen !== (seen = String(view()))) tell('size', ...view()); }, 150); });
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
  let calls = 0;
  async function speak(code) {
    const call = ++calls;
    let texts;
    try { texts = await get(`i18n/${code}.json?v=${D.vt}`, true); } catch (e) { if (call !== calls) return; if (code !== 'en') return speak('en'); throw e; }
    if (call !== calls) return; // une autre langue a ete choisie pendant le chargement
    T = texts;
    lang = code;
    page.lang = code;
    $('#lang').value = code;
    for (const e of $$('[data-i]')) { const v = T.t[e.dataset.i]; if (v !== undefined) e.innerHTML = v; }
    for (const a of $$('.slots [data-w]')) $('span', a).textContent = T.foes[a.dataset.w] || T.w[a.dataset.w][0];
    for (const a of $$('[data-m]')) $('span', a).textContent = T.maps[a.dataset.m];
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
    const b = $('#music'), box = b.parentNode, dial = $('#volume'), FULL = 0.16;
    dial.value = keep.get('volume') || 50; // une valeur abimee est ramenee entre 0 et 100 par le curseur lui-meme
    let on = keep.get('music') !== 'off', vol = +dial.value || 50, cx = null, gain = null, src = null, hush = false;
    dial.value = on ? vol : 0;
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
    function fade(pace) {
      if (!src) return;
      const go = on && !hush && !document.hidden;
      gain.gain.setTargetAtTime(go ? FULL * dial.value / 100 : 0, cx.currentTime, pace || (go ? 0.5 : 0.12));
      clearTimeout(fade.wait);
      if (go) cx.resume(); else fade.wait = setTimeout(() => { if (!on || hush || document.hidden) cx.suspend(); }, 500);
    }
    function label() {
      const s = T ? T.b[on ? 'music_on' : 'music_off'] : '';
      b.setAttribute('aria-label', s); b.setAttribute('aria-pressed', on);
      b.firstElementChild.className = 'ic i-' + (on ? 'note' : 'mute');
      dial.setAttribute('aria-label', T ? T.b.music : '');
      dial.style.setProperty('--v', dial.value / 100);
      dial.nextElementSibling.textContent = dial.value + '\u00a0%';
    }
    // sur un iPhone, le son n'est permis qu'au doigt releve : on redemande a chaque geste, jusqu'a ce qu'il joue
    const GESTURES = ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown'], enough = () => GESTURES.forEach((n) => removeEventListener(n, first));
    const wait = () => GESTURES.forEach((n) => addEventListener(n, first, { passive: true }));
    function first(e) {
      if (e.target.closest && e.target.closest('#music')) return; // le bouton s'en charge
      if (!on) return enough();
      start();
      cx.resume().then(() => { if (cx.state === 'running') enough(); }, () => {});
    }
    wait();
    document.addEventListener('visibilitychange', () => fade());
    b.addEventListener('click', () => {
      if (!(on && !cx)) on = !on; // premier geste sur le bouton : la musique, attendue, commence
      keep.set('music', on ? 'on' : 'off');
      dial.value = on ? vol : 0;
      if (on) start();
      fade(); label();
    });
    dial.addEventListener('input', () => { // a zero, la musique est coupee ; le curseur la rallume
      on = dial.value > 0;
      keep.set('music', on ? 'on' : 'off');
      if (on) { wait(); start(); }
      fade(0.04); label();
    });
    dial.addEventListener('change', () => { if (on) keep.set('volume', vol = dial.value); });
    // le reglage se deroule au survol, au clavier ou au doigt, et se range des qu'on va ailleurs
    const open = (v) => box.classList.toggle('open', v);
    for (const n of ['pointerenter', 'focusin']) box.addEventListener(n, () => open(true));
    box.addEventListener('pointerleave', (e) => { if (e.pointerType === 'mouse' && !e.buttons) open(false); });
    box.addEventListener('focusout', (e) => { if (e.relatedTarget && !box.contains(e.relatedTarget)) open(false); });
    box.addEventListener('keydown', (e) => { if (e.key === 'Escape') { b.focus(); open(false); } });
    addEventListener('pointerdown', (e) => { if (!box.contains(e.target)) open(false); });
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
    for (const a of [weapons, fusions, foes]) a.stop(tab);
    if (tab === 'game') overture();
    const open = { weapons: weapons.open, fusions: fusions.open, chars: chars.open, foes: foes.open, items: goods.open, scores: scores.open, log: openLog }[tab];
    if (open && T) open(rest, again === true);
    if (jump) $(jump).scrollIntoView();
  }
  addEventListener('hashchange', route);

  async function openLog() {
    const box = $('#log-list'), code = lang;
    if (box.dataset.lang === code) return;
    try { box.innerHTML = await get(`i18n/${code}-log.html?v=${D.vt}`); box.dataset.lang = code; } catch (e) { box.textContent = say('failed'); }
  }

  // case demandee par l'adresse (#foes/rat, #items/quiver) : la page y descend
  let asked = '';
  function point(box, id) {
    for (const c of $$('[data-f]', box)) {
      const on = c.dataset.f === id;
      c.classList.toggle('here', on);
      if (on && asked !== id) c.scrollIntoView({ block: 'center', behavior: calm ? 'auto' : 'smooth' });
    }
    asked = id;
  }

  // choisir une arme, un boss ou un personnage change l'adresse, sans remplir l'historique du navigateur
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
    const box = from.closest('.lineup') || from.closest('.slots, .grid, .stages'), a = from.getBoundingClientRect(), mid = (r) => [r.left + r.width / 2, r.top + r.height / 2], [x, y] = mid(a);
    let best = null, score = 1e9;
    for (const l of $$('a', box)) {
      if (l === from) continue;
      const [u, v] = mid(l.getBoundingClientRect()), along = (u - x) * way[0] + (v - y) * way[1], off = Math.abs((u - x) * way[1]) + Math.abs((v - y) * way[0]);
      if (along > 4 && along + off * 3 < score) [best, score] = [l, along + off * 3];
    }
    if (best) { e.preventDefault(); best.focus(); if (!box.classList.contains('stages')) best.click(); }
  });

  // ---------------------------------------------------------------- bonus : « +10 % Puissance » ; coeurs : 10 points de vie chacun
  const amount = (k, v) => (v < 0 ? '\u2212' : '+') + (k === 'MaxHp' ? num(Math.abs(v) / 10) : /^(Armor|Amount|Regen)$/.test(k) ? num(Math.abs(v)) : num(Math.round(Math.abs(v) * 1000) / 10) + '\u00a0%');
  const stat = ([k, v]) => el('li.' + k + ((k === 'Cooldown' || k === 'DashCooldown' ? v < 0 : v > 0) ? '' : '.bad'), null, el('b', null, amount(k, v)), T.stats[k]);

  // ---------------------------------------------------------------- armes, fusions et boss : clip, zones touchees, fiche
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
    const box = $(`[data-kind=${kind}]`), video = $('video', box), sheet = $('.sheet', box), lair = $('.lair', box), list = $$('.slots:not(.recipes) [data-w]', box).map((a) => a.dataset.w), reeled = kind === 'foes' ? 'boss-' : '';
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

    const film = (w) => reeled + w + (zones && !reeled ? '-zones' : '');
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
      if (kind === 'foes') return duel(id, sheet, lair);
      const [name, about] = T.w[id], parts = [], up = kind === 'weapons' ? D.fusions.filter((f) => f[1] === id) : [];
      const link = (w) => el('a', { href: `#${mix[w] ? 'fusions' : 'weapons'}/${w}` }, it(w), el('span.gm', null, T.w[w][0])), thing = (i) => el('a', { href: '#items/' + i }, it(i), el('span.gm', null, T.i[i]));
      if (kind === 'fusions') {
        const { w, i } = mix[id];
        parts.push(el('div.merge', { 'aria-hidden': 'true' }, it(w), it(i), it(id)));
        parts.push(el('div.mix', null, el('span', null, say('of')), link(w), thing(i)));
      }
      for (const [f, , i] of up) parts.push(el('div.mix', null, el('span', null, say('fuse')), thing(i), link(f)));
      const p = el('p.say.gm'), box = el('input', { type: 'checkbox', checked: zones });
      box.addEventListener('change', () => {
        zones = box.checked; keep.set('zones', zones ? 'on' : 'off');
        const at = video.currentTime;
        if (video.readyState > 1) { g.imageSmoothingEnabled = true; g.drawImage(video, 0, 0, 480, 270); mosaic.n++; veil.hidden = false; }
        clip(at);
      });
      sheet.replaceChildren(
        el('header', null, el('span.slot', null, it(id)), el('h3.gm', null, name)), p, ...parts,
        D.locks[id] ? el('p.lock', null, ic('lock'), el('a', { href: '#foes/' + D.locks[id] }, say('locked', { a: T.foes[D.locks[id]] }))) : '',
        el('label.switch', null, box, el('i.box'), ic('zone'), el('span', null, say('zones'))));
      type(p, about);
    }
    async function open([want], again) {
      const next = list.includes(want) ? want : id || list[0];
      if (next === id && !again) return resume();
      const same = next === id;
      id = next;
      for (const a of $$('[data-w]', box)) { if (a.dataset.w === id) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); }
      const on = $('.slots [aria-current]', box), strip = on.closest('.slots');
      strip.scrollLeft = on.offsetLeft - (strip.clientWidth - on.offsetWidth) / 2; // telephone : une seule rangee
      if (video.getBoundingClientRect().bottom < 200) box.scrollIntoView({ behavior: calm ? 'auto' : 'smooth' }); // choisi dans les recettes, plus bas
      card();
      if (same && video.src) return resume();
      const mine = ++turn, cover = `clips/${reeled}${id}.webp?v=${D.vc}`, next2 = picture(cover);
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

  // ---------------------------------------------------------------- bestiaire : les boss, un par un, puis tous les monstres
  function foe(id, z) {
    const [x, y, w, h] = D.places[id];
    return el('i.foe', { 'aria-hidden': 'true', '--x': x, '--y': y, '--w': w, '--h': h, '--z': z || (Math.max(w, h) > 40 ? 1 : 2) });
  }
  const pic = (k, what) => (D.places[what] ? foe(what) : !what || what.startsWith('ic-') ? ic(what ? what.slice(3) : k) : it(what));
  const life = (hp) => el('span.nb', null, `${say('hp')} ${num(hp)}`), harm = (n) => el('span.nb', { title: say('harm') }, ic('heart'), num(n));
  function duel(id, sheet, lair) {
    const [, places, moves, won, hearts, points] = D.bosses.find((b) => b[0] === id);
    sheet.replaceChildren(el('header', null, el('span.slot', null, el('i.face.face-' + id)), el('div', null, el('h3.gm', null, T.foes[id]), harm(hearts))),
      el('div.mix.moves', null, el('span', null, say('moves')), moves.filter(([k]) => T.m[k]).map(([k, what]) => el('div', null, el('i.pic', null, pic(k, what)), el('span', null, T.m[k].replace('{s}', T.foes[what]))))),
      !points && !won.length ? '' : el('div.mix.won', null, el('span', null, say('gains')), points ? el('div', null, ic('star'), el('span.gm', null, say('points', { p: num(points) }).replace(/^¡|\s?[!！]$/g, ''))) : null,
        points ? el('div', null, it('rupee'), el('span.gm', null, say('refund').split(/\s?[:：]/)[0])) : null, won.map(([k, i]) => el('a', { href: `#${k}/${i}` }, k === 'chars' ? who(i) : it(i), el('span.gm', null, k === 'chars' ? T.chars[i] : k === 'items' ? T.r[i] : T.w[i][0])))));
    lair.replaceChildren(...places.map(([m, last, hp]) => el('div', null, el('img', { src: D.curtain.includes(m) ? 'img/curtain.png' : `img/stage/${m}.webp?v=${D.vt}`, alt: '', width: 176, height: 99 }),
      el('div', null, el('h3.gm', null, T.maps[m]), el('span', null, say(['mini', 'last', 'guest'][last])), life(hp)))));
  }
  const foes = (() => {
    const bosses = arsenal('foes'), herds = $$('.beasts');
    // les petits monstres sont grossis davantage : tous se voient aussi bien
    const fit = (id) => { const [, , w, h] = D.places[id]; return Math.max(2, Math.min(h > 22 ? 3 : 4, Math.floor(114 / h), Math.floor(96 / w))); };
    const beast = ([id, hp, hearts, way, won], n) => el('li', { 'data-f': id, '--n': n }, el('div.pic', null, foe(id, fit(id))), el('h3.gm', null, T.foes[id]), el('p', null, life(hp), hearts ? harm(hearts) : null), el('p.way', null, T.k[way]),
      el('div.won', null, won.length ? ic('lock') : null, won.map(([, i]) => el('a', { href: '#chars/' + i, title: T.chars[i], 'aria-label': T.chars[i] }, who(i)))));
    return { stop: bosses.stop, open([want], again) {
      if (again || !herds[0].children.length) herds.forEach((h, k) => h.replaceChildren(...[D.beasts, D.dlc.beasts, D.tree.beasts][k].map(beast)));
      bosses.open([want], again);
      point($('#foes'), want);
    } };
  })();

  // ---------------------------------------------------------------- objets, reliques, Sceaux, trophees
  const goods = (() => {
    const box = $('#goods'), G = D.goods, MEDALS = ['bronze', 'silver', 'gold'];
    const cell = (id, icon, name, ...kids) => el('li', { 'data-f': id }, el('span.slot', null, it(icon)), el('div', null, el('h3.gm', null, name), ...kids));
    // bonus atteint a chaque niveau, et les fusions que l'objet permet
    function item([id, levels]) {
      const rows = {};
      levels.forEach((l, n) => l.forEach(([k, v]) => { rows[k] = (rows[k] || [0, 0, 0]).map((w, j) => (j < n ? w : w + v)); }));
      return el('article.win.sheet', { 'data-f': id }, el('header', null, el('span.slot', null, it(id)), el('h3.gm', null, T.i[id])), el('p.gm', null, T.id[id]),
        el('table', null, el('tr', null, el('td'), [1, 2, 3].map((n) => el('th', null, `${say('lv')} ${n}`))),
          Object.entries(rows).map(([k, r]) => el('tr.' + k, null, el('th', null, T.stats[k]), r.map((v) => el('td', null, v ? amount(k, v) : ''))))),
        el('div.mix', null, el('span', null, say('fuse')), D.fusions.filter((f) => f[2] === id).map(([f, w]) => el('a', { href: '#fusions/' + f }, it(w, T.w[w][0]), el('b', null, '='), it(f), el('span.gm', null, T.w[f][0])))));
    }
    const relic = ([id, tier, stats, rerolls, skips, price, stage]) => cell(id, id, T.r[id], el('p.tier' + tier, null, say('tier' + tier)),
      el('ul.stats', null, stats.map(stat), rerolls ? el('li.Luck', null, el('b', null, '+' + rerolls), say('reroll')) : null, skips ? el('li.Luck', null, el('b', null, '+' + skips), say('pass_')) : null),
      price ? el('p', null, it('rupee'), num(price)) : null, stage ? el('p', null, el('a', { href: '#foes/' + D.bosses.find((b) => b[1].some(([m, last]) => m === stage && last === 1))[0] }, T.maps[stage])) : null);
    const seal = ([id, score, rupees]) => cell(id, id, T.s[id][0], el('p.gm', null, T.s[id][1]), score ? el('p.up', null, el('span.nb', null, say('score_up', { n: score })), ' ', el('span.nb', null, say('rupee_up', { n: rupees }))) : null);
    function trophy([id, goals]) {
      const [a, b] = T.cups[id][1].split('{n}');
      const marks = goals.map((g, i) => (g ? el('span.nb', null, ic(MEDALS[i]), b === undefined ? null : id === 'time' ? `${g / 3600} h` : num(g)) : null));
      return cell(id, 't-' + id, T.cups[id][0], el('p.gm', null, a, ' ', marks, b));
    }
    const hoard = (title, about, cells) => el('div.win.hoard', null, title && el('h2', null, title), about && el('p.note.gm', null, about), el('ul', null, cells));
    const show = {
      items: () => el('div.things', null, G.items.map(item)),
      relics: () => [hoard(say('shop_r'), null, G.relics.filter((r) => r[5]).map(relic)), hoard(say('stage_r'), null, G.relics.filter((r) => r[6]).map(relic)), hoard(say('champ_r'), say('given'), G.relics.filter((r) => !r[5] && !r[6]).map(relic))],
      seals: () => hoard(null, null, G.seals.map(seal)),
      trophies: () => hoard(null, null, G.trophies.map(trophy)),
    };
    let shown = '';
    return { open([want]) {
      const kinds = Object.keys(show), kind = kinds.includes(want) ? want : kinds.find((k) => G[k].some((x) => x[0] === want)) || 'items';
      if (shown !== (shown = lang + kind)) {
        const names = { items: T.t.items_h, relics: say('relics'), seals: say('seals_t'), trophies: T.t.n_trophies_t };
        box.replaceChildren(el('nav.chips', null, kinds.map((k) => el('a', { href: '#items' + (k === 'items' ? '' : '/' + k), 'aria-current': k === kind && 'page' }, names[k]))), ...[show[kind]()].flat());
      }
      point(box, want);
    } };
  })();
  const plain = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  const chars = (() => {
    const grid = $('#hero-grid'), card = $('#hero-card'), find = $('#hero-find'), groups = $('#hero-groups'), none = $('#hero-none');
    let id = '', group = -1, cells = [], heads = [];
    function unlock(u) {
      if (!u) return null;
      const v = u[0] === 'Win' ? { s: T.maps[u[1]] } : u[0] === 'Slain' ? { s: T.foes[u[1]] } : { n: num(u[1] || 0) };
      return el('p.lock', null, ic(u[0] === 'Shop' || u[0] === 'Late' ? 'chest' : 'lock'), u[0] === 'Slain' ? el('a', { href: '#foes/' + u[1] }, say(u[0], v)) : el('span', null, say(u[0], v)));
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
      heads.forEach(({ at, h }, k) => { h.hidden = cells.slice(at, heads[k + 1] && heads[k + 1].at).every((c) => c.hidden); });
      none.hidden = n > 0; none.textContent = say('none');
      for (const b of $$('button', groups)) b.setAttribute('aria-pressed', +b.dataset.g === group);
    }
    find.addEventListener('input', sift);
    find.addEventListener('keydown', (e) => { if (e.key === 'Enter') { const c = cells.find((x) => !x.hidden); if (c) location.hash = c.hash; } });
    function open([want], again) {
      if (!cells.length) {
        cells = D.order.map((h) => el('a', { href: '#chars/' + h[0], 'data-c': h[0] }, who(h[0])));
        // un titre par serie, comme dans le jeu
        heads = cells.flatMap((c, i) => (i && D.order[i][6] === D.order[i - 1][6] && D.order[i][2] === D.order[i - 1][2] ? [] : [{ at: i, h: el('h3.gm', { 'data-s': D.order[i][6] }) }]));
        grid.replaceChildren(...heads.flatMap(({ at, h }, k) => [h, ...cells.slice(at, heads[k + 1] && heads[k + 1].at)]));
      }
      if (again || !groups.children.length) {
        heads.forEach(({ at, h }) => { h.textContent = T.series[h.dataset.s]; if (heads.filter((o) => D.order[o.at][2] === D.order[at][2]).length < 2) h.textContent = T.groups[D.order[at][2]]; });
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
    const clock = (t) => { t = Math.floor(t); const z = (n) => String(n).padStart(2, '0'), h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60; return (h ? h + ':' + z(m) : m) + ':' + z(t % 60); };
    // Boss Rush : pas de score, un temps (une heure moins les points, en centiemes)
    const rush = (s) => { const c = 360000 - s; return `${Math.floor(c / 6000)}:${String(Math.floor(c / 100) % 60).padStart(2, '0')}.${String(c % 100).padStart(2, '0')}`; };
    // Master Quest : des stages gagnes
    const points = (map, s) => (map === 'boss_rush' ? rush(s) : map === 'quest' ? [ic('castle'), ' ', num(s)] : num(s));
    const date = (day) => new Date(day * 864e5).toLocaleDateString(lang, { timeZone: 'UTC', year: 'numeric', month: 'long', day: 'numeric' });

    // pseudo dans la couleur de son titre ; titres 4 a 8 : cadre dore ; prestige : une Triforce qui se remplit
    function name(e) {
      const title = e.title & 15, p = Math.min(e.title >> 4, 4), n = el('b' + (title > 3 ? '.frame.f' + Math.min(title - 3, 5) : title ? '.t' + title : ''), null, e.name), o = el('span.nm', null, n);
      if (p > 0) {
        const tri = (x, y, on) => `<path d="M${x} ${y}l4 7h-8z" fill="${p > 3 ? '#b0101c' : on ? '#ffd23c' : '#5c5868'}"/>`, s = el('span.tri' + (p > 3 ? '.red' : p > 2 ? '.full' : ''));
        s.innerHTML = `<svg width="26" height="23" viewBox="0 0 17 15" role="img" aria-label="Prestige${p > 3 ? '' : ' ' + p}">${tri(8.5, 0, p > 2)}${tri(4, 8, true)}${tri(13, 8, p > 1)}</svg>`;
        o.append(s);
      }
      return o;
    }
    const first = (c) => String(c).split(',')[0];
    function podium(list, map) {
      if (!list.length) return null;
      return el('div.podium', null, list.slice(0, 3).map((e, i) => el('div.s' + (i + 1), null, who(first(e.character), true), el('div.box', null, ic(['gold', 'silver', 'bronze'][i]), name(e), el('div', null, points(map, e.score))))));
    }
    // detail du score, dans l'ordre du jeu (scores.rs, window_rows) : [nom, detail, points]
    function sum(e) {
      const p = e.parts, S = T.b.sum, plus = (n) => '+' + num(n), out = [];
      if (!p) return null;
      const exact = (s) => rush(360000 - Math.round(s * 100)), row = (k, about, pts) => out.push([S[k] || k, about, pts]);
      // ennemis d'avant le boss final, retrouves d'apres leurs points (profile.rs, counted_kills)
      const w = Math.round((e.seals || e.sealed || []).reduce((x, s) => x * (D.tough.seals[s] || 1), D.tough.diffs[e.difficulty] || 0) * 100), n = Math.ceil(p.kills * 5 / (w || 1));
      const before = p.flat && w && n < e.kills && Math.floor(n * w / 5) === p.kills;
      row(before ? 'before' : 'foes', num(before ? n : e.kills), plus(p.kills));
      if (before) row('all', num(e.kills), '');
      if (p.combo) row('combo', 'x' + (1 + p.combo / Math.max(p.kills, 1)).toFixed(2), plus(p.combo));
      row('time', p.won && p.down ? exact(p.down) : clock(e.time), plus(p.time));
      if (p.bosses) row('bosses', '', plus(p.bosses));
      if (p.mid) row('mid', exact(p.mid_fight), plus(p.mid));
      if (p.won) row('won', '', plus(p.won));
      if (p.fast || (p.won && p.fight)) {
        const from = 5 * Math.floor(Math.max(0, 100 - p.fast) / 8);
        row('fast', p.fight ? exact(p.fight) : `${from}-${from + 5} s`, `+${p.fast || 0} %`);
      }
      if (Math.abs(p.mult - 1) > .001) row('mult', '', 'x' + p.mult.toFixed(2));
      const gems = (p.rupees || 0) - (p.fusions || 0);
      if (gems > 0) row('rupees', num(gems / 10), plus(gems));
      if (p.fusions) row('fusions', num(Math.ceil(p.fusions / 5000)), plus(p.fusions));
      const guest = p.guest && D.bosses.find((b) => b[5] === p.guest);
      if (p.guest) row(guest ? T.foes[guest[0]] : say('mini'), '', plus(p.guest));
      if (p.clean) row('clean', '', plus(p.clean));
      row('score', '', num(e.score));
      return el('dl.sum', null, out.map(([k, about, pts]) => el('div', null, el('dt', null, k), ' ', el('dd', null, about), ' ', el('dd', null, pts))));
    }
    // les stages d'une quete, dans l'ordre ; le dernier, barre, est celui ou elle s'arrete
    const road = (e) => el('ol.road', null, [...e.stages, e.fell].filter(Boolean).map((m, k) => el('li' + (k < e.stages.length ? '' : '.fell'), { title: T.maps[m] }, thumb(m), el('span.sr', null, T.maps[m]))));
    function kit(e) {
      const b = e.build, group = (list, of) => (list && list.length ? el('div', null, list.map((x) => { const k = Array.isArray(x) ? x[0] : x; return of[k] ? it(k, Array.isArray(of[k]) ? of[k][0] : of[k]) : null; })) : null);
      return el('div.kit', null, b && [group(b.weapons, T.w), group(b.items, T.i), group(b.relics, T.r)], group(e.seals, T.s),
        el('span.hero-n', null, heroName(e.character)), el('span', null, [T.diffs[e.difficulty], clock(e.time), e.stages && `${say('lv')} ${num(e.level)}`].filter(Boolean).join(' - ')), sum(e), e.stages && road(e));
    }
    // tableau : 10 lignes, puis toutes ; « + » ouvre l'equipement
    function board(list, map, diff, top) {
      const more_t = say('gear') + ' - ' + T.b.sum.score;
      const body = el('tbody'), more = el('div.more-b');
      function rows(all) {
        body.replaceChildren(...list.slice(0, all ? list.length : 10).flatMap((e) => {
          const plus = el('button.plus', { type: 'button', 'aria-expanded': 'false', 'aria-label': more_t, title: more_t }, '+');
          const tr = el(`tr.${e.won ? 'won' : 'lost'}.r${e.rank}`, null,
            el('td', null, e.rank), el('td.mid', null, who(first(e.character))), el('td.wide', null, name(e)),
            diff && [el('td.hero-n.opt.mid', null, heroName(e.character)), el('td.opt.mid', null, el('small', null, e.stages ? clock(e.time) : T.diffs[e.difficulty] || ''))], el('td.num.opt.mid', null, el('small', null, num(e.kills)), ' ', ic('skull')),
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
    // stages a choisir, le record de chacun dans l'image
    const stages = (ids, root, top, cls = '') => el('div.stages' + cls, null, ids.map((m) => {
      const e = top(m);
      return el('a.win', { href: `${root}/${m}` }, el('div.pic', null, thumb(m), e && el('em', null, points(m, e.score))), el('div.cap', null, el('h3', null, T.maps[m]), el('div.top', null, e ? [ic('crown'), name(e)] : '-')));
    }));
    const hall = (h, icon, about, list, none) => el('div.win', null, el('h2', null, icon, h), about && el('p.note', null, about), medals(list, none));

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
        d.scores.length ? [podium(d.scores, d.map), el('div.win', null, board(d.scores.map((e) => ({ ...e, sealed: d.seals })), d.map, false))] : note(say('none_yet'))];
      },
      async world(map, players) {
        players = /^[1-4]$/.test(players) ? players : '1';
        const old = view === 'archive', root = '#scores/' + view, all = old ? D.maps : [...D.maps, ...D.dlc.maps, ...D.tree.maps], home = view === 'dlc' ? 'world' : view, file = old && await get('archive.json', true);
        if (!all.includes(map)) {
          const tops = old ? { stages: Object.fromEntries(D.maps.map((m) => [m, file.boards[m + '|1']])) } : await get('/api/tops?players=1', true);
          const top = (m) => (tops.stages[m] || [])[0];
          if (old) return stages(all.filter((m) => file.boards[m + '|1']), root, top);
          // les deux histoires, comme dans le jeu
          return [el('h2.title', null, 'A Link to the Past'), stages(D.maps, '#scores/world', top), el('h2.title', null, T.t.dlc_h), stages(D.dlc.maps, '#scores/world', top, '.dlc')];
        }
        const list = async (top) => (old ? file.boards[`${map}|${players}`] || [] : (await get(`/api/scores?map=${map}&players=${players}${top ? '&top=500' : ''}`, true)).scores);
        const rows = await list(), body = el('div.win');
        const fill = (l) => body.replaceChildren(...[board(l, map, true, old ? null : async () => fill(await list(true)))].flat());
        if (rows.length) fill(rows);
        return [el('div.win.banner', null, thumb(map), el('div', null, el('h3', null, T.maps[map]),
          el('div.chips', null, ['1', '2', '3', '4'].map((n) => el('a', { href: `${root}/${map}/${n}`, 'aria-current': n === players && 'true' }, n === '1' ? say('solo') : say('coop', { n }))))),
        el('a.btn', { href: '#scores/' + home }, '\u2190 ' + say({ world: 'story' }[home] || home))),
        rows.length ? [podium(rows, map), body] : note(say(old ? 'empty' : 'none_yet'))];
      },
      // adresse d'avant la 1.7.0 : les stages de The Minish Cap avaient leur onglet
      dlc: (map, players) => VIEWS.world(map, players),
      // Master Quest : les quetes, et le premier stage, qui a son classement
      async quest(map, players) {
        if (D.tree.maps.includes(map)) return VIEWS.world(map, players);
        const [q, tops] = await Promise.all([get('/api/quest?top=500', true), get('/api/tops?players=1', true)]), runs = q.runs.map((r) => ({ ...r, score: r.wins, won: true }));
        return [note(say('quest_about')), runs.length ? [podium(runs, 'quest'), el('div.win', null, board(runs, 'quest', true))] : note(say('quest_none')),
          el('h2.title', null, T.maps[D.tree.maps[0]]), note(say('tree_about')), stages(D.tree.maps, '#scores/quest', (m) => (tops.stages[m] || [])[0], '.one')];
      },
      async hall() {
        const [m, l] = await Promise.all([get('/api/daily/medals', true), get('/api/legends', true)]);
        return el('div.halls', null, hall(`${say('medals')} - ${say('daily')}`, ic('cup'), '', m.medals, 'medals_none'), hall(say('legends'), ic('crown'), say('legends_about'), l.solo, 'legends_none'),
          hall(say('knights'), it('mirror_shield'), say('knights_about'), l.coop, 'knights_none'));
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
      const mine = ++turn, chip = (v, icon, label) => el('a', { href: '#scores/' + v, 'aria-current': (view === 'dlc' ? 'world' : view) === v && 'true' }, icon ? ic(icon) : it('mojo'), label);
      const nav = el('div.chips', null, chip('daily', 'star', say('daily')), chip('world', 'globe', say('story')), chip('quest', '', say('quest')), chip('hall', 'cup', say('medals')), chip('history', 'scroll', say('history')));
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

  // ---------------------------------------------------------------- titre : de temps en temps, la fee du jeu passe et touche l'epee, qui brille comme sur
  // l'ecran titre d'A Link to the Past : une etoile s'ouvre sur la garde, puis un eclat descend la lame (memes durees que l'original).
  // Tout est dessine a points entiers sur la grille du titre (381 x 122) ; f compte des soixantiemes de seconde.
  if (!calm) {
    const logo = $('.logo'), AXIS = 236, load = (src) => new Promise((ok, no) => { const i = new Image(); i.onload = () => ok(i); i.onerror = no; i.src = src; });
    let cx, art, side = -1;
    const later = (s) => setTimeout(pass, s * 1000);
    const star = (x, y, f) => { // s'ouvre et se referme
      const k = f < 0 ? -1 : [4, 8, 14, 20, 26, 30, 34].findIndex((end) => f < end);
      if (k >= 0) cx.drawImage(art[1], [0, 1, 3, 4, 3, 1, 0][k] * 15, 0, 15, 15, x - 7, y - 7, 15, 15);
    };
    const glide = (a, b, u, wave) => [a[0] + (b[0] - a[0]) * u * u * (3 - 2 * u), a[1] + (b[1] - a[1]) * u + wave * Math.sin(u * 9.42) * Math.sin(u * Math.PI)].map(Math.round);
    async function pass() {
      // autre onglet, titre hors de vue ou encore en train d'arriver : plus tard
      if (document.hidden || !logo.offsetWidth || logo.getBoundingClientRect().bottom < 120 || logo.classList.contains('play')) return later(3);
      if (!art) {
        try { art = await Promise.all(['img/fairy.png', 'img/glint.png', 'img/gleam.png'].map(load)); } catch (e) { return; }
        const cv = el('canvas.fay', { width: 421, height: 142, 'aria-hidden': 'true' });
        logo.append(cv);
        cx = cv.getContext('2d');
        cx.translate(20, 10);
      }
      side = -side; // une fois de gauche a droite, une fois de droite a gauche
      const from = [side > 0 ? 8 : 372, 22], by = [AXIS - 15 * side, 9], to = [side > 0 ? 372 : 8, 14]; // au creux de la garde
      const near = 20 + Math.abs(by[0] - from[0]) / 1.1, off = near + 85, gone = off + Math.abs(to[0] - by[0]) / 1.4;
      const at = (f) => f < near ? glide(from, by, Math.max(0, (f - 20) / (near - 20)), -12) : f < off ? [by[0], by[1] + Math.round(2.5 * Math.sin((f - near) / 9))] : glide(by, to, Math.min(1, (f - off) / (gone - off)), 12);
      let t0 = 0;
      requestAnimationFrame(function draw(ms) {
        t0 = t0 || ms;
        const f = Math.floor((ms - t0) * .06);
        cx.clearRect(-20, -10, 421, 142);
        if (f > gone + 34 || !logo.offsetWidth) return later(18 + Math.random() * 14);
        requestAnimationFrame(draw);
        for (let b = 20; b < Math.min(f, gone); b += 5) { // poudre de fee : une petite croix, puis un point qui tombe et clignote
          const age = f - b, k = b / 5;
          if (age > 32) continue;
          const [x, y] = at(b), px = x - 5 * side + k * 7 % 9 - 4, py = y + k * 5 % 7 + (age >> 3);
          cx.fillStyle = ['#fff', '#fff0a8', '#a4acf0'][k % 3];
          if (age < 9) { cx.fillRect(px - 1, py, 3, 1); cx.fillRect(px, py - 1, 1, 3); } else if (age < 20 || age & 2) cx.fillRect(px, py, 1, 1);
        }
        const shine = f - near - 44;
        if (shine >= 0 && shine < 24) for (let c = 0; c < 11; c++) for (const [gold, h] of [[11, 14], [0, 10]]) { // en biais : or pale au bord, blanc au milieu
          const y = shine * 4 - 8 - (c * .7 | 0) + (14 - h) / 2;
          cx.drawImage(art[2], c + gold, y, 1, h, AXIS - 5 + c, 36 + y, 1, h);
        }
        star(AXIS, 27, f - near - 8);
        if (f >= 14 && f < gone) {
          cx.save();
          cx.translate(...at(f));
          cx.scale(-side, 1); // la baguette en avant
          cx.drawImage(art[0], f % 12 < 6 ? 0 : 16, 0, 16, 16, -8, -8, 16, 16);
          cx.restore();
        }
        star(...from, f);
        star(...to, f - Math.round(gone) + 14);
      });
    }
    later(5);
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
