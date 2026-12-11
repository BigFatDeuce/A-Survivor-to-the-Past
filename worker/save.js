// Sauvegarde en ligne par appareils lies (pas de compte) : la sauvegarde est le code d'export du
// profil (« ASTP1:... », le meme que l'onglet Sauvegarde), rangee sous un identifiant et une cle
// secrete gardes par le jeu. Un code de liaison a usage unique (10 min) donne l'identifiant et la cle
// a un autre appareil.
//
//   POST   /api/save                 corps {data}        -> {id, key, rev}   cree la sauvegarde
//   GET    /api/save/<id>            X-Save-Key          -> {rev, data}
//   PUT    /api/save/<id>            X-Save-Key, {data, base} -> {rev}       remplace la version `base`
//                                    (409 {error: "conflict", rev, data} si un autre appareil a envoye
//                                    depuis : le jeu reunit les deux progressions et renvoie ; sans
//                                    `base`, jeux d'avant la 1.2 : le dernier envoi gagne)
//   DELETE /api/save/<id>            X-Save-Key          -> {ok}             efface la sauvegarde et ses codes
//   POST   /api/save/<id>/link       X-Save-Key          -> {code}           code de liaison (6 lettres)
//   POST   /api/save/link/<code>                         -> {id, key, rev, data}  code consomme
//
// Base existante : worker/migrations/0100_saves.sql. Aucune donnee personnelle : le profil du jeu
// (pseudo choisi, progression), l'empreinte SHA-256 de la cle, et l'empreinte salee de l'adresse IP
// de creation (limite de creations), effacee au bout de 30 jours.

// memes lettres que les codes de salle (worker/room.js, crates/game/src/coop.rs)
export const LINK_CHARS = "ABCDEFGHJKLMNPQRSTUVWXYZ";
export const LINK_LEN = 6;
const LINK_TTL = 600;
const MAX_DATA = 256 * 1024;
const CREATES_PER_DAY = 5;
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

/// Ligne de la sauvegarde si la cle est la bonne.
async function owned(request, env, id) {
  const key = request.headers.get("X-Save-Key") || "";
  if (!ID_RE.test(id) || !KEY_RE.test(key)) return null;
  const row = await env.DB.prepare(`SELECT id, key_hash, rev, data FROM saves WHERE id = ?1`).bind(id).first();
  return row && row.key_hash === (await sha(key)) ? { ...row, key } : null;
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
      db.prepare(`INSERT INTO saves (id, key_hash, data, rev, ip, created, updated) VALUES (?1, ?2, ?3, 1, ?4, ?5, ?5)`).bind(id, await sha(key), b.data, ip, now),
      db.prepare(`UPDATE saves SET ip = '' WHERE ip != '' AND created < ?1`).bind(now - 30 * 86400),
    ]);
    return json({ ok: true, id, key, rev: 1 });
  }
  if (parts.length === 2 && parts[0] === "link" && m === "POST") {
    const code = parts[1].toUpperCase();
    if (!new RegExp(`^[${LINK_CHARS}]{${LINK_LEN}}$`).test(code)) return refuse("bad_code");
    // essais limites par adresse (comme les envois de scores) : sinon les codes se devinent en masse
    if (!(await limit(request, env, db, now))) return refuse("rate_limited", 429);
    // un code ne sert qu'une fois : efface en le lisant
    const link = await db.prepare(`DELETE FROM links WHERE code = ?1 RETURNING id, key, expires`).bind(code).first();
    if (!link || link.expires < now) return refuse("bad_code", 404);
    const row = await db.prepare(`SELECT rev, data FROM saves WHERE id = ?1`).bind(link.id).first();
    if (!row) return refuse("bad_code", 404);
    return json({ ok: true, id: link.id, key: link.key, rev: row.rev, data: row.data });
  }
  const row = await owned(request, env, parts[0] || "");
  if (!row) return refuse("not_found", 404);
  if (parts.length === 1 && m === "GET") return json({ ok: true, rev: row.rev, data: row.data });
  if (parts.length === 1 && m === "PUT") {
    const b = await body(request);
    if (!b) return refuse("bad_request");
    // version de depart verifiee dans la meme requete : deux envois croises ne s'ecrasent pas
    const base = Number.isSafeInteger(b.base) && b.base > 0 ? b.base : null;
    const r = await db
      .prepare(`UPDATE saves SET data = ?2, rev = rev + 1, updated = ?3 WHERE id = ?1 AND (?4 IS NULL OR rev = ?4) RETURNING rev`)
      .bind(row.id, b.data, now, base)
      .first();
    if (r) return json({ ok: true, rev: r.rev });
    const cur = await db.prepare(`SELECT rev, data FROM saves WHERE id = ?1`).bind(row.id).first();
    if (!cur) return refuse("not_found", 404);
    return json({ ok: false, error: "conflict", rev: cur.rev, data: cur.data }, 409);
  }
  if (parts.length === 1 && m === "DELETE") {
    await db.batch([db.prepare(`DELETE FROM links WHERE id = ?1`).bind(row.id), db.prepare(`DELETE FROM saves WHERE id = ?1`).bind(row.id)]);
    return json({ ok: true });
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
