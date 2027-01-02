// Master Quest : des stages tires au sort a la suite, une seule vie. Classement : le plus de stages gagnes, puis celui qui a tenu
// le plus longtemps. Une place par joueur : sa meilleure quete.
//
//   GET  /api/quest[?me=<pseudo>][&top=500]  -> top 100 (500 pour le site)
//   POST /api/quest  (JSON)                  -> quete finie ; rang, record du monde, rubis du record
//
// Une quete dure des heures : elle est controlee par vraisemblance (durees, ennemis, stages tires), et arrive avec le replay de sa
// derniere partie, la plus dure, ou le heros meurt. Cachee (verified = 0) jusqu'a ce que le verificateur l'ait rejouee (verify.js).
import { pack } from "./replays.js";
import { hex, sha, ownName, saveTitle } from "./daily.js";

/// Premier stage de chaque quete (crates/game/src/quest.rs `FIRST`) ; il a aussi son
/// classement a lui (index.js), et se joue en coop.
export const FIRST = "inside_deku";
/// Les suivants. Le Boss Rush n'en fait pas partie (`stages`).
const pool = (env) => (env.STAGES || "").split(",").map((s) => s.trim()).filter((s) => s && s !== "boss_rush" && s !== FIRST);

const MAX_WINS = 500;
/// Duree d'un stage au plus (s), boss final compris : sa vie grandit de partie en partie.
const MAX_STAGE = 3600;
const MAX_KILL_RATE = 60;

/// Quete vraisemblable ? Code d'erreur, ou null.
export function questCheck(s, env) {
  const int = (v, a, b) => Number.isInteger(v) && v >= a && v <= b;
  const known = pool(env);
  if (!int(s.wins, 1, MAX_WINS) || !int(s.kills, 0, 1e9) || !int(s.level, 1, 1e5)) return "bad_request";
  if (typeof s.time !== "number" || !Number.isFinite(s.time)) return "bad_request";
  // graine : la quete se reconnait si elle est renvoyee (trop grande pour un nombre de JavaScript)
  if (typeof s.seed !== "string" || !/^\d{1,20}$/.test(s.seed)) return "bad_request";
  if (!Array.isArray(s.stages) || s.stages.length !== s.wins) return "bad_request";
  const all = [...s.stages, ...(s.fell === undefined ? [] : [s.fell])];
  const drawn = all.slice(1);
  if (all[0] !== FIRST || !drawn.every((m) => typeof m === "string" && known.includes(m))) return "bad_request";
  // les stages passent tous avant qu'un seul revienne, jamais deux fois de suite ; le tour a pu commencer dans la quete d'avant
  const n = known.length;
  const rounds = (off) => {
    for (let k = off - n; k < drawn.length; k += n) {
      const round = drawn.slice(Math.max(k, 0), k + n);
      if (new Set(round).size !== round.length) return false;
    }
    return true;
  };
  if (drawn.some((m, k) => m === drawn[k - 1]) || !known.some((_, k) => rounds(k + 1))) return "implausible";
  // chaque stage gagne a dure au moins jusqu'a son boss final
  const least = Number(env.FINAL_AT) || 300;
  if (s.time < s.wins * least || s.time > (s.wins + 1) * MAX_STAGE) return "implausible";
  if (s.kills > s.time * MAX_KILL_RATE || s.level > 5 + s.time / 2) return "implausible";
  return null;
}

/// Replay de la derniere partie : celle de la mort ; jeu ferme deux fois pendant un stage : celle du dernier stage gagne. Rend le
/// texte garde, ou null.
export function questReplay(s) {
  if (typeof s.replay !== "string" || s.replay.length > REPLAY_MAX) return null;
  try {
    const v = JSON.parse(s.replay);
    const game = v.mods?.quest?.game;
    const map = game === s.wins + 1 ? s.fell : game === s.wins ? s.stages[s.wins - 1] : undefined;
    const ok = Number.isInteger(v.format) && typeof v.input_z === "string" && Array.isArray(v.acts) && !v.god && !v.give?.length && !v.coop;
    return ok && map !== undefined && v.map === map && v.character === s.character && v.version === s.version ? s.replay : null;
  } catch {
    return null;
  }
}

const REPLAY_MAX = 1000000;

const boardKey = (top) => new Request(`https://cache.local/quest/v2?top=${top}`);
export const forgetQuest = () => Promise.all([100, 500].map((n) => caches.default.delete(boardKey(n))));

const ORDER = "wins DESC, time DESC, created ASC, id ASC";

/// Place de la ligne `r` : 1 + les joueurs devant elle.
async function rankOf(db, r) {
  const n = await db
    .prepare(
      `SELECT COUNT(DISTINCT lower(name)) AS n FROM quests WHERE verified = 1 AND lower(name) != lower(?5) AND
         (wins > ?1 OR (wins = ?1 AND (time > ?2 OR (time = ?2 AND (created < ?3 OR (created = ?3 AND id < ?4))))))`
    )
    .bind(r.wins, r.time, r.created, r.id, r.name)
    .first();
  return (n?.n || 0) + 1;
}

export async function quest(request, env, url, { json, refuse, limit, buildOf, readBuild, meOf, withMe, runnerCheck, prizes }) {
  const db = env.DB;
  const entry = (r) => ({
    name: r.name, title: r.title || 0, character: r.character, wins: r.wins, time: r.time, kills: r.kills, level: r.level,
    stages: r.stages.split(","), fell: r.fell ?? undefined, build: readBuild(r.build) ?? undefined,
    version: r.version, replay: r.replay ?? undefined,
  });
  if (request.method === "GET") {
    const top = url.searchParams.get("top") === "500" ? 500 : 100;
    const me = meOf(url);
    const look = async () => {
      const r = await db
        .prepare(`SELECT q.*, COALESCE(t.title, 0) AS title FROM quests q LEFT JOIN titles t ON t.name = lower(q.name) WHERE lower(q.name) = ?1 AND q.verified = 1 ORDER BY ${ORDER} LIMIT 1`)
        .bind(me)
        .first();
      return r && { rank: await rankOf(db, r), ...entry(r) };
    };
    const hit = await caches.default.match(boardKey(top));
    if (hit) return withMe(hit, "runs", me, look);
    const rows = await db
      .prepare(
        `SELECT x.*, COALESCE(t.title, 0) AS title FROM (
           SELECT *, ROW_NUMBER() OVER (PARTITION BY lower(name) ORDER BY ${ORDER}) AS rn FROM quests WHERE verified = 1
         ) x LEFT JOIN titles t ON t.name = lower(x.name) WHERE x.rn = 1 ORDER BY ${ORDER} LIMIT ?1`
      )
      .bind(top)
      .all();
    const res = json({ ok: true, runs: rows.results.map((r, i) => ({ rank: i + 1, ...entry(r) })) }, 200, { "Cache-Control": "public, max-age=60" });
    await caches.default.put(boardKey(top), res.clone());
    return withMe(res, "runs", me, look);
  }
  if (request.method !== "POST") return refuse("method", 405);
  if (!(request.headers.get("Content-Type") || "").startsWith("application/json")) return refuse("bad_request", 415);
  const text = await request.text();
  if (text.length > 32768 + REPLAY_MAX) return refuse("bad_request", 413);
  let s;
  try {
    s = JSON.parse(text);
  } catch {
    return refuse("bad_request");
  }
  const err = runnerCheck(s, env) || questCheck(s, env);
  if (err) return refuse(err, err === "old_version" ? 409 : 400);
  const build = buildOf(s.build);
  const rep = questReplay(s);
  if (build === null || rep === null) return refuse("bad_request");
  const now = Math.floor(Date.now() / 1000);
  if (!(await limit(request, env, db, now))) return refuse("rate_limited", 429);
  const key = s.key || hex(crypto.getRandomValues(new Uint8Array(16)));
  const kh = await sha(key);
  const name = s.name.trim();
  if (!(await ownName(db, name, kh))) return refuse("name_taken", 409);
  const own = (await db.prepare(`SELECT * FROM quests WHERE key_hash = ?1 ORDER BY ${ORDER}`).bind(kh).all()).results;
  const reply = async (r, record, prize) => json({ ok: true, rank: await rankOf(db, r), record, prize: prize || undefined, key: s.key ? undefined : key });
  // la meme quete renvoyee (reponse perdue) : la meme reponse, rien n'est paye en plus
  const same = own.find((o) => o.seed === s.seed);
  if (same) return reply(same, !!same.record, same.prize);
  if (s.title !== undefined) await saveTitle(db, name, s.title).run();
  const better = (a, b) => a.wins > b.wins || (a.wins === b.wins && a.time > b.time);
  if (own.length && !better(s, own[0])) return reply(own[0], false, 0);
  // record du monde : les memes rubis que pour un stage, rien pour ameliorer le sien
  // (parties verifiees, et les siennes : une quete en attente d'un autre ne prive personne de sa scene)
  const best = await db.prepare(`SELECT wins, time, key_hash, name FROM quests WHERE verified = 1 OR key_hash = ?1 ORDER BY ${ORDER} LIMIT 1`).bind(kh).first();
  const record = !best || better(s, best);
  const mine = best && (best.key_hash === kh || best.name.toLowerCase() === name.toLowerCase());
  const prize = !record || mine ? 0 : best ? prizes.record : prizes.first;
  const rid = hex(crypto.getRandomValues(new Uint8Array(8)));
  await db.prepare(`INSERT INTO replays (id, data, created) VALUES (?1, ?2, ?3)`).bind(rid, await pack(rep), now).run();
  const row = await db
    .prepare(
      `INSERT INTO quests (key_hash, seed, name, character, wins, time, kills, level, stages, fell, build, version, created, record, prize, replay, verified)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, 0)
       ON CONFLICT (key_hash, verified) DO UPDATE SET seed = excluded.seed, name = excluded.name, character = excluded.character, wins = excluded.wins,
         time = excluded.time, kills = excluded.kills, level = excluded.level, stages = excluded.stages, fell = excluded.fell,
         build = excluded.build, version = excluded.version, created = excluded.created, record = excluded.record, prize = excluded.prize, replay = excluded.replay
       RETURNING *`
    )
    .bind(kh, s.seed, name, s.character, s.wins, s.time, s.kills, s.level, s.stages.join(","), s.fell ?? null, build || null, s.version, now, record ? 1 : 0, prize, rid)
    .first();
  return reply(row, record, prize);
}

/// Quetes en attente, avec leur replay (verify.js).
export async function pendingQuests(db, version, n) {
  const { results } = await db
    .prepare(`SELECT q.*, r.data FROM quests q JOIN replays r ON r.id = q.replay WHERE q.verified = 0 AND q.version = ?1 ORDER BY ${ORDER} LIMIT ?2`)
    .bind(version, n)
    .all();
  const quest = (r) => ({ seed: r.seed, character: r.character, wins: r.wins, time: r.time, kills: r.kills, level: r.level, stages: r.stages.split(","), fell: r.fell, build: r.build ? JSON.parse(r.build) : null });
  return results.map((r) => ({ table: "quests", id: r.id, score: r.wins, quest: quest(r), data: r.data }));
}

/// Resultat du verificateur pour la quete `seed` de la ligne `id` (la ligne a pu recevoir une meilleure quete pendant la
/// verification, qui reste a verifier) : elle entre au classement, ou part dans `rejected`. Faux : elle n'est plus la.
export async function settleQuest(db, id, seed, ok, got) {
  const row = await db.prepare(`SELECT * FROM quests WHERE id = ?1 AND seed = ?2 AND verified = 0`).bind(id, seed).first();
  if (!row) return false;
  if (ok) {
    await db.batch([
      db.prepare(`DELETE FROM quests WHERE key_hash = ?1 AND verified = 1`).bind(row.key_hash),
      db.prepare(`UPDATE quests SET verified = 1 WHERE id = ?1 AND seed = ?2`).bind(id, seed),
    ]);
  } else {
    await db.batch([
      db.prepare(`INSERT INTO rejected (tbl, row, got, created) VALUES ('quests', ?1, ?2, ?3)`).bind(JSON.stringify(row), got, Math.floor(Date.now() / 1000)),
      db.prepare(`DELETE FROM quests WHERE id = ?1 AND seed = ?2`).bind(id, seed),
    ]);
  }
  await forgetQuest();
  return true;
}

/// Profil renomme, cles d'autres appareils reunies : la meilleure quete de ses cles reste (verifiee, et en attente), sous son nom.
export function renameQuest(db, kh, name, olds) {
  const all = [kh, ...olds];
  const marks = all.map((_, i) => `?${i + 1}`).join(", ");
  return [
    ...[0, 1].map((v) =>
      db.prepare(`DELETE FROM quests WHERE key_hash IN (${marks}) AND verified = ${v} AND id != (SELECT id FROM quests WHERE key_hash IN (${marks}) AND verified = ${v} ORDER BY ${ORDER} LIMIT 1)`).bind(...all)
    ),
    db.prepare(`UPDATE quests SET key_hash = ?1, name = ?${all.length + 1} WHERE key_hash IN (${marks})`).bind(...all, name),
  ];
}

