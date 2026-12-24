// Sauvegarde en ligne par appareils lies (pas de compte) : la sauvegarde est le code d'export du
// profil (« ASTP1:... », le meme que l'onglet Sauvegarde), rangee sous un identifiant et une cle
// secrete gardes par le jeu. Un code de liaison a usage unique (10 min) donne l'identifiant et la cle
// a un autre appareil ; le code permanent (1.5.1 : cinq mots, worker/words.js) aussi, toujours le meme pour un joueur.
//
//   POST   /api/save                 corps {data, name, words} -> {id, key, rev, words}  cree la sauvegarde
//   GET    /api/save/<id>            X-Save-Key          -> {rev, data, words}
//   PUT    /api/save/<id>            X-Save-Key, {data, base, name, words} -> {rev, words}  remplace la version `base`
//                                    (409 {error: "conflict", rev, data} si un autre appareil a envoye
//                                    depuis : le jeu reunit les deux progressions et renvoie ; sans
//                                    `base`, jeux d'avant la 1.2 : le dernier envoi gagne)
//   DELETE /api/save/<id>            X-Save-Key          -> {ok}             efface la sauvegarde et ses codes
//   POST   /api/save/<id>/link       X-Save-Key          -> {code}           code de liaison (6 lettres)
//   POST   /api/save/link/<code>                         -> {id, key, rev, data, words}  code consomme
//   POST   /api/save/<id>/words      X-Save-Key, {name, words} -> {words}    code permanent (cree s'il n'y en a pas)
//   POST   /api/save/words           {words}             -> {id, key, rev, data, words}  sauvegarde de ce code permanent
//
// `name` : pseudo, range a cote du code permanent (table `codes`) : l'auteur du jeu y retrouve le code qu'un joueur a perdu
// (research/tools/codes.py). `words` envoye par le jeu : celui qu'il connait deja, redonne quand la sauvegarde en ligne est
// reactivee. Un jeu d'avant la 1.5.1 n'envoie ni l'un ni l'autre : pas de code permanent.
//
// Base existante : worker/migrations/0100_saves.sql. Aucune donnee personnelle : le profil du jeu
// (pseudo choisi, progression), l'empreinte SHA-256 de la cle, et l'empreinte salee de l'adresse IP
// de creation (limite de creations), effacee au bout de 30 jours. Le code permanent doit rendre la cle : elle est en clair
// dans `codes`.
import { newWords, readWords } from "./words.js";
import { through, bytesOf } from "./replays.js";

// memes lettres que les codes de salle (worker/room.js, crates/game/src/coop.rs)
export const LINK_CHARS = "ABCDEFGHJKLMNPQRSTUVWXYZ";
export const LINK_LEN = 6;
const LINK_TTL = 600;
const MAX_DATA = 256 * 1024;
// 1.5.1 : chaque profil a sa sauvegarde des sa creation (cinq par appareil), et une adresse sert parfois a plusieurs joueurs
const CREATES_PER_DAY = 20;
const ID_RE = /^[0-9a-f]{16}$/;
const KEY_RE = /^[0-9a-f]{32}$/;

function hex(bytes) {
  return [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
}

function random(n) {
  return crypto.getRandomValues(new Uint8Array(n));
}

export function linkCode() {
  // 240 = 10 x 24 : rejet des octets au-dela, pour des lettres equiprobables
  let code = "";
  while (code.length < LINK_LEN) {
    for (const b of random(LINK_LEN)) if (b < 240 && code.length < LINK_LEN) code += LINK_CHARS[b % 24];
  }
  return code;
}

async function sha(text) {
  return hex(new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text))));
}

/// Profil envoye : un code d'export du jeu, de taille raisonnable.
export function validData(d) {
  return typeof d === "string" && d.startsWith("ASTP") && d.length <= MAX_DATA && /^[\x21-\x7e]+$/.test(d);
}

function toCode(bytes) {
  let s = "";
  for (let k = 0; k < bytes.length; k += 8192) s += String.fromCharCode(...bytes.subarray(k, k + 8192));
  return `ASTP1:${btoa(s)}`;
}

/// Sauvegarde a ranger : 1.5.1, compressee (BLOB, gzip du profil sans son base64 : quatre a dix fois moins de place). Un code
/// qui ne se redonnerait pas a l'identique reste en texte, comme les sauvegardes d'avant.
export async function packData(d) {
  try {
    const bytes = Uint8Array.from(atob(d.slice(6)), (c) => c.charCodeAt(0));
    if (toCode(bytes) === d) return await through(bytes, new CompressionStream("gzip"));
  } catch {
    // base64 illisible : garde tel quel
  }
  return d;
}

export async function unpackData(v) {
  return typeof v === "string" ? v : toCode(await through(bytesOf(v), new DecompressionStream("gzip")));
}

async function body(request) {
  const text = await request.text();
  if (text.length > MAX_DATA + 1024) return null;
  try {
    const b = JSON.parse(text);
    return validData(b?.data) ? b : null;
  } catch {
    return null;
  }
}

/// Petit corps JSON (code permanent), null s'il ne se lit pas.
async function small(request) {
  const text = await request.text();
  if (text.length > 1024) return null;
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/// Ligne de la sauvegarde si la cle est la bonne.
async function owned(request, env, id) {
  const key = request.headers.get("X-Save-Key") || "";
  if (!ID_RE.test(id) || !KEY_RE.test(key)) return null;
  const row = await env.DB.prepare(`SELECT s.id, s.key_hash, s.rev, s.data, c.words, c.name FROM saves s LEFT JOIN codes c ON c.save = s.id WHERE s.id = ?1`).bind(id).first();
  return row && row.key_hash === (await sha(key)) ? { ...row, key, data: await unpackData(row.data) } : null;
}

/// Code permanent de la sauvegarde (`row` : id, key, et words, name si elle en a un), cree au besoin : celui que le jeu
/// connait deja (`b.words`) s'il est libre. Pseudo tenu a jour. undefined : jeu d'avant la 1.5.1.
async function wordsOf(db, row, b, now) {
  if (typeof b?.name !== "string") return row.words || undefined;
  const name = b.name.replace(/[^\x20-\x7e]/g, "").slice(0, 24);
  if (row.words) {
    if (row.name !== name) await db.prepare(`UPDATE codes SET name = ?2 WHERE save = ?1`).bind(row.id, name).run();
    return row.words;
  }
  for (let k = 0; k < 4; k++) {
    const words = (k === 0 && readWords(b.words)) || newWords();
    const made = await db
      .prepare(`INSERT OR IGNORE INTO codes (words, save, key, name, created) VALUES (?1, ?2, ?3, ?4, ?5) RETURNING words`)
      .bind(words, row.id, row.key, name, now)
      .first();
    if (made) return made.words;
    // deja pris, ou ecrit a l'instant par un autre appareil lie a cette sauvegarde
    const have = await db.prepare(`SELECT words FROM codes WHERE save = ?1`).bind(row.id).first();
    if (have) return have.words;
  }
  return undefined;
}

export async function save(request, env, url, { json, refuse, ipHash, limit }) {
  const db = env.DB;
  const now = Math.floor(Date.now() / 1000);
  const parts = url.pathname.split("/").slice(3); // ["", "api", "save", ...]
  const m = request.method;
  if (parts.length === 0 && m === "POST") {
    const b = await body(request);
    if (!b) return refuse("bad_request");
    const ip = await ipHash(request, env);
    const made = await db.prepare(`SELECT COUNT(*) AS n FROM saves WHERE ip = ?1 AND created > ?2`).bind(ip, now - 86400).first();
    if ((made?.n || 0) >= CREATES_PER_DAY) return refuse("rate_limited", 429);
    const id = hex(random(8));
    const key = hex(random(16));
    await db.batch([
      db.prepare(`INSERT INTO saves (id, key_hash, data, rev, ip, created, updated) VALUES (?1, ?2, ?3, 1, ?4, ?5, ?5)`).bind(id, await sha(key), await packData(b.data), ip, now),
      db.prepare(`UPDATE saves SET ip = '' WHERE ip != '' AND created < ?1`).bind(now - 30 * 86400),
    ]);
    return json({ ok: true, id, key, rev: 1, words: await wordsOf(db, { id, key }, b, now) });
  }
  if (parts.length === 1 && parts[0] === "words" && m === "POST") {
    const words = readWords((await small(request))?.words);
    if (!words) return refuse("bad_code");
    // memes limites que les codes de liaison
    if (!(await limit(request, env, db, now))) return refuse("rate_limited", 429);
    const row = await db.prepare(`SELECT s.id, s.rev, s.data, c.key FROM codes c JOIN saves s ON s.id = c.save WHERE c.words = ?1`).bind(words).first();
    if (!row) return refuse("bad_code", 404);
    return json({ ok: true, id: row.id, key: row.key, rev: row.rev, data: await unpackData(row.data), words });
  }
  if (parts.length === 2 && parts[0] === "link" && m === "POST") {
    const code = parts[1].toUpperCase();
    if (!new RegExp(`^[${LINK_CHARS}]{${LINK_LEN}}$`).test(code)) return refuse("bad_code");
    // essais limites par adresse (comme les envois de scores) : sinon les codes se devinent en masse
    if (!(await limit(request, env, db, now))) return refuse("rate_limited", 429);
    // un code ne sert qu'une fois : efface en le lisant
    const link = await db.prepare(`DELETE FROM links WHERE code = ?1 RETURNING id, key, expires`).bind(code).first();
    if (!link || link.expires < now) return refuse("bad_code", 404);
    const row = await db.prepare(`SELECT s.rev, s.data, c.words FROM saves s LEFT JOIN codes c ON c.save = s.id WHERE s.id = ?1`).bind(link.id).first();
    if (!row) return refuse("bad_code", 404);
    return json({ ok: true, id: link.id, key: link.key, rev: row.rev, data: await unpackData(row.data), words: row.words || undefined });
  }
  const row = await owned(request, env, parts[0] || "");
  if (!row) return refuse("not_found", 404);
  if (parts.length === 1 && m === "GET") return json({ ok: true, rev: row.rev, data: row.data, words: row.words || undefined });
  if (parts.length === 1 && m === "PUT") {
    const b = await body(request);
    if (!b) return refuse("bad_request");
    // version de depart verifiee dans la meme requete : deux envois croises ne s'ecrasent pas
    const base = Number.isSafeInteger(b.base) && b.base > 0 ? b.base : null;
    const r = await db
      .prepare(`UPDATE saves SET data = ?2, rev = rev + 1, updated = ?3 WHERE id = ?1 AND (?4 IS NULL OR rev = ?4) RETURNING rev`)
      .bind(row.id, await packData(b.data), now, base)
      .first();
    if (r) return json({ ok: true, rev: r.rev, words: await wordsOf(db, row, b, now) });
    const cur = await db.prepare(`SELECT rev, data FROM saves WHERE id = ?1`).bind(row.id).first();
    if (!cur) return refuse("not_found", 404);
    return json({ ok: false, error: "conflict", rev: cur.rev, data: await unpackData(cur.data) }, 409);
  }
  if (parts.length === 1 && m === "DELETE") {
    await db.batch([
      db.prepare(`DELETE FROM links WHERE id = ?1`).bind(row.id),
      db.prepare(`DELETE FROM codes WHERE save = ?1`).bind(row.id),
      db.prepare(`DELETE FROM saves WHERE id = ?1`).bind(row.id),
    ]);
    return json({ ok: true });
  }
  if (parts.length === 2 && parts[1] === "words" && m === "POST") {
    const words = await wordsOf(db, row, await small(request), now);
    return words ? json({ ok: true, words }) : refuse("bad_request");
  }
  if (parts.length === 2 && parts[1] === "link" && m === "POST") {
    // la cle reste au plus 10 minutes en clair dans `links`, le temps que l'autre appareil la recupere
    const code = linkCode();
    await db.batch([
      db.prepare(`DELETE FROM links WHERE expires < ?1 OR id = ?2`).bind(now, row.id),
      db.prepare(`INSERT INTO links (code, id, key, expires) VALUES (?1, ?2, ?3, ?4)`).bind(code, row.id, row.key, now + LINK_TTL),
    ]);
    return json({ ok: true, code });
  }
  return refuse("method", 405);
}
