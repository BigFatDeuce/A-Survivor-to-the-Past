// 1.4.1 : verification des scores par leur replay (verificateur : .github/workflows/verify.yml).
//
//   GET  /api/verify/pending?version=<v>&n=<1-50>  -> parties de cette version pas encore verifiees, avec replay
//   POST /api/verify  {table, id, ok, got, score?}  -> resultat : ok (1) ou non (0), score retrouve, score de la partie rejouee
//   GET  /api/verify/stats                          -> taille de la base (alerte de .github/workflows/verify.yml)
//   POST /api/verify/pack                           -> compresse quelques replays gardes en texte (research/tools/pack_replays.py)
//
// Les deux demandent l'en-tete `Authorization: Bearer <VERIFY_KEY>` (secret du worker et de GitHub).
// Une partie arrive en attente (verified = 0), cachee des classements jusqu'a sa verification.
// Une partie refusee quitte son classement : sa ligne entiere est gardee dans `rejected` (restaurable a la main).
// Les replays 1.4.1 gardent difficulte et Sceaux : le jeu rejoue la partie sans autre information.

import { pack, unpack } from "./replays.js";
import { dropBoard, keepBest } from "./index.js";
import { confirmDaily } from "./daily.js";
import { pendingQuests, settleQuest } from "./quest.js";

// daily : parties envoyees avant la 1.4.5, en attente dans le classement meme
const TABLES = { scores: "id", daily_wait: "id", daily: "rowid" };

/// Le cron de GitHub ne part pas toujours (aucun passage le 2026-12-20) : toutes les 15 min, le cron du worker
/// lance verify.yml s'il reste des parties en attente. Secret GH_DISPATCH_TOKEN : jeton GitHub a grain fin, ce
/// depot seulement, droit Actions en ecriture (sans lui, rien n'est lance). Renvoie le statut HTTP, ou null.
export async function dispatchVerify(env, f = fetch) {
  if (!env.GH_DISPATCH_TOKEN) return null;
  const db = env.DB;
  // 1.4.5 : verify.yml ne rejoue que la derniere version ; une partie en attente d'avant le relancait sans fin
  const has = (table) => db.prepare(`SELECT 1 FROM ${table} WHERE verified = 0 AND (?1 IS NULL OR version = ?1) LIMIT 1`).bind(env.LATEST ?? null).first();
  const waiting = (await has("scores")) || (await has("daily_wait")) || (await has("daily")) || (await has("quests"));
  if (!waiting) return null;
  const res = await f("https://api.github.com/repos/BigFatDeuce/A-Survivor-to-the-Past/actions/workflows/verify.yml/dispatches", {
    method: "POST",
    headers: { Authorization: `Bearer ${env.GH_DISPATCH_TOKEN}`, Accept: "application/vnd.github+json", "User-Agent": "astp-worker", "X-GitHub-Api-Version": "2022-11-28" },
    body: JSON.stringify({ ref: "main" }),
  });
  if (res.status !== 204) console.error(`verify.yml : lancement refuse (${res.status})`);
  return res.status;
}

/// Taille de la base en octets (D1 la donne avec chaque requete ; null hors de D1).
export async function dbSize(db) {
  const r = await db.prepare(`SELECT 1`).run();
  return r?.meta?.size_after ?? null;
}

/// Compare en temps constant (le secret ne fuit pas par la duree de la comparaison).
function same(a, b) {
  if (typeof a !== "string" || typeof b !== "string" || a.length !== b.length) return false;
  let d = 0;
  for (let i = 0; i < a.length; i++) d |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return d === 0;
}

export function authorized(request, env) {
  const h = request.headers.get("Authorization") || "";
  return !!env.VERIFY_KEY && same(h, `Bearer ${env.VERIFY_KEY}`);
}

export async function verify(request, env, url, { json, refuse }) {
  if (!authorized(request, env)) return refuse("unauthorized", 401);
  const db = env.DB;
  if (url.pathname === "/api/verify/pending" && request.method === "GET") {
    const version = url.searchParams.get("version") || "";
    if (!/^\d+\.\d+\.\d+$/.test(version)) return refuse("bad_request");
    const n = Math.min(50, Math.max(1, parseInt(url.searchParams.get("n") || "20", 10) || 20));
    const rows = [];
    for (const [table, key] of Object.entries(TABLES)) {
      const { results } = await db
        .prepare(
          `SELECT '${table}' AS tbl, x.${key} AS id, x.score, x.parts, ${table === "scores" ? "x.difficulty, x.seals" : "NULL AS difficulty, NULL AS seals"}, r.data FROM ${table} x JOIN replays r ON r.id = x.replay
             WHERE COALESCE(x.verified, 0) = 0 AND x.version = ?1 ORDER BY x.score DESC LIMIT ?2`
        )
        .bind(version, n)
        .all();
      for (const r of results) rows.push({ table: r.tbl, id: r.id, score: r.score, parts: r.parts, difficulty: r.difficulty, seals: r.seals, replay: await unpack(r.data) });
    }
    // Master Quest d'abord : peu nombreuses, elles ne doivent pas attendre derriere les autres
    const quests = await pendingQuests(db, version, n);
    for (const q of quests) [q.replay, q.data] = [await unpack(q.data), undefined];
    return json({ ok: true, runs: [...quests, ...rows].slice(0, n) });
  }
  if (url.pathname === "/api/verify/pack" && request.method === "POST") {
    // peu a la fois : 10 ms de calcul par requete sur l'offre gratuite
    const { results } = await db.prepare(`SELECT id, data FROM replays WHERE typeof(data) = 'text' LIMIT 4`).all();
    for (const r of results) await db.prepare(`UPDATE replays SET data = ?1 WHERE id = ?2`).bind(await pack(r.data), r.id).run();
    const left = await db.prepare(`SELECT COUNT(*) AS n FROM replays WHERE typeof(data) = 'text'`).first();
    return json({ ok: true, packed: results.length, left: left?.n ?? 0 });
  }
  if (url.pathname === "/api/verify/stats" && request.method === "GET") {
    const n = await db.prepare(`SELECT COUNT(*) AS n FROM replays`).first();
    return json({ ok: true, bytes: await dbSize(db), replays: n?.n ?? 0 });
  }
  if (url.pathname === "/api/verify" && request.method === "POST") {
    let b;
    try {
      b = await request.json();
    } catch {
      return refuse("bad_request");
    }
    if (b?.table === "quests") {
      if (!Number.isInteger(b.id) || typeof b.ok !== "boolean" || typeof b.seed !== "string") return refuse("bad_request");
      const found = await settleQuest(db, b.id, b.seed, b.ok, Number.isInteger(b.got) ? b.got : null);
      return found ? json({ ok: true, removed: b.ok ? undefined : true }) : refuse("not_found", 404);
    }
    const key = TABLES[b?.table];
    if (!key || !Number.isInteger(b.id) || typeof b.ok !== "boolean" || !(b.got === null || Number.isInteger(b.got))) return refuse("bad_request");
    if (b.score !== undefined && !Number.isInteger(b.score)) return refuse("bad_request");
    // defi du jour : la ligne a pu recevoir une meilleure partie pendant la verification, qui reste a verifier
    const mine = `${key} = ?1 AND (?2 IS NULL OR score = ?2)`;
    const args = [b.id, b.score ?? null];
    if (b.ok && b.table === "daily_wait") {
      const w = await db.prepare(`SELECT id, day, key_hash, score FROM daily_wait WHERE ${mine}`).bind(...args).first();
      if (w) await confirmDaily(db, w);
      return json({ ok: true });
    }
    if (b.ok) {
      // classement : record du monde si elle depasse les parties deja montrees (pas celles encore en attente)
      const rec = b.table === "scores"
        ? `, record = score > COALESCE((SELECT MAX(o.score) FROM scores o WHERE o.map = scores.map AND o.players = scores.players
             AND COALESCE(o.verified, 1) = 1 AND o.id != scores.id), -1)`
        : "";
      const row = await db.prepare(`UPDATE ${b.table} SET verified = 1${rec} WHERE ${mine} RETURNING ${b.table === "scores" ? "map, name, players" : "day"}`).bind(...args).first();
      if (row?.map) await keepBest(db, row.map, row.name, row.players).run();
      // cache de ce centre de donnees seulement ; ailleurs, la partie apparait a la fin du cache (1 min)
      if (row?.map) await dropBoard(row.map, row.players);
      return json({ ok: true });
    }
    const row = await db.prepare(`SELECT * FROM ${b.table} WHERE ${mine}`).bind(...args).first();
    if (!row) return refuse("not_found", 404);
    await db.batch([
      db.prepare(`INSERT INTO rejected (tbl, row, got, created) VALUES (?1, ?2, ?3, ?4)`).bind(b.table, JSON.stringify(row), b.got, Math.floor(Date.now() / 1000)),
      db.prepare(`DELETE FROM ${b.table} WHERE ${mine}`).bind(...args),
    ]);
    return json({ ok: true, removed: true });
  }
  return refuse("not_found", 404);
}
