// Master Quest : des stages tires au sort a la suite, une seule vie. Classement : le plus de stages gagnes, puis celui qui a tenu
// le plus longtemps. Une ligne par joueur : sa meilleure quete.
//
//   GET  /api/quest[?me=<pseudo>][&top=500]  -> top 100 (500 pour le site)
//   POST /api/quest  (JSON)                  -> quete finie ; rang, record du monde, rubis du record
//
// Une quete dure des heures et n'a pas de replay : elle n'est controlee que par vraisemblance (durees, ennemis, stages tires).
import { hex, sha, ownName, saveTitle } from "./daily.js";

/// Le Boss Rush n'en fait pas partie (crates/game/src/quest.rs `stages`).
const pool = (env) => (env.STAGES || "").split(",").map((s) => s.trim()).filter((s) => s && s !== "boss_rush");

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
  if (!all.every((m) => typeof m === "string" && known.includes(m))) return "bad_request";
  // les stages passent tous avant qu'un seul revienne
  for (let k = 0; k < all.length; k += known.length) {
    const round = all.slice(k, k + known.length);
    if (new Set(round).size !== round.length) return "implausible";
  }
  // chaque stage gagne a dure au moins jusqu'a son boss final
  const least = Number(env.FINAL_AT) || 300;
  if (s.time < s.wins * least || s.time > (s.wins + 1) * MAX_STAGE) return "implausible";
  if (s.kills > s.time * MAX_KILL_RATE || s.level > 5 + s.time / 2) return "implausible";
  return null;
}

const boardKey = (top) => new Request(`https://cache.local/quest/v1?top=${top}`);
export const forgetQuest = () => Promise.all([100, 500].map((n) => caches.default.delete(boardKey(n))));

const ORDER = "wins DESC, time DESC, created ASC, id ASC";

/// Place de la ligne `r` : 1 + les joueurs devant elle.
async function rankOf(db, r) {
  const n = await db
    .prepare(
      `SELECT COUNT(DISTINCT lower(name)) AS n FROM quests WHERE lower(name) != lower(?5) AND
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
  });
  if (request.method === "GET") {
    const top = url.searchParams.get("top") === "500" ? 500 : 100;
    const me = meOf(url);
    const look = async () => {
      const r = await db
        .prepare(`SELECT q.*, COALESCE(t.title, 0) AS title FROM quests q LEFT JOIN titles t ON t.name = lower(q.name) WHERE lower(q.name) = ?1 ORDER BY ${ORDER} LIMIT 1`)
        .bind(me)
        .first();
      return r && { rank: await rankOf(db, r), ...entry(r) };
    };
    const hit = await caches.default.match(boardKey(top));
    if (hit) return withMe(hit, "runs", me, look);
    const rows = await db
      .prepare(
        `SELECT x.*, COALESCE(t.title, 0) AS title FROM (
           SELECT *, ROW_NUMBER() OVER (PARTITION BY lower(name) ORDER BY ${ORDER}) AS rn FROM quests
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
  if (text.length > 32768) return refuse("bad_request", 413);
  let s;
  try {
    s = JSON.parse(text);
  } catch {
    return refuse("bad_request");
  }
  const err = runnerCheck(s, env) || questCheck(s, env);
  if (err) return refuse(err, err === "old_version" ? 409 : 400);
  const build = buildOf(s.build);
  if (build === null) return refuse("bad_request");
  const now = Math.floor(Date.now() / 1000);
  if (!(await limit(request, env, db, now))) return refuse("rate_limited", 429);
  const key = s.key || hex(crypto.getRandomValues(new Uint8Array(16)));
  const kh = await sha(key);
  const name = s.name.trim();
  if (!(await ownName(db, name, kh))) return refuse("name_taken", 409);
  const own = await db.prepare(`SELECT * FROM quests WHERE key_hash = ?1`).bind(kh).first();
  const reply = async (r, record, prize) => json({ ok: true, rank: await rankOf(db, r), record, prize: prize || undefined, key: s.key ? undefined : key });
  // la meme quete renvoyee (reponse perdue) : la meme reponse, rien n'est paye en plus
  if (own?.seed === s.seed) return reply(own, !!own.record, own.prize);
  if (s.title !== undefined) await saveTitle(db, name, s.title).run();
  const better = (a, b) => a.wins > b.wins || (a.wins === b.wins && a.time > b.time);
  if (own && !better(s, own)) return reply(own, false, 0);
  // record du monde : les memes rubis que pour un stage, rien pour ameliorer le sien
  const best = await db.prepare(`SELECT wins, time, key_hash, name FROM quests ORDER BY ${ORDER} LIMIT 1`).first();
  const record = !best || better(s, best);
  const mine = best && (best.key_hash === kh || best.name.toLowerCase() === name.toLowerCase());
  const prize = !record || mine ? 0 : best ? prizes.record : prizes.first;
  const row = await db
    .prepare(
      `INSERT INTO quests (key_hash, seed, name, character, wins, time, kills, level, stages, fell, build, version, created, record, prize)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
       ON CONFLICT (key_hash) DO UPDATE SET seed = excluded.seed, name = excluded.name, character = excluded.character, wins = excluded.wins,
         time = excluded.time, kills = excluded.kills, level = excluded.level, stages = excluded.stages, fell = excluded.fell,
         build = excluded.build, version = excluded.version, created = excluded.created, record = excluded.record, prize = excluded.prize
       RETURNING *`
    )
    .bind(kh, s.seed, name, s.character, s.wins, s.time, s.kills, s.level, s.stages.join(","), s.fell ?? null, build || null, s.version, now, record ? 1 : 0, prize)
    .first();
  await forgetQuest();
  return reply(row, record, prize);
}

/// Profil renomme, cles d'autres appareils reunies : la meilleure quete de ses cles reste, sous son nom.
export function renameQuest(db, kh, name, olds) {
  const all = [kh, ...olds];
  const marks = all.map((_, i) => `?${i + 1}`).join(", ");
  return [
    db.prepare(`DELETE FROM quests WHERE key_hash IN (${marks}) AND id != (SELECT id FROM quests WHERE key_hash IN (${marks}) ORDER BY ${ORDER} LIMIT 1)`).bind(...all),
    db.prepare(`UPDATE quests SET key_hash = ?1, name = ?${all.length + 1} WHERE key_hash IN (${marks})`).bind(...all, name),
  ];
}

