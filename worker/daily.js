// Defi du jour (1.1.1) : chaque jour UTC, le meme stage, le meme personnage, les memes Sceaux (1 a tous)
// et la meme graine pour tous, en Heros, avec les achats de Kakariko et les faveurs de la Grande Fee et les armes debloquees du joueur (1.1.2 ; le jeu tire les reliques
// du jour de la graine). Essais illimites, la meilleure partie
// du jour compte. Le jour termine (et deux heures de grace pour les parties commencees la veille),
// les trois premiers et tous les participants recoivent des rubis rouges, reclames par le jeu avec sa
// cle de joueur (une seule fois par jour et par cle).
//
//   GET  /api/daily                 -> defi du jour (stage, personnage, Sceaux, graine) et son top 100
//   POST /api/daily   (JSON)        -> partie d'au moins 3 min ; sans `key`, le serveur en cree une
//   GET  /api/daily/medals          -> palmares : medailles d'or, d'argent et de bronze par joueur, top 500 (1.2.3)
//   GET  /api/daily/history[?days=all] -> 1.3.3 : top 3 des defis termines, les 7 derniers (le jeu) ou tous (le site)
//   POST /api/daily/claim  {key, token} -> recompenses des defis termines pas encore reclames. `token` (tire par le jeu, garde
//                                   jusqu'a la reponse) : la meme demande redonne les memes recompenses, une reponse perdue ne
//                                   fait rien perdre ; `pending` : jours payes plus tard (parties encore a verifier)
//
// Base existante : worker/migrations/0111_daily.sql. Aucune donnee personnelle : le pseudo choisi, la
// partie et l'empreinte SHA-256 de la cle du joueur (cle tiree au hasard par le serveur).
import { pack } from "./replays.js";
import { ROSTER } from "./roster.js";

export const DAY = 86400;
// parties commencees avant minuit acceptees jusqu'a 2 h ; le classement de la veille est fige ensuite
export const GRACE = 7200;
export const MIN_TIME = 180;
// difficulte Heros (4e de meta.ron) et des Sceaux qui rapportent (jamais le Sceau du hasard, sans bonus de score)
export const DIFFICULTY = 3;
// 1.4.2 : difficulte tiree chaque jour, Difficile (3e) ou Heros ; les jours d'avant (NULL) restent en Heros
export const DIFFICULTIES = [2, 3];
// 1.6.1 : 1 000 000 / 500 000 / 250 000, et 100 000 pour chaque autre participant (1.3.1 : 150 000 / 75 000 / 50 000, 20 000)
export const PRIZES = [1000000, 500000, 250000];
export const PARTICIPATION = 100000;
export const KEY_RE = /^[0-9a-f]{32}$/;

export function hex(bytes) {
  return [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
}

export async function sha(text) {
  return hex(new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text))));
}

/// Melange d'un entier 32 bits (murmur3 fmix32).
export function mix(n) {
  let x = n >>> 0;
  x = Math.imul(x ^ (x >>> 16), 0x85ebca6b) >>> 0;
  x = Math.imul(x ^ (x >>> 13), 0xc2b2ae35) >>> 0;
  return (x ^ (x >>> 16)) >>> 0;
}

const list = (v) => (v || "").split(",").filter((x) => x.trim() !== "");

/// Sceaux possibles pour le defi : ceux qui augmentent le score (SEAL_IDS / SEAL_BONUSES, ordre de meta.ron).
export function dailySeals(env) {
  const bonus = list(env.SEAL_BONUSES).map(Number);
  return list(env.SEAL_IDS).filter((_, k) => bonus[k] > 0);
}

/// Stages derriere un rideau tant que la Pyramide n'est pas gagnee (crates/game/src/stages.rs).
const HIDDEN = ["pyramid_wtf", "boss_rush"];

/// Defi d'un jour d'apres son numero : stage, personnage, Sceaux (de 1 a tous, dans l'ordre de `seals`), graine.
export function pick(day, stages, roster = ROSTER, seals = []) {
  const h = mix(day ^ 0x5eed);
  const pool = [...seals];
  const chosen = new Set();
  let x = mix(h ^ 0x51ea1);
  for (let n = seals.length ? 1 + (mix(h ^ 0x5ea15) % seals.length) : 0; n > 0; n--) {
    x = mix(x + 1);
    chosen.add(pool.splice(x % pool.length, 1)[0]);
  }
  const picked = seals.filter((s) => chosen.has(s)).join(",");
  const difficulty = DIFFICULTIES[mix(h ^ 0xd1ff) % DIFFICULTIES.length];
  return { day, map: stages[h % stages.length], character: roster[mix(h) % roster.length], seals: picked, seed: mix(h ^ 0x9e3779b9), difficulty };
}

/// Classement du jour fige (recompenses, palmares) ?
export function closed(day, now) {
  return now >= (day + 1) * DAY + GRACE;
}

/// Rang d'une partie du jour parmi les pseudos (un pseudo joue sur plusieurs appareils compte une fois) ;
/// `dup` : le meme pseudo a mieux fait ce jour-la depuis un autre appareil. A la meme seconde : `me.id` (rowid) departage,
/// comme dans le classement du jour, l'historique et le palmares (une seule place par joueur, une seule prime par place).
function rankOf(db, day, me) {
  return db
    .prepare(
      `SELECT COUNT(DISTINCT CASE WHEN lower(name) != lower(?4) THEN lower(name) END) AS n, SUM(lower(name) = lower(?4)) AS dup
       FROM daily WHERE day = ?1 AND (score > ?2 OR (score = ?2 AND (created < ?3 OR (created = ?3 AND rowid < ?5)))) AND COALESCE(verified, 1) = 1`
    )
    .bind(day, me.score, me.created, me.name, me.id);
}

/// Recompense d'une place (1 = premier) : prix du podium et participation.
export function reward(rank) {
  // podium : le prix seul ; les autres : la participation
  return PRIZES[rank - 1] || PARTICIPATION;
}

/// Partie valable pour le defi `def` (en plus des controles du classement, `check`) ? Code d'erreur, ou null.
export function dailyCheck(s, def, now, env) {
  const today = Math.floor(now / DAY);
  if (!Number.isInteger(s.day) || (s.day !== today && !(s.day === today - 1 && !closed(s.day, now)))) return "daily_over";
  if (!def || s.map !== def.map || s.character !== def.character) return "daily_over";
  if (s.players !== undefined && s.players !== 1) return "bad_request";
  const diff = def.difficulty ?? DIFFICULTY;
  if (s.difficulty !== diff) return "implausible";
  // multiplicateurs du jeu (score_mult, kill_weight) : difficulte x Sceau du jour
  const ids = list(env.SEAL_IDS);
  const ks = list(def.seals).map((s) => ids.indexOf(s)).filter((k) => k >= 0);
  const bonus = ks.reduce((a, k) => a + (Number(list(env.SEAL_BONUSES)[k]) || 0), 0);
  const mult = (Number(list(env.DIFF_MULTS)[diff]) || 1) * (1 + bonus);
  const hp = ks.reduce((a, k) => a * (Number(list(env.SEAL_HP)[k]) || 1), Number(list(env.DIFF_HP)[diff]) || 1);
  if (Math.abs(s.mult - mult) > 1e-4 || (s.kw !== undefined && Math.abs(s.kw - hp) > 1e-4)) return "implausible";
  if (!(s.time >= MIN_TIME)) return "too_short";
  if (s.key !== undefined && (typeof s.key !== "string" || !KEY_RE.test(s.key))) return "bad_request";
  return null;
}

/// 1.4.5 : replay joue avec la graine, la difficulte et les Sceaux du jour ? (le verificateur rejoue le replay
/// tel quel : sans ce controle, une partie sur une graine choisie passait). `rep` : texte accepte par `replayOf`.
export function dailyReplayOk(rep, def) {
  const v = JSON.parse(rep);
  // au defi du jour, ni marchand d'armes ni relique de champion
  if (v.acts.some((a) => a?.[1]?.t === "merchant" || a?.[1]?.r?.Relic !== undefined)) return false;
  // 1.5.1 : ni personnage modifie (menu Personnalisation)
  if (v.mods?.own_stats || v.mods?.own_weapon) return false;
  const ids = (a) => JSON.stringify([...a].sort());
  return v.seed === def.seed && v.difficulty === (def.difficulty ?? DIFFICULTY) && ids(Array.isArray(v.seals) ? v.seals : []) === ids(list(def.seals));
}

/// 1.4.5 : partie `w` (ligne de `daily_wait`) confirmee : elle remplace la meilleure du jour du joueur si elle fait
/// mieux ; ses autres parties en attente qui ne font pas mieux partent avec elle.
export function confirmDaily(db, w) {
  return db.batch([
    db
      .prepare(
        `INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, build, replay, falls, parts, version, verified)
         SELECT day, key_hash, name, score, time, kills, won, created, build, replay, falls, parts, version, 1 FROM daily_wait WHERE id = ?1
         ON CONFLICT (day, key_hash) DO UPDATE SET name = excluded.name, score = excluded.score, time = excluded.time,
           kills = excluded.kills, won = excluded.won, created = excluded.created, build = excluded.build, replay = excluded.replay,
           falls = excluded.falls, parts = excluded.parts, version = excluded.version, verified = 1
         WHERE excluded.score > daily.score`
      )
      .bind(w.id),
    db.prepare(`DELETE FROM daily_wait WHERE day = ?1 AND key_hash = ?2 AND score <= ?3`).bind(w.day, w.key_hash, w.score),
  ]);
}

/// Defi du jour, fixe une fois pour toutes a sa premiere demande (une mise a jour du jeu ne le change pas).
async function challenge(env, day) {
  const db = env.DB;
  // jamais les deux stages caches (1.5.0) : ils se gagnent, et le Boss Rush n'a pas de score ; ceux du DLC en sont (1.6.0), et l'arbre Mojo (1.7.0)
  const stages = (env.STAGES || "").split(",").map((s) => s.trim()).filter((s) => s && !HIDDEN.includes(s));
  const p = pick(day, stages.length ? stages : ["hyrule_field"], ROSTER, dailySeals(env));
  await db
    .prepare(`INSERT OR IGNORE INTO daily_days (day, map, character, seals, seed, difficulty) VALUES (?1, ?2, ?3, ?4, ?5, ?6)`)
    .bind(day, p.map, p.character, p.seals, p.seed, p.difficulty)
    .run();
  const d = await db.prepare(`SELECT day, map, character, seals, seed, difficulty FROM daily_days WHERE day = ?1`).bind(day).first();
  return d && { ...d, difficulty: d.difficulty ?? DIFFICULTY };
}

function boardKey(day) {
  return new Request(`https://cache.local/daily/v1?day=${day}`);
}

/// 1.3.0 : palmares entier (le top 500 est montre ; `me` est cherche dans le reste)
const MEDALS_KEY = new Request("https://cache.local/daily/medals/v3");

/// 1.3.3 : historique des podiums (7 derniers jours pour le jeu, tous pour le site), par jour fige.
function historyKey(all, last) {
  return new Request(`https://cache.local/daily/history/v1?all=${all ? 1 : 0}&last=${last}`);
}

/// 1.1.4 : le pseudo est-il a ce joueur ? Libre : il le devient (en une requete, deux nouveaux joueurs
/// ne peuvent pas le prendre ensemble). Pris par une autre cle : faux.
export async function ownName(db, name, kh) {
  const [, mine] = await db.batch([
    db
      .prepare(`INSERT INTO names (name, key_hash) SELECT lower(?1), ?2 WHERE NOT EXISTS (SELECT 1 FROM names WHERE name = lower(?1))`)
      .bind(name, kh),
    db.prepare(`SELECT 1 AS ok FROM names WHERE name = lower(?1) AND key_hash = ?2`).bind(name, kh),
  ]);
  return mine.results.length > 0;
}

/// 1.1.3 : effet du pseudo (offrandes de la Grande Fee) garde par pseudo : il s'affiche sur toutes les parties du joueur
/// (classements des stages, defi du jour, palmares). 1.5.3 : le joueur le choisit, le dernier recu remplace le precedent ;
/// 0 (nom simple) ne cree pas de ligne.
export function saveTitle(db, name, title) {
  return db
    .prepare(title > 0
      ? `INSERT INTO titles (name, title) VALUES (lower(?1), ?2) ON CONFLICT (name) DO UPDATE SET title = excluded.title`
      : `UPDATE titles SET title = ?2 WHERE name = lower(?1)`)
    .bind(name, title);
}

/// Joueur renomme (worker/index.js) : classements du jour et palmares relus.
export async function forgetDaily(now) {
  const today = Math.floor(now / DAY);
  const last = closed(today - 1, now) ? today : today - 1;
  await Promise.all([caches.default.delete(boardKey(today)), caches.default.delete(boardKey(today - 1)), caches.default.delete(MEDALS_KEY),
    caches.default.delete(historyKey(false, last)), caches.default.delete(historyKey(true, last))]);
}

/// Palmares entier (jours figes seulement), garde en cache 5 min : toutes les medailles, triees.
/// 1.1.4 : un joueur = un pseudo (comme le classement mondial), meme s'il joue sur plusieurs appareils :
/// sa meilleure partie du jour compte, ses medailles se cumulent.
async function medalsAll(db, today, now) {
  const cache = caches.default;
  const hit = await cache.match(MEDALS_KEY);
  if (hit) return hit;
  const last = closed(today - 1, now) ? today : today - 1;
  const rows = await db
    .prepare(
      `WITH b AS (
         SELECT rowid AS id, day, name, lower(name) AS lname, score, created,
                ROW_NUMBER() OVER (PARTITION BY day, lower(name) ORDER BY score DESC, created ASC, rowid ASC) AS rn
         FROM daily WHERE day < ?1 AND COALESCE(verified, 1) = 1
       ), r AS (
         SELECT day, name, lname, ROW_NUMBER() OVER (PARTITION BY day ORDER BY score DESC, created ASC, id ASC) AS rk FROM b WHERE rn = 1
       ), n AS (
         -- SQLite : \`name\` vient de la ligne du MAX(day), la derniere journee jouee
         SELECT lname, name, MAX(day) AS day, SUM(rk = 1) AS gold, SUM(rk = 2) AS silver, SUM(rk = 3) AS bronze, COUNT(*) AS played
         FROM r GROUP BY lname
       )
       SELECT n.name, gold, silver, bronze, played, COALESCE(tt.title, 0) AS title FROM n LEFT JOIN titles tt ON tt.name = n.lname
       WHERE gold + silver + bronze > 0
       ORDER BY gold DESC, silver DESC, bronze DESC, played DESC`
    )
    .bind(last)
    .all();
  const medals = rows.results.map((r, i) => ({ rank: i + 1, name: r.name, gold: r.gold, silver: r.silver, bronze: r.bronze, played: r.played, title: r.title }));
  const res = new Response(JSON.stringify(medals), { headers: { "Content-Type": "application/json", "Cache-Control": "public, max-age=300" } });
  await cache.put(MEDALS_KEY, res.clone());
  return res;
}

export async function daily(request, env, url, { json, refuse, ipHash, check, shownName, limit, buildOf, readBuild, partsOf, replayOf, REPLAY_MAX, meOf, inTeam, withMe }) {
  const db = env.DB;
  const now = Math.floor(Date.now() / 1000);
  const today = Math.floor(now / DAY);
  const path = url.pathname;
  const m = request.method;
  if (path === "/api/daily" && m === "GET") {
    const cache = caches.default;
    const me = meOf(url);
    const dailyEntry = (r, character, difficulty) => ({ name: r.name, score: r.score, character, time: r.time, kills: r.kills, won: !!r.won, difficulty: difficulty ?? DIFFICULTY, title: r.title, build: readBuild(r.build) ?? undefined, replay: r.replay ?? undefined, falls: r.falls ?? undefined, parts: readBuild(r.parts) ?? undefined });
    // 1.3.0 : place du joueur hors du top 100 (sa meilleure partie du jour)
    const look = async (body) => {
      const r = await db
        .prepare(
          `SELECT d.rowid AS id, d.name, d.score, d.created, d.time, d.kills, d.won, d.build, d.replay, d.falls, d.parts, COALESCE(t.title, 0) AS title
           FROM daily d LEFT JOIN titles t ON t.name = lower(d.name) WHERE d.day = ?1 AND lower(d.name) = ?2 AND COALESCE(d.verified, 1) = 1
           ORDER BY d.score DESC, d.created ASC, d.rowid ASC LIMIT 1`
        )
        .bind(today, me)
        .first();
      if (!r) return null;
      const better = await rankOf(db, today, r).first();
      return { rank: (better?.n || 0) + 1, ...dailyEntry(r, body.character, body.difficulty) };
    };
    const hit = await cache.match(boardKey(today));
    if (hit) return withMe(hit, "scores", me, look);
    const def = await challenge(env, today);
    const rows = await db
      .prepare(
        `SELECT name, score, time, kills, won, title, build, replay, falls, parts FROM (
           SELECT d.rowid AS id, d.name, d.score, d.time, d.kills, d.won, d.created, d.build, d.replay, d.falls, d.parts, COALESCE(t.title, 0) AS title,
                  ROW_NUMBER() OVER (PARTITION BY lower(d.name) ORDER BY d.score DESC, d.created ASC, d.rowid ASC) AS rn
           FROM daily d LEFT JOIN titles t ON t.name = lower(d.name) WHERE d.day = ?1 AND COALESCE(d.verified, 1) = 1
         ) WHERE rn = 1 ORDER BY score DESC, created ASC, id ASC LIMIT 100`
      )
      .bind(today)
      .all();
    const scores = rows.results.map((r, i) => ({ rank: i + 1, ...dailyEntry(r, def.character, def.difficulty) }));
    const res = json({ ok: true, ...def, seals: list(def.seals), ends: (today + 1) * DAY - now, prizes: PRIZES, participation: PARTICIPATION, scores }, 200, { "Cache-Control": "public, max-age=60" });
    await cache.put(boardKey(today), res.clone());
    return withMe(res, "scores", me, look);
  }
  if (path === "/api/daily" && m === "POST") {
    if (!(request.headers.get("Content-Type") || "").startsWith("application/json")) return refuse("bad_request", 415);
    const text = await request.text();
    if (text.length > 4096 + REPLAY_MAX) return refuse("bad_request", 413);
    let s;
    try {
      s = JSON.parse(text);
    } catch {
      return refuse("bad_request");
    }
    const def = await db.prepare(`SELECT map, character, seals, seed, difficulty FROM daily_days WHERE day = ?1`).bind(s?.day ?? -1).first();
    const err = check(s, env) || dailyCheck(s, def, now, env);
    if (err) return refuse(err, err === "old_version" ? 409 : 400);
    const rep = replayOf(s, true);
    if (rep === null || (rep && !dailyReplayOk(rep, def))) return refuse("bad_request");
    if (!(await limit(request, env, db, now))) return refuse("rate_limited", 429);
    const key = s.key || hex(crypto.getRandomValues(new Uint8Array(16)));
    const kh = await sha(key);
    if (!(await ownName(db, shownName(s), kh))) return refuse("name_taken", 409);
    // meilleure partie du jour par joueur : la partie attend a part (`daily_wait`) et ne remplace la precedente
    // qu'une fois verifiee (`confirmDaily`) ; pas mieux que la partie verifiee, ou deja envoyee : rien n'est garde
    const rid = rep ? hex(crypto.getRandomValues(new Uint8Array(8))) : null;
    const known = await db
      .prepare(
        `SELECT 1 FROM daily WHERE day = ?1 AND key_hash = ?2 AND score >= ?3 AND COALESCE(verified, 1) = 1
         UNION ALL SELECT 1 FROM daily_wait WHERE day = ?1 AND key_hash = ?2 AND score = ?3 LIMIT 1`
      )
      .bind(s.day, kh, s.score)
      .first();
    if (!known) await db.batch([
      ...(rid ? [db.prepare(`INSERT INTO replays (id, data, created) VALUES (?1, ?2, ?3)`).bind(rid, await pack(rep), now)] : []),
      db
        .prepare(
          `INSERT INTO daily_wait (day, key_hash, name, score, time, kills, won, created, build, replay, falls, parts, version)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)`
        )
        .bind(s.day, kh, shownName(s), s.score, s.time, s.kills, s.won ? 1 : 0, now, buildOf(s.build) || null, rid, s.falls ?? null, partsOf(s), s.version),
    ]);
    if (s.title !== undefined) await saveTitle(db, shownName(s), s.title).run();
    const me = await db
      .prepare(
        // partie en attente : elle prendra la ligne du joueur dans `daily`, ou une nouvelle a la suite
        `SELECT rowid AS id, score, created, name FROM daily WHERE day = ?1 AND key_hash = ?2
         UNION ALL SELECT COALESCE((SELECT rowid FROM daily WHERE day = ?1 AND key_hash = ?2), 1e15), score, created, name
         FROM daily_wait WHERE day = ?1 AND key_hash = ?2 ORDER BY score DESC, created LIMIT 1`
      )
      .bind(s.day, kh)
      .first();
    const better = await rankOf(db, s.day, me).first();
    // 1.5.0 : record du jour : mieux que toutes les parties des autres joueurs (il en faut au moins une) ; 1.5.1 : celles
    // en attente comptent tant qu'aucune n'est verifiee
    const top = await db
      .prepare(
        `SELECT COALESCE((SELECT MAX(score) FROM daily WHERE day = ?1 AND key_hash != ?2 AND COALESCE(verified, 1) = 1),
           (SELECT MAX(score) FROM daily_wait WHERE day = ?1 AND key_hash != ?2)) AS top`
      )
      .bind(s.day, kh)
      .first();
    const record = top?.top != null && s.score > top.top && !known && s.score >= me.score;
    await caches.default.delete(boardKey(s.day));
    return json({ ok: true, rank: (better?.n || 0) + 1, best: me.score, record, key: s.key ? undefined : key });
  }
  if (path === "/api/daily/medals" && m === "GET") {
    const all = await (await medalsAll(db, today, now)).json();
    const me = meOf(url);
    const mine = me && all.findIndex((e) => inTeam(e.name, me)) >= 500 ? all.find((e) => inTeam(e.name, me)) : undefined;
    return json({ ok: true, medals: all.slice(0, 500), me: mine }, 200, { "Cache-Control": mine ? "no-store" : "public, max-age=300" });
  }
  if (path === "/api/daily/history" && m === "GET") {
    const all = url.searchParams.get("days") === "all";
    const last = closed(today - 1, now) ? today : today - 1;
    const key = historyKey(all, last);
    const hit = await caches.default.match(key);
    if (hit) return hit;
    // meme ordre que le classement du jour : meilleure partie de chaque pseudo, puis la plus ancienne
    const rows = await db
      .prepare(
        `WITH b AS (
           SELECT d.*, d.rowid AS id, ROW_NUMBER() OVER (PARTITION BY day, lower(name) ORDER BY score DESC, created ASC, rowid ASC) AS rn
           FROM daily d WHERE day < ?1 AND day >= ?2 AND COALESCE(verified, 1) = 1
         ), r AS (
           SELECT *, ROW_NUMBER() OVER (PARTITION BY day ORDER BY score DESC, created ASC, id ASC) AS rk FROM b WHERE rn = 1
         )
         SELECT r.day, r.rk, r.name, r.score, r.time, r.kills, r.won, r.build, r.replay, r.falls, r.parts,
                COALESCE(t.title, 0) AS title, dd.map, dd.character, dd.seals, dd.difficulty
         FROM r LEFT JOIN titles t ON t.name = lower(r.name) LEFT JOIN daily_days dd ON dd.day = r.day
         WHERE r.rk <= 3 ORDER BY r.day DESC, r.rk`
      )
      .bind(last, all ? 0 : last - 7)
      .all();
    const days = [];
    for (const r of rows.results) {
      const difficulty = r.difficulty ?? DIFFICULTY;
      if (days.at(-1)?.day !== r.day) days.push({ day: r.day, map: r.map || "", character: r.character || "", seals: list(r.seals), difficulty, scores: [] });
      days.at(-1).scores.push({
        rank: r.rk, name: r.name, score: r.score, character: r.character || "", time: r.time, kills: r.kills, won: !!r.won, difficulty,
        title: r.title, build: readBuild(r.build) ?? undefined, replay: r.replay ?? undefined, falls: r.falls ?? undefined, parts: readBuild(r.parts) ?? undefined,
      });
    }
    // jours figes : rien ne change avant le prochain (sauf un renommage, qui vide ce cache)
    const res = json({ ok: true, days }, 200, { "Cache-Control": "public, max-age=600" });
    await caches.default.put(key, res.clone());
    return res;
  }
  if (path === "/api/daily/claim" && m === "POST") {
    let b;
    try {
      b = JSON.parse(await request.text());
    } catch {
      return refuse("bad_request");
    }
    if (typeof b?.key !== "string" || !KEY_RE.test(b.key)) return refuse("bad_request");
    const kh = await sha(b.key);
    const last = closed(today - 1, now) ? today : today - 1;
    // `claimed` : 0 pas encore, 1 paye (jeux d'avant), sinon la demande (`token`) qui l'a paye
    if (b.token !== undefined && !(Number.isSafeInteger(b.token) && b.token > 1)) return refuse("bad_request");
    const token = b.token ?? 1;
    // un jour dont une partie attend encore sa verification est paye ensuite, au bon rang (au bout d'un jour, sans elle) :
    // celle du joueur (`own`), ou celle d'un autre qui lui prendrait sa place sur le podium (`other`)
    const days = await db
      .prepare(`SELECT rowid AS id, day, score, created, name, claimed,
             EXISTS (SELECT 1 FROM daily_wait w WHERE w.key_hash = ?1 AND w.day = d.day AND w.score > d.score AND w.created > ?3) AS own,
             EXISTS (SELECT 1 FROM daily_wait w WHERE w.key_hash != ?1 AND w.day = d.day AND w.score >= d.score AND w.created > ?3) AS other
           FROM daily d WHERE key_hash = ?1 AND (claimed = 0 OR (?4 > 1 AND claimed = ?4)) AND day < ?2 AND COALESCE(verified, 1) = 1`)
      .bind(kh, last, now - DAY, token)
      .all();
    const rewards = [];
    // parties du joueur pas encore verifiees, sans autre partie ce jour-la
    const alone = await db
      .prepare(`SELECT DISTINCT day FROM daily_wait w WHERE key_hash = ?1 AND day < ?2 AND created > ?3 AND NOT EXISTS (SELECT 1 FROM daily d WHERE d.key_hash = ?1 AND d.day = w.day)`)
      .bind(kh, last, now - DAY)
      .all();
    const pending = alone.results.map((r) => r.day);
    for (const d of days.results) {
      const better = await rankOf(db, d.day, d).first();
      const rank = (better?.n || 0) + 1;
      if (d.claimed === 0) {
        if (d.own || (d.other && !better?.dup && rank <= PRIZES.length)) {
          pending.push(d.day);
          continue;
        }
        // deux demandes en meme temps ne paient qu'une fois
        const paid = await db.prepare(`UPDATE daily SET claimed = ?3 WHERE key_hash = ?1 AND day = ?2 AND claimed = 0 RETURNING day`).bind(kh, d.day, token).first();
        if (!paid) continue;
      }
      // meme pseudo mieux classe depuis un autre appareil : le podium est deja paye, participation seule
      // 1.3.3 : personnage du jour (animation des recompenses dans le jeu)
      const dd = await db.prepare(`SELECT character FROM daily_days WHERE day = ?1`).bind(d.day).first();
      rewards.push({ day: d.day, rank, rupees: better?.dup ? PARTICIPATION : reward(rank), character: dd?.character || null });
    }
    rewards.sort((a, b) => a.day - b.day);
    return json({ ok: true, rewards, pending });
  }
  return refuse("method", 405);
}
