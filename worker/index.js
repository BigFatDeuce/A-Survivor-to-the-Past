// Classement en ligne d'A Survivor to the Past (Cloudflare Worker + base D1).
//
//   GET  /api/scores?map=<stage>&players=<1-4>         -> top 100 du stage, toutes versions confondues
//        (&top=500 : top 500, page Top 500 du site)
//                                                         depuis la 1.0 (`version` ignore) ;
//                                                         players : solo (1, par defaut) ou coop (2 a 4)
//   POST /api/scores  (JSON)                            -> publie un score, renvoie son rang ; coop :
//                                                         players, team (pseudos), character (liste)
//   GET  /api/coop/new | /api/coop/<code>  (WebSocket)  -> salle de coop en ligne (worker/room.js)
//   /api/save[/...]                                     -> sauvegarde en ligne, appareils lies (worker/save.js)
//   /api/daily[/...]                                    -> defi du jour et palmares (worker/daily.js)
//   GET  /api/legends                                   -> 1.3.0 : Legendes d'Hyrule (medailles du top 3 de chaque classement)
//        1.3.0 : &me=<pseudo> sur /api/scores, /api/daily, /api/daily/medals et /api/legends : `me`, la place
//        du joueur, s'il est classe mais hors de la liste (le jeu l'affiche en tete)
//   /api/quest                                          -> 1.7.0 : classement de la Master Quest (worker/quest.js)
//   POST /api/champions {key, done?}                    -> 1.6.1 : records du monde deja tenus, payes une fois
//   /api/verify[/pending]                               -> 1.4.1 : verification des scores par replay (worker/verify.js)
//   POST /api/name  {key, name, old?}                   -> 1.1.1 : profil renomme, ses parties aussi ;
//                                                         1.2.2 : old, cles d'autres appareils rattachees
//
// 1.1.1 : chaque joueur a une cle secrete tiree par le serveur (premier envoi solo ou du defi du jour),
// gardee par le jeu ; la base ne garde que son empreinte SHA-256 (`key_hash`). Le nom affiche est
// celui du profil : un profil renomme renomme toutes ses parties solo et du defi du jour.
//
// Le reste du site est servi tel quel (fichiers statiques de site/). Aucune donnee personnelle :
// le pseudo choisi par le joueur, sa partie, et une empreinte salee de l'adresse IP (limite
// d'envois), effacee au bout de 30 jours.
//
// Anti-triche par vraisemblance : le score est recalcule a partir de la partie, et les parties
// impossibles (temps, ennemis vaincus, niveau, boss, multiplicateur) sont refusees.
// Suppression manuelle d'un score :
//   npx wrangler d1 execute astp-scores --remote --command "DELETE FROM scores WHERE id = 123"
import { coop } from "./room.js";
import { save } from "./save.js";
import { verify, dbSize, dispatchVerify } from "./verify.js";
import { pack, unpack } from "./replays.js";
import { quest, forgetQuest, renameQuest, FIRST } from "./quest.js";
import { daily, forgetDaily, hex, sha, saveTitle, ownName, KEY_RE } from "./daily.js";

const JSON_HEADERS = {
  "Content-Type": "application/json; charset=utf-8",
  "X-Content-Type-Options": "nosniff",
  "Referrer-Policy": "no-referrer",
};

// Caracteres autorises dans un pseudo (les memes que la grille de saisie du jeu).
const NAME_RE = /^[A-Za-z0-9\-.!? '+:]{1,12}$/;
const ID_RE = /^[a-z0-9_]{1,32}$/;
const VERSION_RE = /^\d{1,3}\.\d{1,3}\.\d{1,3}$/;

// Mots refuses dans les pseudos (recherches sans espaces ni ponctuation, chiffres usuels remplaces).
// (pas de mots courts contenus dans des noms ordinaires : « grape », « computer », « peacock »...)
const BLOCKED = [
  "nigger", "nigga", "faggot", "fagot", "retard", "nazi", "hitler", "rapist", "pedophil",
  "cunt", "whore", "slut", "bitch", "fuck", "shit", "dick", "pussy", "penis", "vagina", "porn", "kkk",
  "salope", "connard", "connasse", "encule", "batard", "bougnoul", "bicot", "youpin", "negre",
  "tapette", "merde", "couille", "niquer", "putain",
  "mierda", "joder", "cabron", "maricon", "pendejo",
  "scheisse", "fotze", "wichser", "schwuchtel", "hurensohn",
  "cazzo", "stronzo", "troia", "frocio", "vaffanculo",
  "caralho", "porra", "viado", "buceta",
];

// Limites d'envoi par adresse.
const PER_HOUR = 12;
const PER_DAY = 40;
// Parties gardees par pseudo (coop : par equipe) et par classement.
const KEEP_PER_NAME = 3;
// Coop : joueurs par partie au plus (comme le jeu), et separateur des pseudos d'une equipe.
const MAX_PLAYERS = 4;
const TEAM_SEP = " + ";

/// Joueurs de la partie : 1 (solo, champ absent des versions sans coop) a MAX_PLAYERS.
function playersOf(s) {
  return s.players === undefined ? 1 : s.players;
}

/// Nom affiche et garde : le pseudo (solo) ou les pseudos de l'equipe, dans l'ordre du jeu.
function shownName(s) {
  return playersOf(s) > 1 ? s.team.map((n) => n.trim()).join(TEAM_SEP) : s.name.trim();
}

function json(body, status = 200, extra = {}) {
  return new Response(JSON.stringify(body), { status, headers: { ...JSON_HEADERS, ...extra } });
}

/// 1.3.0 : pseudo du joueur (`me=`), en minuscules ; null s'il manque ou n'est pas un pseudo valide.
export function meOf(url) {
  const n = (url.searchParams.get("me") || "").trim();
  return NAME_RE.test(n) ? n.toLowerCase() : null;
}

/// Le joueur `me` (minuscules) est-il dans cette ligne (seul ou dans l'equipe) ?
export function inTeam(name, me) {
  return String(name).toLowerCase().split(" + ").includes(me);
}

/// 1.3.0 : classement `res` (liste `field`) complete de `me`, la place du joueur, s'il n'y est pas ;
/// `look` la cherche (null : pas classe). Reponse propre au joueur : jamais gardee en cache.
export async function withMe(res, field, me, look) {
  if (!me || !res.ok) return res;
  const body = await res.clone().json();
  if ((body[field] || []).some((e) => inTeam(e.name, me))) return res;
  const mine = await look(body);
  if (!mine) return res;
  return json({ ...body, me: mine }, 200, { "Cache-Control": "no-store" });
}

function refuse(error, status = 400) {
  return json({ ok: false, error }, status);
}

function parseVersion(v) {
  return v.split(".").map((n) => parseInt(n, 10));
}

function cmpVersion(a, b) {
  const x = parseVersion(a);
  const y = parseVersion(b);
  for (let i = 0; i < 3; i++) {
    if (x[i] !== y[i]) return x[i] - y[i];
  }
  return 0;
}

/// Versions visibles : a partir de la 1.0, les scores des 0.x disparaissent.
function versionAllowed(v, latest) {
  if (!VERSION_RE.test(v) || cmpVersion(v, latest) > 0) return false;
  return !(parseVersion(latest)[0] >= 1 && parseVersion(v)[0] === 0);
}

/// Cle du cache d'un classement (`v1` : un seul classement pour toutes les versions depuis la 1.0).
function boardKey(map, players, top) {
  return new Request(`https://cache.local/scores/v1?map=${map}&players=${players}&top=${top}`);
}

/// Vide les deux pages d'un classement (100 pour le jeu, 500 pour le site) ; avant, la cle sans `top` ne vidait rien.
export function dropBoard(map, players) {
  return Promise.all([100, 500].map((top) => caches.default.delete(boardKey(map, players, top))));
}

function stages(env) {
  return (env.STAGES || "").split(",").map((s) => s.trim()).filter(Boolean);
}

function blockedName(name) {
  const flat = name
    .toLowerCase()
    .replace(/0/g, "o").replace(/1/g, "i").replace(/3/g, "e").replace(/4/g, "a").replace(/5/g, "s").replace(/7/g, "t")
    .replace(/[^a-z]/g, "");
  return BLOCKED.some((w) => flat.includes(w));
}

async function ipHash(request, env) {
  const ip = request.headers.get("CF-Connecting-IP") || "0.0.0.0";
  const data = new TextEncoder().encode(`${env.SALT || "astp"}:${ip}`);
  const digest = await crypto.subtle.digest("SHA-256", data);
  return [...new Uint8Array(digest).slice(0, 12)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

/// Multiplicateur possible pour cette difficulte : rubis de la difficulte x (1 + somme d'un ensemble de
/// Sceaux), comme Meta::score_mult. DIFF_MULTS et SEAL_BONUSES viennent de data/meta.ron (make_site.py) ;
/// sans eux, seul le maximum global est controle.
function multAllowed(mult, difficulty, env) {
  const list = (v) => (v || "").split(",").filter((x) => x.trim() !== "").map(Number);
  if (!list(env.DIFF_MULTS).length) return true;
  const d = list(env.DIFF_MULTS)[difficulty];
  if (d === undefined) return false;
  const seals = list(env.SEAL_BONUSES);
  for (let set = 0; set < 1 << seals.length; set++) {
    let sum = 0;
    seals.forEach((b, i) => { if (set & (1 << i)) sum += b; });
    if (Math.abs(mult - d * (1 + sum)) <= 1e-4) return true;
  }
  return false;
}

/// Score de la partie, calcule comme dans le jeu (profile::score) : chaque ennemi vaut 10 x son poids de vie
/// (en centiemes, calcul entier ; poids 1 pour les versions qui ne l'envoient pas).
/// 1.2.3 : bonus d'une victoire sans chute, puis avec une seule (fee), par difficulte (Facile a Heros), ajoute
/// apres le multiplicateur ; le jeu a le meme (profile::CLEAN_BONUS).
const CLEAN_BONUS = [[50000, 20000], [100000, 40000], [150000, 60000], [250000, 100000]];

/// Detail du score, memes champs que le jeu (profile::ScoreParts) : 1.2.3, garde en base (colonne parts)
/// et montre dans la fenetre de chaque partie des classements.
function bonus133(s) {
  return s.version !== undefined && cmpVersion(s.version, BONUS2_AFTER) > 0;
}

/// 1.4.1 : points de chaque boss et de la victoire selon la difficulte (Facile a Heros) ; en Heros, chaque
/// Sceau de Ganon en ajoute. Le jeu a le meme bareme (profile::boss_bonus).
const BONUS3_AFTER = "1.4.0";
export function bossBonus(difficulty, seals) {
  if (difficulty === 0) return [2500, 15000];
  if (difficulty === 1) return [5000, 15000];
  if (difficulty === 2) return [10000, 30000];
  const n = Math.min(6, Math.max(0, seals));
  return [20000 + 5000 * n, 50000 + Math.ceil((50000 * n) / 6 / 1000) * 1000];
}

function bonusOf(s) {
  if (s.version !== undefined && cmpVersion(s.version, BONUS3_AFTER) > 0) {
    const n = new Set((Array.isArray(s.seals) ? s.seals : []).filter((x) => typeof x === "string" && x.startsWith("seal_"))).size;
    return bossBonus(s.difficulty, n);
  }
  return bonus133(s) ? [2500, 15000] : [1000, 5000];
}

/// 1.5.1 : un rubis vaut 10 points, ajoutes apres le multiplicateur ; le temps d'une partie gagnee, 10 000 points (le jeu a
/// les memes : profile::RUPEE_POINTS, WON_TIME). `rupees` absent : partie d'une version precedente, comptee comme avant.
const RUPEES_AFTER = "1.5.0";
const RUPEE_POINTS = 10;
const WON_TIME = 10000;
/// 1.5.2 : mini-boss du stage vaincu (il arrive a 7:00) : ses points, sans multiplicateur (profile::GUESTS).
const GUEST_AFTER = "1.5.1";
const GUEST_AT = 420;
const GUESTS = {
  hyrule_field: 25000, desert: 25000, death_mountain: 25000,
  hyrule_castle: 50000, dark_palace: 50000, swamp: 50000,
  lost_woods: 100000, thieves_town: 100000, ice_lake: 100000,
  pyramid: 150000, pyramid_wtf: 676767,
  // stages du DLC (1.6.0)
  mc_hyrule_field: 60000, mc_minish_woods: 60000, mc_melari_mine: 60000, mc_castor_wilds: 110000, mc_royal_valley: 110000, mc_wind_ruins: 110000,
  mc_dark_castle: 160000,
};
/// 1.6.1 : combo (`combo` : quarts d'ennemi en plus, deux par ennemi au plus, jusqu'au boss final) et vitesse sur le boss du milieu,
/// qui arrive a 4:30 (ScoreParts::add_run) : avant le multiplicateur, hors du bonus du boss final.
const COMBO_AFTER = "1.6.0";
const MID_AT = 270;
const midBonus = (s) => {
  const tier = Math.floor(s.mid / 5);
  return tier < 12 ? (bonusOf(s)[0] * 2 * (100 - 8 * tier)) / 100 : 0;
};
const cent = (x) => Math.round(x * 100) / 100;

function scoreParts(s) {
  // 1.4.1 : 20 points par ennemi (10 avant), hors du bonus de vitesse (flat)
  const flat = s.version !== undefined && cmpVersion(s.version, BONUS3_AFTER) > 0;
  const kwc = s.kw === undefined ? 100 : Math.round(Math.max(0, s.kw) * 100);
  // 1.1.4 : boss final apparu : ennemis et temps a son apparition (bk, bt), bonus de vitesse en % (fast)
  const boss = s.bk !== undefined;
  const kills = boss ? s.bk : s.kills;
  const time = boss ? s.bt : s.time;
  return {
    kills: Math.floor((kills * kwc * (flat ? 2 : 1)) / 10),
    time: s.rupees !== undefined && s.won ? WON_TIME : Math.floor(Math.max(0, time)) * 10,
    // 1.3.3 : boss 1000 -> 2500, victoire 5000 -> 15000 (versions precedentes : valeurs d'avant)
    bosses: s.bosses * bonusOf(s)[0],
    won: s.won ? bonusOf(s)[1] : 0,
    fast: boss ? s.fast : 0,
    // 1.2.3 : victoire sans chute ou avec une seule (absent : versions precedentes, pas de bonus)
    clean: s.won && s.falls !== undefined ? CLEAN_BONUS[s.difficulty]?.[s.falls] || 0 : 0,
    mult: s.mult,
    ...(flat ? { flat: true } : {}),
    ...(s.rupees !== undefined ? { rupees: s.rupees * RUPEE_POINTS } : {}),
    // 1.6.1 : part des rubis donnee par les fusions, deja dans `rupees` : une ligne a part dans le detail
    ...(s.fusions ? { fusions: s.fusions * RUPEE_POINTS } : {}),
    ...(s.combo ? { combo: Math.floor((s.combo * kwc) / 20) } : {}),
    ...(s.mid !== undefined ? { mid: midBonus(s), mid_fight: cent(s.mid) } : {}),
    ...(s.guest ? { guest: GUESTS[s.map] || 0 } : {}),
    // instant de la mort du boss final, et duree du combat
    ...(boss && s.down !== undefined ? { down: cent(s.down), fight: cent(s.down - s.bt) } : {}),
  };
}

/// 1.5.0 : Boss Rush : pas de score, un temps (mort de Ganon) : points = une heure moins le temps, en centiemes de
/// seconde (crates/game/src/rush.rs, meme calcul). Seules les victoires comptent, regles fixes (Normal, sans Sceau).
const RUSH = "boss_rush";
const RUSH_TOP = 360000;
/// Douze boss, le premier a 90 s, les autres 60 s au plus tot apres la mort du precedent (data/maps/boss_rush.ron).
const RUSH_FIRST = 90;
const RUSH_GAP = 60;
const RUSH_BOSSES = 12;
const RUSH_MIN = RUSH_FIRST + (RUSH_BOSSES - 1) * RUSH_GAP;

/// 1.5.1 : instants de la mort de chaque boss : dans l'ordre, espaces, le dernier est le temps de la partie.
function marksOk(s) {
  if (s.marks === undefined) return cmpVersion(s.version, RUPEES_AFTER) <= 0;
  const m = s.marks;
  return Array.isArray(m) && m.length === RUSH_BOSSES && m.every((t, k) => typeof t === "number" && t >= (k ? m[k - 1] + RUSH_GAP : RUSH_FIRST) - 0.1) &&
    Math.abs(m[RUSH_BOSSES - 1] - s.time) < 0.05;
}

function rushOk(s) {
  return marksOk(s) && s.won && s.bosses >= RUSH_BOSSES && s.time >= RUSH_MIN && s.time < RUSH_TOP / 100 && s.difficulty === 1 && s.mult === 1 &&
    s.bk === undefined && !(s.seals || []).length;
}

function expectedScore(s) {
  if (s.map === RUSH) return Math.max(1, RUSH_TOP - Math.round(s.time * 100));
  const p = scoreParts(s);
  const base = p.flat
    ? p.kills + Math.floor(((p.time + p.bosses + p.won) * (100 + p.fast)) / 100)
    : Math.floor(((p.kills + p.time + p.bosses + p.won) * (100 + p.fast)) / 100);
  return Math.round((base + (p.combo || 0) + (p.mid || 0)) * Math.max(0, p.mult)) + (p.rupees || 0) + (p.guest || 0) + p.clean;
}

/// Detail garde en base (JSON) : celui du score, ou (Boss Rush) l'instant de la mort de chaque boss.
export function partsOf(s) {
  if (s.map === RUSH) return s.marks ? JSON.stringify({ marks: s.marks.map(cent) }) : null;
  return JSON.stringify(scoreParts(s));
}

/// Le meme, relu pour les classements : jamais les deux sous le meme nom, les jeux 1.5.0 refusent un detail incomplet.
function readParts(text) {
  const p = readBuild(text);
  return p?.marks ? { marks: p.marks } : { parts: p ?? undefined };
}

/// Poids de vie (0.9) obligatoire apres cette version : avant, les parties n'en avaient pas.
const KW_AFTER = "0.8.0";
/// 1.2.3 : bonus de vitesse sur le boss final doublé (jusqu'a +100 %, de 8 en 8) ; avant : jusqu'a +50 %, de 4 en 4.
const FAST2_AFTER = "1.2.2";
/// 1.3.3 : nouveaux bonus des boss et de la victoire (scoreParts).
const BONUS2_AFTER = "1.3.2";
/// 1.2 : duree et ennemis par seconde au plus (records reels : environ 10 min, 20 ennemis par seconde).
/// Version minimale des parties : MIN_VERSION (wrangler.jsonc ; 1.4.1 : la derniere seulement, mise par make_site.py :
/// le verificateur ne rejoue que les parties de la derniere sortie, une autre version echapperait a la verification).
const MAX_TIME = 1200;
const MAX_KILL_RATE = 30;
/// 1.5.1 : rubis au plus par ennemi vaincu (le verificateur retrouve le compte exact).
const MAX_RUPEES = 30;
/// 1.6.1 : rubis des fusions : 500 chacune, une par arme (large).
const MAX_FUSED = 6000;

/// Multiplicateur et poids de vie expliques par la meme combinaison de Sceaux ? DIFF_HP et SEAL_HP (vie des
/// ennemis par difficulte, par Sceau, meme ordre que SEAL_BONUSES) viennent de data/meta.ron (make_site.py).
function runAllowed(s, env) {
  const list = (v) => (v || "").split(",").filter((x) => x.trim() !== "").map(Number);
  const diffs = list(env.DIFF_MULTS);
  const hps = list(env.DIFF_HP);
  if (!diffs.length || !hps.length) return s.kw === undefined || (s.kw >= 0.5 && s.kw <= 4);
  const d = diffs[s.difficulty];
  const h = hps[s.difficulty];
  if (d === undefined || h === undefined) return false;
  const seals = list(env.SEAL_BONUSES);
  const sealHp = list(env.SEAL_HP);
  for (let set = 0; set < 1 << seals.length; set++) {
    let sum = 0;
    let hp = h;
    seals.forEach((b, i) => {
      if (set & (1 << i)) {
        sum += b;
        hp *= sealHp[i] ?? 1;
      }
    });
    const multOk = Math.abs(s.mult - d * (1 + sum)) <= 1e-4;
    const kwOk = s.kw === undefined || Math.abs(s.kw - hp) <= 1e-4;
    if (multOk && kwOk) return true;
  }
  return false;
}

/// 1.2.1 : Sceaux de la partie (identifiants de SEAL_IDS, sans doublon) : ils doivent expliquer a eux seuls
/// le multiplicateur et le poids de vie annonces.
export function sealsOk(s, env) {
  if (s.seals === undefined) return true;
  const ids = (env.SEAL_IDS || "").split(",").filter((x) => x);
  if (!Array.isArray(s.seals) || s.seals.length > ids.length || new Set(s.seals).size !== s.seals.length) return false;
  if (!s.seals.every((x) => typeof x === "string" && ids.includes(x))) return false;
  const num = (v) => (v || "").split(",").filter((x) => x.trim() !== "").map(Number);
  const d = num(env.DIFF_MULTS)[s.difficulty];
  const h = num(env.DIFF_HP)[s.difficulty];
  if (d === undefined || h === undefined) return !num(env.DIFF_MULTS).length;
  let sum = 0;
  let hp = h;
  for (const x of s.seals) {
    const k = ids.indexOf(x);
    sum += num(env.SEAL_BONUSES)[k] || 0;
    hp *= num(env.SEAL_HP)[k] ?? 1;
  }
  return Math.abs(s.mult - d * (1 + sum)) <= 1e-4 && (s.kw === undefined || Math.abs(s.kw - hp) <= 1e-4);
}

/// 1.2.1 : equipement de fin de partie (fenetre du joueur dans les classements) : armes et objets
/// (identifiant, niveau), reliques, couleur du personnage. Renvoie la forme gardee (JSON), "" si absent,
/// null si invalide.
export function buildOf(b) {
  if (b === undefined) return "";
  if (typeof b !== "object" || b === null || Array.isArray(b)) return null;
  const pairs = (v, max) =>
    Array.isArray(v) && v.length <= max && v.every((e) => Array.isArray(e) && e.length === 2 && typeof e[0] === "string" && ID_RE.test(e[0]) && Number.isInteger(e[1]) && e[1] >= 1 && e[1] <= 99);
  const weapons = b.weapons ?? [];
  const items = b.items ?? [];
  const relics = b.relics ?? [];
  const skin = b.skin ?? "";
  if (!pairs(weapons, 12) || !pairs(items, 12)) return null;
  if (!Array.isArray(relics) || relics.length > 10 || !relics.every((r) => typeof r === "string" && ID_RE.test(r))) return null;
  if (typeof skin !== "string" || (skin !== "" && !/^[A-Za-z0-9_\-]{1,64}$/.test(skin))) return null;
  return JSON.stringify({ weapons, items, relics, skin });
}

// pas exportees : le Worker refuse au demarrage un export du module principal qui n'est pas un gestionnaire
/// Taille maximale : 400 000 pour une partie de dix minutes ; Boss Rush, plus long (1.5.0) : 1 000 000.
const REPLAY_MAX = 1000000;
const REPLAY_RUN = 400000;
const REPLAY_ID_RE = /^[0-9a-f]{16}$/;
/// 1.2.1 : replay d'une partie (texte JSON du jeu, commandes compressees), du meme stage, personnage
/// et version que la partie ; 1.4.1 : coop aussi (personnages de l'equipe, dans l'ordre des heros).
/// Renvoie le texte garde, "" si absent, null si invalide. 1.4.1 : obligatoire (sans replay, pas de verification).
/// `daily` : defi du jour (jamais une partie de quete, meme dans l'arbre Mojo).
export function replayOf(s, daily = false) {
  const r = s?.replay;
  if (r === undefined) return typeof s?.version === "string" && VERSION_RE.test(s.version) && cmpVersion(s.version, "1.4.1") >= 0 ? null : "";
  if (typeof r !== "string" || r.length > (s.map === RUSH || s.map === FIRST ? REPLAY_MAX : REPLAY_RUN)) return null;
  try {
    const v = JSON.parse(r);
    const ok = v && typeof v === "object" && Number.isInteger(v.format) && typeof v.input_z === "string" && Array.isArray(v.acts);
    const heroes = v?.coop?.heroes;
    const chars = playersOf(s) === 1 ? (v?.coop ? null : v?.character) : Array.isArray(heroes) && heroes.length === playersOf(s) ? heroes.map((h) => h?.character).join(",") : null;
    // 1.4.5 : essais du jeu (--god, --give) : le verificateur les rejouerait tels quels et les confirmerait
    const cheat = v?.god || (v?.give !== undefined && !(Array.isArray(v.give) && v.give.length === 0));
    // 1.7.0 : premier stage de la Master Quest : seul, toujours la premiere partie d'une quete ; aucune autre partie de quete n'a de score
    const game = v?.mods?.quest?.game;
    const own = s.map === FIRST && playersOf(s) === 1 && !daily ? game === 1 : game === undefined;
    return ok && !cheat && own && v.map === s.map && chars === s.character && v.version === s.version ? r : null;
  } catch {
    return null;
  }
}

/// Replays plus attaches a aucune partie (partie sortie du classement, moins bonne au defi du jour) : effaces ;
/// ceux du defi du jour partent au bout de 7 jours (1.4.1 ; 30 avant), sauf ceux du podium (Historique : le meme calcul, un
/// pseudo une seule fois et parties verifiees seulement).
export function dropReplays(db, today) {
  return [
    db.prepare(
      `UPDATE daily SET replay = NULL WHERE replay IS NOT NULL AND day < ?1 AND rowid NOT IN (
         SELECT id FROM (SELECT id, ROW_NUMBER() OVER (PARTITION BY day ORDER BY score DESC, created ASC, id ASC) AS rk FROM (
           SELECT rowid AS id, day, score, created, ROW_NUMBER() OVER (PARTITION BY day, lower(name) ORDER BY score DESC, created ASC, rowid ASC) AS rn
           FROM daily WHERE day < ?1 AND COALESCE(verified, 1) = 1
         ) WHERE rn = 1) WHERE rk <= 3)`
    ).bind(today - 7),
    db.prepare(
      `DELETE FROM replays WHERE id NOT IN (SELECT replay FROM scores WHERE replay IS NOT NULL)
         AND id NOT IN (SELECT replay FROM daily WHERE replay IS NOT NULL)
         AND id NOT IN (SELECT replay FROM daily_wait WHERE replay IS NOT NULL)
         AND id NOT IN (SELECT replay FROM quests WHERE replay IS NOT NULL)`
    ),
  ];
}

/// Replay d'une partie des classements (bouton Revoir du jeu) : il ne change plus, gardé en cache un jour.
async function replay(env, url) {
  const id = url.searchParams.get("id") || "";
  if (!REPLAY_ID_RE.test(id)) return refuse("bad_request");
  const r = await env.DB.prepare(`SELECT data FROM replays WHERE id = ?1`).bind(id).first();
  if (!r) return refuse("not_found", 404);
  return json({ ok: true, data: await unpack(r.data) }, 200, { "Cache-Control": "public, max-age=86400" });
}

/// Equipement garde en base, relu pour les classements (null : partie sans equipement, avant la 1.2.1).
export function readBuild(text) {
  if (!text) return null;
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/// Effet du pseudo (0 a 8), plus 16 par prestige (3 au plus ; jeu 1.5.3 : 4, la Triforce rouge).
function titleOk(t) {
  return Number.isInteger(t) && t >= 0 && (t & 15) <= 8 && t >> 4 <= 4;
}

/// Partie vraisemblable ? Renvoie un code d'erreur, ou null.
function check(s, env) {
  const num = (v) => typeof v === "number" && Number.isFinite(v);
  const int = (v) => Number.isInteger(v);
  if (typeof s !== "object" || s === null) return "bad_request";
  if (typeof s.map !== "string" || !ID_RE.test(s.map)) return "bad_request";
  const known = stages(env);
  if (known.length && !known.includes(s.map)) return "bad_request";
  if (typeof s.version !== "string" || !VERSION_RE.test(s.version)) return "bad_request";
  if (cmpVersion(s.version, env.LATEST) > 0) return "bad_request";
  if (!versionAllowed(s.version, env.LATEST) || (env.MIN_VERSION && cmpVersion(s.version, env.MIN_VERSION) < 0)) return "old_version";
  const players = playersOf(s);
  if (!int(players) || players < 1 || players > MAX_PLAYERS) return "bad_request";
  // coop : un pseudo et un personnage par joueur
  const names = players > 1 ? s.team : [s.name];
  if (!Array.isArray(names) || names.length !== players) return "bad_name";
  for (const n of names) {
    if (typeof n !== "string" || !NAME_RE.test(n.trim()) || blockedName(n.trim())) return "bad_name";
  }
  if (typeof s.character !== "string") return "bad_request";
  const chars = s.character.split(",");
  if (chars.length !== players || !chars.every((c) => ID_RE.test(c))) return "bad_request";
  if (!int(s.difficulty) || s.difficulty < 0 || s.difficulty > 3) return "bad_request";
  if (!num(s.time) || !int(s.kills) || !int(s.level) || !int(s.bosses) || !int(s.score) || !num(s.mult)) return "bad_request";
  if (typeof s.won !== "boolean") return "bad_request";
  if (s.key !== undefined && (typeof s.key !== "string" || !KEY_RE.test(s.key))) return "bad_request";
  // 0.6.3 : titre offert a la Grande Fee (absent des versions precedentes)
  // titres 1 a 3 (pseudo en couleur), 4 a 8 : cadres dores (jeu 1.1.5) ; + 16 par prestige (jeu 1.5.0)
  if (s.title !== undefined && !titleOk(s.title)) return "bad_request";
  if (s.kw !== undefined && !num(s.kw)) return "bad_request";
  if (s.falls !== undefined && (!int(s.falls) || s.falls < 0 || s.falls > 99)) return "bad_request";
  if (s.kw === undefined && s.map !== RUSH && cmpVersion(s.version, KW_AFTER) > 0) return "bad_request";
  // 1.1.4 : boss final (bk, bt, fast) : les trois ensemble ; bonus de 50 % a 6 %, de 4 en 4, ou 0 ;
  // 1.2.3 : de 100 % a 12 %, de 8 en 8
  const bossKeys = [s.bk, s.bt, s.fast].filter((v) => v !== undefined).length;
  if (bossKeys !== 0 && bossKeys !== 3) return "bad_request";
  if (bossKeys === 3) {
    if (!int(s.bk) || !num(s.bt) || !int(s.fast)) return "bad_request";
    if (s.bk < 0 || s.bk > s.kills || s.bt < 1 || s.bt > s.time + 0.01) return "implausible";
    const [top, step] = cmpVersion(s.version, FAST2_AFTER) > 0 ? [100, 8] : [50, 4];
    if (s.fast !== 0 && (s.fast < top - 11 * step || s.fast > top || (top - s.fast) % step !== 0)) return "implausible";
  }
  // 1.5.1 : rubis (obligatoires, hors Boss Rush), instant de la mort du boss final
  if (s.rupees === undefined ? s.map !== RUSH && cmpVersion(s.version, RUPEES_AFTER) > 0 : !int(s.rupees)) return "bad_request";
  if (s.rupees !== undefined && (s.rupees < 0 || s.rupees > s.kills * MAX_RUPEES + 20000)) return "implausible";
  if (s.fusions !== undefined && !int(s.fusions)) return "bad_request";
  if (s.fusions !== undefined && (s.fusions < 0 || s.fusions > (s.rupees ?? 0) || s.fusions > MAX_FUSED)) return "implausible";
  if ((s.combo !== undefined && !int(s.combo)) || (s.mid !== undefined && !num(s.mid))) return "bad_request";
  if ((s.combo !== undefined || s.mid !== undefined) && (cmpVersion(s.version, COMBO_AFTER) <= 0 || s.map === RUSH)) return "implausible";
  if (s.combo !== undefined && (s.combo < 0 || s.combo > (s.bk ?? s.kills) * 2)) return "implausible";
  if (s.mid !== undefined && (s.mid < 0 || s.mid > s.time - MID_AT + 0.1 || s.bosses < 1)) return "implausible";
  if (s.down !== undefined && (!num(s.down) || bossKeys !== 3 || s.down < s.bt || s.down > s.time + 0.01)) return "implausible";
  // 1.5.2 : mini-boss, jamais avant 7:00, ni au Boss Rush, ni dans les versions d'avant
  if (s.guest !== undefined && typeof s.guest !== "boolean") return "bad_request";
  if (s.guest && (cmpVersion(s.version, GUEST_AFTER) <= 0 || !GUESTS[s.map] || s.time < GUEST_AT)) return "implausible";
  // boss final apparu (FINAL_AT, depuis data/maps par make_site.py) : ses champs sont obligatoires,
  // et le score s'arrete a son apparition
  const finalAt = Number(env.FINAL_AT) || 0;
  const rush = s.map === RUSH;
  if (rush && !rushOk(s)) return "implausible";
  if (finalAt > 0 && !rush && s.time > finalAt + 1 && bossKeys !== 3) return "implausible";
  if (finalAt > 0 && bossKeys === 3 && s.bt > finalAt + 1) return "implausible";
  if (s.time < 1 || s.time > (rush ? RUSH_TOP / 100 : MAX_TIME)) return "implausible";
  if (s.kills < 0 || s.kills > s.time * MAX_KILL_RATE * players) return "implausible";
  if (s.level < 1 || s.level > 5 + s.time / 2) return "implausible";
  if (s.bosses < 0 || s.bosses > 20 || s.bosses > 1 + s.time / 60) return "implausible";
  if (s.won && (s.bosses < 1 || s.time < 300)) return "implausible";
  // difficulte x (1 + Sceaux) : MAX_MULT est recalcule depuis data/meta.ron a chaque mise en ligne
  const maxMult = Number(env.MAX_MULT) || 6;
  if (s.mult < 0.5 || s.mult > maxMult * 1.0001) return "implausible";
  if (!multAllowed(s.mult, s.difficulty, env) || !runAllowed(s, env)) return "implausible";
  if (!sealsOk(s, env)) return "implausible";
  if (buildOf(s.build) === null) return "bad_request";
  const want = expectedScore(s);
  if (Math.abs(s.score - want) > Math.max(2, want * 1e-6)) return "implausible";
  return null;
}

/// 1.4.1 : 3 premiers de chaque stage (un par pseudo), pour la grille de l'onglet Monde du jeu.
/// Toutes les parties de ce nombre de joueurs sont lues : reponse gardee 10 min.
async function tops(env, url) {
  const players = Number(url.searchParams.get("players") || "1");
  if (!Number.isInteger(players) || players < 1 || players > MAX_PLAYERS) return refuse("bad_request");
  const cache = caches.default;
  const key = new Request(`https://cache.local/tops/v2?players=${players}`);
  const hit = await cache.match(key);
  if (hit) return hit;
  const rows = await env.DB.prepare(
    `SELECT w.map, w.name, w.score, w.character, w.rk, CASE WHEN ?1 = 1 THEN COALESCE(t.title, 0) ELSE 0 END AS title FROM (
       SELECT map, name, score, character, ROW_NUMBER() OVER (PARTITION BY map ORDER BY score DESC, created ASC, id ASC) AS rk FROM (
         SELECT *, ROW_NUMBER() OVER (PARTITION BY map, lower(name) ORDER BY score DESC, created ASC, id ASC) AS rn
         FROM scores WHERE players = ?1 AND COALESCE(verified, 1) = 1
       ) WHERE rn = 1
     ) w LEFT JOIN titles t ON t.name = lower(w.name) WHERE w.rk <= 3 ORDER BY w.map, w.rk`
  ).bind(players).all();
  const out = {};
  for (const r of rows.results) (out[r.map] ??= []).push({ rank: r.rk, name: r.name, score: r.score, character: r.character, title: r.title });
  const res = json({ players, stages: out }, 200, { "Cache-Control": "public, max-age=600" });
  await cache.put(key, res.clone());
  return res;
}

async function board(request, env, url) {
  const map = url.searchParams.get("map") || "";
  const players = Number(url.searchParams.get("players") || "1");
  if (!ID_RE.test(map)) return refuse("bad_request");
  if (!Number.isInteger(players) || players < 1 || players > MAX_PLAYERS) return refuse("bad_request");
  // stages du jeu seulement : sinon chaque nom invente contourne le cache et interroge la base
  const known = stages(env);
  if (known.length && !known.includes(map)) return refuse("bad_request");
  // 100 pour le jeu, 500 pour la page Top 500 du site ; deux valeurs seulement (une cle de cache chacune)
  const top = url.searchParams.get("top") === "500" ? 500 : 100;
  // lecture mise en cache une minute (dans chaque centre de donnees)
  const cache = caches.default;
  const key = boardKey(map, players, top);
  const me = meOf(url);
  const hit = await cache.match(key);
  if (hit) return withMe(hit, "scores", me, () => worldMe(env, map, players, me));
  const rows = await env.DB.prepare(
    `SELECT x.name, x.score, x.character, x.time, x.kills, x.won, x.difficulty, x.seals, x.build, x.replay, x.version, x.falls, x.parts,
            CASE WHEN x.players = 1 THEN COALESCE(t.title, x.title) ELSE x.title END AS title
     FROM (
       SELECT *, ROW_NUMBER() OVER (PARTITION BY lower(name) ORDER BY score DESC, created ASC, id ASC) AS rn
       FROM scores WHERE map = ?1 AND players = ?2 AND COALESCE(verified, 1) = 1
     ) x LEFT JOIN titles t ON t.name = lower(x.name)
     WHERE x.rn = 1 ORDER BY x.score DESC, x.created ASC, x.id ASC LIMIT ?3`
  ).bind(map, players, top).all();
  const scores = rows.results.map((r, i) => ({ rank: i + 1, ...entryOf(r) }));
  // `version` et `versions` vides : les jeux 0.9 attendent encore ces champs
  const res = json({ map, version: "", players, versions: [], scores }, 200, { "Cache-Control": "public, max-age=60" });
  await cache.put(key, res.clone());
  return withMe(res, "scores", me, () => worldMe(env, map, players, me));
}

/// Ligne de classement d'une partie de `scores`.
function entryOf(r) {
  return {
    name: r.name,
    score: r.score,
    character: r.character,
    time: r.time,
    kills: r.kills,
    won: !!r.won,
    difficulty: r.difficulty,
    title: r.title || 0,
    // 1.2.1 : Sceaux et equipement (absents des parties precedentes)
    seals: r.seals == null ? undefined : r.seals.split(",").filter((x) => x),
    build: readBuild(r.build) ?? undefined,
    replay: r.replay ?? undefined,
    // 1.4.0 : version de la partie (replay illisible avec une autre version du jeu)
    version: r.version ?? undefined,
    // 1.2.3 : chutes (absentes des parties precedentes)
    falls: r.falls ?? undefined,
    ...readParts(r.parts),
  };
}

/// 1.3.0 : meilleure partie du joueur `me` (seul ou en equipe) sur ce classement et sa place : 1 + les
/// pseudos (ou equipes) qui ont fait mieux, ou autant plus tot (comme l'ordre du classement).
async function worldMe(env, map, players, me) {
  const r = await env.DB.prepare(
    `SELECT x.id, x.name, x.score, x.created, x.character, x.time, x.kills, x.won, x.difficulty, x.seals, x.build, x.replay, x.version, x.falls, x.parts,
            CASE WHEN x.players = 1 THEN COALESCE(t.title, x.title) ELSE x.title END AS title
     FROM scores x LEFT JOIN titles t ON t.name = lower(x.name)
     WHERE x.map = ?1 AND x.players = ?2 AND ' + ' || lower(x.name) || ' + ' LIKE ?3 AND COALESCE(x.verified, 1) = 1
     ORDER BY x.score DESC, x.created ASC, x.id ASC LIMIT 1`
  ).bind(map, players, `% + ${me} + %`).first();
  if (!r) return null;
  return { rank: await rankOf(env.DB, map, players, r), ...entryOf(r) };
}

/// Place de la partie `r` ({id, name, score, created}, meilleure de son pseudo) : 1 + les pseudos dont une partie
/// fait mieux, ou autant plus tot (a la meme seconde, la premiere arrivee : `id`, partout dans ce fichier). Seules les parties au-dessus sont lues.
async function rankOf(db, map, players, r) {
  const above = await db.prepare(
    // `score >= ?3` en tete et l'index impose : sinon SQLite lit tout le classement du stage
    `SELECT COUNT(DISTINCT lower(name)) AS n FROM scores INDEXED BY scores_map_players
     WHERE map = ?1 AND players = ?2 AND score >= ?3 AND (score > ?3 OR created < ?4 OR (created = ?4 AND id < ?6)) AND lower(name) != lower(?5) AND COALESCE(verified, 1) = 1`
  ).bind(map, players, r.score, r.created, r.name, r.id).first();
  return (above?.n || 0) + 1;
}

/// 1.3.0 : Legendes d'Hyrule : sur chaque classement du monde (stage x solo / coop a 2, 3 ou 4), le 1er
/// gagne l'or, le 2e l'argent, le 3e le bronze ; en coop chaque equipier recoit la medaille. `rows` : les
/// trois premiers de chaque classement ({name, rank}). Tri : or, argent, bronze, puis pseudo.
export function tallyLegends(rows, titles = new Map()) {
  const by = new Map();
  for (const r of rows) {
    for (const n of String(r.name).split(" + ")) {
      const k = n.toLowerCase();
      const e = by.get(k) ?? { name: n, gold: 0, silver: 0, bronze: 0 };
      e[["gold", "silver", "bronze"][r.rank - 1]]++;
      by.set(k, e);
    }
  }
  return [...by.entries()]
    .map(([k, e]) => ({ ...e, title: titles.get(k) ?? 0 }))
    .sort((a, b) => b.gold - a.gold || b.silver - a.silver || b.bronze - a.bronze || a.name.localeCompare(b.name))
    .map((e, i) => ({ rank: i + 1, ...e }));
}

/// Top 500 des Legendes ; 1.3.0 : `me` hors du top, cherche dans la liste entiere (gardee en cache 5 min).
/// 1.4.2 : en plus, les listes solo (`solo`, `solo_me`) et coop a 2, 3 ou 4 (`coop`, `coop_me`) ; `legends`
/// (solo et coop ensemble) reste pour les jeux 1.4.1.
async function legends(env, me) {
  const lists = await (await legendsAll(env)).json();
  const out = { ok: true };
  let own = false;
  for (const [field, meField, all] of [["legends", "me", lists.all], ["solo", "solo_me", lists.solo], ["coop", "coop_me", lists.coop]]) {
    const mine = me && all.findIndex((e) => inTeam(e.name, me)) >= 500 ? all.find((e) => inTeam(e.name, me)) : undefined;
    out[field] = all.slice(0, 500);
    out[meField] = mine;
    own ||= !!mine;
  }
  return json(out, 200, { "Cache-Control": own ? "no-store" : "public, max-age=300" });
}

async function legendsAll(env) {
  const cache = caches.default;
  const key = new Request("https://legends.local/v3");
  const hit = await cache.match(key);
  if (hit) return hit;
  const known = stages(env);
  const rows = await env.DB.prepare(
    `SELECT map, players, name, rk AS rank FROM (
       SELECT map, players, name, ROW_NUMBER() OVER (PARTITION BY map, players ORDER BY score DESC, created ASC, id ASC) AS rk FROM (
         SELECT *, ROW_NUMBER() OVER (PARTITION BY map, players, lower(name) ORDER BY score DESC, created ASC, id ASC) AS rn FROM scores WHERE COALESCE(verified, 1) = 1
       ) WHERE rn = 1
     ) WHERE rk <= 3`
  ).all();
  const titles = await env.DB.prepare("SELECT name, title FROM titles").all();
  const kept = rows.results.filter((r) => !known.length || known.includes(r.map));
  const names = new Map(titles.results.map((t) => [t.name, t.title]));
  const list = {
    all: tallyLegends(kept, names),
    solo: tallyLegends(kept.filter((r) => r.players === 1), names),
    coop: tallyLegends(kept.filter((r) => r.players > 1), names),
  };
  const res = json(list, 200, { "Cache-Control": "public, max-age=300" });
  await cache.put(key, res.clone());
  return res;
}

/// 1.2.1 : derniers records du monde battus (ecran titre) : parties qui depassaient, a leur envoi, toutes
/// les parties deja gardees du meme stage et du meme nombre de joueurs (`scores.record`, fixe a l'envoi ;
/// 1.4.1 : a la verification, contre les parties montrees, worker/verify.js).
/// Lecture mise en cache une minute.
async function records(env) {
  const cache = caches.default;
  const key = new Request("https://records.local/v2");
  const hit = await cache.match(key);
  if (hit) return hit;
  const rows = await env.DB.prepare(
    `SELECT x.name, x.map, x.score, x.players, x.character, x.time, x.kills, x.won, x.difficulty, x.seals, x.build, x.replay, x.version, x.falls, x.parts,
            CASE WHEN x.players = 1 THEN COALESCE(t.title, x.title) ELSE x.title END AS title
     FROM scores x LEFT JOIN titles t ON t.name = lower(x.name)
     WHERE x.record = 1 AND COALESCE(x.verified, 1) = 1
     ORDER BY x.created DESC, x.id DESC LIMIT 5`
  ).all();
  // 1.2.2 : la partie entiere (fenetre ouverte depuis l'ecran titre, bouton Revoir)
  const list = rows.results.map((r) => ({
    name: r.name, map: r.map, score: r.score, players: r.players, title: r.title || 0,
    character: r.character, time: r.time, kills: r.kills, won: !!r.won, difficulty: r.difficulty,
    seals: r.seals == null ? undefined : r.seals.split(",").filter((x) => x),
    build: readBuild(r.build) ?? undefined,
    replay: r.replay ?? undefined,
    // 1.4.0 : version de la partie (replay illisible avec une autre version du jeu)
    version: r.version ?? undefined,
    falls: r.falls ?? undefined,
    ...readParts(r.parts),
  }));
  const res = json({ records: list }, 200, { "Cache-Control": "public, max-age=60" });
  await cache.put(key, res.clone());
  return res;
}

/// Master Quest : version, pseudo, personnage, cle et effet du pseudo valables (les memes regles que `check`) ?
function runnerCheck(s, env) {
  if (typeof s !== "object" || s === null || typeof s.version !== "string" || !VERSION_RE.test(s.version) || cmpVersion(s.version, env.LATEST) > 0) return "bad_request";
  if (!versionAllowed(s.version, env.LATEST) || (env.MIN_VERSION && cmpVersion(s.version, env.MIN_VERSION) < 0)) return "old_version";
  if (!nameOk(s.name)) return "bad_name";
  if (typeof s.character !== "string" || !ID_RE.test(s.character)) return "bad_request";
  if (s.key !== undefined && (typeof s.key !== "string" || !KEY_RE.test(s.key))) return "bad_request";
  return s.title !== undefined && !titleOk(s.title) ? "bad_request" : null;
}

/// Limite d'envois par adresse (classement et defi du jour) : chaque envoi valide compte, journal a part
/// (les parties remplacees ou non gardees disparaissent de `scores`, elles n'y seraient pas comptees).
async function limit(request, env, db, now) {
  const ip = await ipHash(request, env);
  const recent = await db
    .prepare(`SELECT SUM(created > ?2) AS hour, COUNT(*) AS day FROM submits WHERE ip = ?1 AND created > ?3`)
    .bind(ip, now - 3600, now - 86400)
    .first();
  if ((recent?.hour || 0) >= PER_HOUR || (recent?.day || 0) >= PER_DAY) return false;
  await db.prepare(`INSERT INTO submits (ip, created) VALUES (?1, ?2)`).bind(ip, now).run();
  return true;
}

/// Seules les meilleures parties verifiees de chaque pseudo (ou equipe) restent.
export function keepBest(db, map, name, players) {
  return db
    .prepare(
      `DELETE FROM scores WHERE id IN (
         SELECT id FROM (
           SELECT id, ROW_NUMBER() OVER (ORDER BY score DESC, created ASC, id ASC) AS rn
           FROM scores WHERE map = ?1 AND lower(name) = lower(?2) AND players = ?4 AND COALESCE(verified, 1) = 1
         ) WHERE rn > ?3)`
    )
    .bind(map, name, KEEP_PER_NAME, players);
}

/// 1.6.1 : rubis rouges de celui qui bat le record du monde d'un autre (stage ou Boss Rush, en solo ou en coop).
const RECORD_PRIZE = 5000000;
/// Premier record d'un classement encore vide : bien moins, pour ne pas pousser a la chasse aux classements sans record.
const FIRST_PRIZE = 1000000;

/// 1.6.1 : records du monde deja tenus a la sortie (table `champions`), payes une fois. {key} : ceux qui restent a payer, sans rien
/// changer ; {key, done: true} : le jeu les a credites et enregistres. Une reponse perdue ne fait donc rien perdre.
async function champions(request, env) {
  let b;
  try {
    b = JSON.parse(await request.text());
  } catch {
    return refuse("bad_request");
  }
  if (typeof b?.key !== "string" || !KEY_RE.test(b.key)) return refuse("bad_request");
  const kh = await sha(b.key);
  if (b.done === true) {
    await env.DB.prepare(`UPDATE champions SET claimed = 1 WHERE key_hash = ?1 AND claimed = 0`).bind(kh).run();
    return json({ ok: true });
  }
  const { results } = await env.DB.prepare(`SELECT map, players, amount FROM champions WHERE key_hash = ?1 AND claimed = 0 ORDER BY players, map`).bind(kh).all();
  return json({ ok: true, records: results });
}

async function submit(request, env) {
  if (!(request.headers.get("Content-Type") || "").startsWith("application/json")) return refuse("bad_request", 415);
  const text = await request.text();
  // 1.2.1 : 4 Ko (equipement de fin de partie), plus le replay
  if (text.length > 4096 + REPLAY_MAX) return refuse("bad_request", 413);
  let s;
  try {
    s = JSON.parse(text);
  } catch {
    return refuse("bad_request");
  }
  const err = check(s, env);
  if (err) return refuse(err, err === "old_version" ? 409 : 400);
  const rep = replayOf(s);
  if (rep === null) return refuse("bad_request");
  const name = shownName(s);
  const players = playersOf(s);
  const ip = await ipHash(request, env);
  const now = Math.floor(Date.now() / 1000);
  const db = env.DB;
  if (!(await limit(request, env, db, now))) return refuse("rate_limited", 429);
  const dup = await db
    .prepare(`SELECT id, key_hash FROM scores WHERE map = ?1 AND lower(name) = lower(?2) AND score = ?3 AND kills = ?4 AND abs(time - ?5) < 0.01 AND players = ?6`)
    .bind(s.map, name, s.score, s.kills, s.time, players)
    .first();
  // solo : cle du joueur (creee au premier envoi), pour renommer ses parties avec son profil
  const key = players === 1 ? s.key || hex(crypto.getRandomValues(new Uint8Array(16))) : "";
  const kh = key ? await sha(key) : "";
  // 1.5.1 : la meme partie renvoyee par son joueur (reponse perdue) ou par le reste de l'equipe (coop : chaque jeu
  // l'envoie) : meme reponse qu'au premier envoi, rien n'est ecrit ; avant, un refus, et pas de scene du record
  if (dup && players === 1 && dup.key_hash !== kh) return refuse("duplicate", 409);
  if (kh && !(await ownName(db, name, kh))) return refuse("name_taken", 409);
  // Partie qui ne resterait pas (le pseudo a deja KEEP_PER_NAME parties au moins aussi bonnes) :
  // rien n'est ecrit. Avant, elle etait inseree puis effacee aussitot, donc jamais comptee par la
  // limite d'envois : des envois sans fin de parties faibles faisaient autant d'ecritures en base.
  // 1.4.5 : seules les parties verifiees comptent (de faux scores en attente au nom d'une equipe, sans cle,
  // effacaient ses vraies parties) ; le tri se fait a la verification (`keepBest`).
  const kept = await db
    .prepare(`SELECT COUNT(*) AS n FROM scores WHERE map = ?1 AND lower(name) = lower(?2) AND score >= ?3 AND players = ?4 AND COALESCE(verified, 1) = 1`)
    .bind(s.map, name, s.score, players)
    .first();
  const writes = players === 1 && s.title !== undefined ? [saveTitle(db, name, s.title)] : [];
  const rid = rep ? hex(crypto.getRandomValues(new Uint8Array(8))) : null;
  if (!dup && (kept?.n || 0) < KEEP_PER_NAME) writes.push(
    ...(rid ? [db.prepare(`INSERT INTO replays (id, data, created) VALUES (?1, ?2, ?3)`).bind(rid, await pack(rep), now)] : []),
    db
      .prepare(
        `INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, title, players, key_hash, seals, build, replay, falls, parts, verified)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, 0)`
      )
      .bind(s.map, s.version, name, s.score, s.time, s.kills, s.level, s.bosses, s.won ? 1 : 0, s.character, s.difficulty, s.mult, ip, now, s.title || 0, players, kh,
        s.seals === undefined ? null : s.seals.join(","), buildOf(s.build) || null, rid, s.falls ?? null, partsOf(s)),
  );
  // 1.5.0 : record du monde ? (`record` : le jeu joue alors sa scene) La partie elle-meme attend sa verification.
  // Elle doit battre les parties verifiees et (1.5.1) celles du joueur encore en attente ; celles des autres en attente
  // ne comptent que si le classement n'a rien de verifie (un faux score ne prive personne de sa scene), et a egalite
  // jamais (coop : la meme partie envoyee par deux jeux au meme instant)
  const beaten = await db
    .prepare(
      `SELECT 1 FROM scores x WHERE x.map = ?1 AND x.players = ?2 AND x.score >= ?3 AND x.id != ?5
         AND (COALESCE(x.verified, 1) = 1 OR (x.score > ?3 AND ((?4 != '' AND x.key_hash = ?4)
           OR NOT EXISTS (SELECT 1 FROM scores o WHERE o.map = ?1 AND o.players = ?2 AND o.id != ?5 AND COALESCE(o.verified, 1) = 1)))) LIMIT 1`
    )
    .bind(s.map, players, s.score, kh, dup?.id ?? -1)
    .first();
  const record = !beaten;
  // 1.6.1 : le record d'un autre est battu : des rubis. Moins pour le premier record d'un classement, rien pour ameliorer le sien
  // (verifie, ou encore en attente) ; coop : une equipe des memes joueurs, dans n'importe quel ordre, est la meme
  let prize;
  if (record) {
    const top = await db
      .prepare(
        `SELECT name, key_hash FROM scores WHERE map = ?1 AND players = ?2 AND id != ?3
           AND (COALESCE(verified, 1) = 1 OR lower(name) = lower(?4) OR (?5 != '' AND key_hash = ?5)) ORDER BY score DESC, created ASC, id ASC LIMIT 1`
      )
      .bind(s.map, players, dup?.id ?? -1, name, kh)
      .first();
    const team = (n) => n.toLowerCase().split(TEAM_SEP).sort().join(TEAM_SEP);
    if (!top) prize = FIRST_PRIZE;
    else if (team(top.name) !== team(name) && !(kh && top.key_hash === kh)) prize = RECORD_PRIZE;
  }
  if (writes.length) await db.batch(writes);
  // place du pseudo dans le classement, dans le meme ordre que `board` (meilleure partie, puis la plus ancienne)
  const best = await db
    .prepare(`SELECT id, name, score, created FROM scores WHERE map = ?1 AND players = ?3 AND lower(name) = lower(?2) ORDER BY score DESC, created ASC, id ASC LIMIT 1`)
    .bind(s.map, name, players)
    .first();
  const rank = best ? await rankOf(db, s.map, players, best) : 1;
  await dropBoard(s.map, players);
  return json({ ok: true, rank, record, prize, key: key && !s.key ? key : undefined });
}

/// Nom valable pour les classements ? (memes regles que les parties envoyees)
function nameOk(n) {
  return typeof n === "string" && NAME_RE.test(n.trim()) && !blockedName(n.trim());
}

/// Profil renomme : toutes ses parties solo et du defi du jour prennent le nouveau nom.
async function rename(request, env) {
  let b;
  try {
    b = JSON.parse(await request.text());
  } catch {
    return refuse("bad_request");
  }
  if (typeof b?.key !== "string" || !KEY_RE.test(b.key)) return refuse("bad_request");
  if (!nameOk(b.name)) return refuse("bad_name");
  // 1.2.2 : cles d'autres appareils du meme profil (sauvegarde en ligne adoptee ou reunie)
  const old = b.old === undefined ? [] : b.old;
  if (!Array.isArray(old) || old.length > 8 || !old.every((k) => typeof k === "string" && KEY_RE.test(k))) return refuse("bad_request");
  // 1.5.3 : effet du pseudo choisi par le joueur (absent des jeux precedents)
  if (b.title !== undefined && !titleOk(b.title)) return refuse("bad_request");
  const db = env.DB;
  const now = Math.floor(Date.now() / 1000);
  if (!(await limit(request, env, db, now))) return refuse("rate_limited", 429);
  const kh = await sha(b.key);
  const olds = (await Promise.all(old.map(sha))).filter((h) => h !== kh);
  const name = b.name.trim();
  // ?1 : cle du profil, puis les anciennes cles a partir de ?from (D1 refuse un parametre en trop)
  const keys = (from) => ["?1", ...olds.map((_, i) => `?${i + from}`)].join(", ");
  const all = keys(3);
  // les pseudos des anciennes cles passent d'abord a la cle du profil
  if (olds.length) await db.prepare(`UPDATE names SET key_hash = ?1 WHERE key_hash IN (${keys(2)})`).bind(kh, ...olds).run();
  if (!(await ownName(db, name, kh))) return refuse("name_taken", 409);
  const maps = await db.prepare(`SELECT DISTINCT map FROM scores WHERE key_hash IN (${keys(2)}) AND players = 1`).bind(kh, ...olds).all();
  // ?2 : nouveau nom
  const bind = (s) => db.prepare(s).bind(kh, name, ...olds);
  await db.batch([
    // l'offrande suit le joueur sous son nouveau nom
    bind(
      `INSERT INTO titles (name, title)
       SELECT lower(?2), max(title) FROM titles
       WHERE name IN (SELECT lower(name) FROM scores WHERE key_hash IN (${all}) UNION SELECT lower(name) FROM daily WHERE key_hash IN (${all})
         UNION SELECT lower(name) FROM quests WHERE key_hash IN (${all})
         UNION SELECT lower(name) FROM daily_wait WHERE key_hash IN (${all}))
       HAVING max(title) IS NOT NULL
       ON CONFLICT (name) DO UPDATE SET title = max(title, excluded.title)`
    ),
    ...(b.title === undefined ? [] : [saveTitle(db, name, b.title)]),
    bind(`UPDATE scores SET name = ?2, key_hash = ?1 WHERE key_hash IN (${all}) AND players = 1`),
    // meme jour joue sur deux appareils : la ligne de l'autre cle reste a elle (cle primaire jour + cle)
    bind(`UPDATE OR IGNORE daily SET name = ?2, key_hash = ?1 WHERE key_hash IN (${all})`),
    bind(`UPDATE daily SET name = ?2 WHERE key_hash IN (${all})`),
    ...renameQuest(db, kh, name, olds),
    // 1.6.1 : records a payer, meme gagnes avec l'ancienne cle
    ...olds.map((h) => db.prepare(`UPDATE OR IGNORE champions SET key_hash = ?1 WHERE key_hash = ?2`).bind(kh, h)),
    bind(`UPDATE daily_wait SET name = ?2, key_hash = ?1 WHERE key_hash IN (${all})`),
    // l'ancien pseudo est libere (les autres appareils non lies qui le portent le gardent), son offrande
    // avec lui : celui qui le reprendrait n'en herite pas
    db
      .prepare(
        `DELETE FROM titles WHERE name IN (SELECT name FROM names WHERE key_hash = ?1 AND name != lower(?2))
           AND name NOT IN (SELECT name FROM names WHERE key_hash != ?1)`
      )
      .bind(kh, name),
    db.prepare(`DELETE FROM names WHERE key_hash = ?1 AND name != lower(?2)`).bind(kh, name),
  ]);
  await Promise.all(maps.results.map((r) => dropBoard(r.map, 1)));
  await Promise.all([forgetDaily(now), forgetQuest()]);
  return json({ ok: true });
}

/// Cron des verifications (wrangler.jsonc), distinct de celui du menage quotidien.
const VERIFY_CRON = "*/15 * * * *";

/// Menage quotidien (tache planifiee, wrangler.jsonc `triggers`) : fait a chaque envoi, il relisait des tables
/// entieres et depassait le quota gratuit de lignes lues de D1.
export async function cleanup(db, now) {
  // 1.4.1 : filet de securite sous la limite gratuite de D1 (500 Mo) : au-dela de 450 Mo, les parties apres la
  // 100e place de leur classement perdent leur replay (le score reste) ; l'alerte de 350 Mo previent avant.
  // Places du classement montre (une par pseudo) ; jamais les parties en attente (sans replay, plus verifiables) ni les
  // derniers records de l'ecran titre
  if ((await dbSize(db)) > 450e6) {
    await db.prepare(
      `UPDATE scores SET replay = NULL WHERE replay IS NOT NULL AND COALESCE(verified, 1) = 1
         AND id NOT IN (SELECT id FROM (SELECT id, ROW_NUMBER() OVER (PARTITION BY map, players ORDER BY score DESC, created ASC, id ASC) AS rk FROM (
           SELECT id, map, players, score, created, ROW_NUMBER() OVER (PARTITION BY map, players, lower(name) ORDER BY score DESC, created ASC, id ASC) AS rn
           FROM scores WHERE COALESCE(verified, 1) = 1
         ) WHERE rn = 1) WHERE rk <= 100)
         AND id NOT IN (SELECT id FROM scores WHERE record = 1 AND COALESCE(verified, 1) = 1 ORDER BY created DESC, id DESC LIMIT 5)`
    ).run();
  }
  await db.batch([
    db.prepare(`DELETE FROM submits WHERE created < ?1`).bind(now - 86400),
    // codes de liaison perimes : ils gardent la cle de la sauvegarde en clair
    db.prepare(`DELETE FROM links WHERE expires < ?1`).bind(now),
    // empreintes d'adresse effacees au bout de 30 jours, dans les sauvegardes en ligne et les parties refusees aussi
    db.prepare(`UPDATE scores SET ip = '' WHERE ip != '' AND created < ?1`).bind(now - 30 * 86400),
    db.prepare(`UPDATE saves SET ip = '' WHERE ip != '' AND created < ?1`).bind(now - 30 * 86400),
    db.prepare(`UPDATE rejected SET row = json_set(row, '$.ip', '') WHERE created < ?1 AND COALESCE(json_extract(row, '$.ip'), '') != ''`).bind(now - 30 * 86400),
    ...dropReplays(db, Math.floor(now / 86400)),
  ]);
}

export default {
  async scheduled(event, env) {
    // 1.4.1 : toutes les 15 min, verification des parties en attente (worker/verify.js) ; une fois par jour, le menage
    if (event?.cron === VERIFY_CRON) return void (await dispatchVerify(env));
    await cleanup(env.DB, Math.floor(Date.now() / 1000));
  },
  async fetch(request, env) {
    const url = new URL(request.url);
    // coop en ligne : salles (worker/room.js)
    if (url.pathname.startsWith("/api/coop/")) return coop(request, env, url);
    if (url.pathname === "/api/save" || url.pathname.startsWith("/api/save/")) {
      try {
        return await save(request, env, url, { json, refuse, ipHash, limit });
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname === "/api/daily" || url.pathname.startsWith("/api/daily/")) {
      try {
        const res = await daily(request, env, url, { json, refuse, ipHash, check, shownName, limit, buildOf, readBuild, partsOf, replayOf, REPLAY_MAX, meOf, inTeam, withMe });
        // 1.4.5 : defi et records du monde en une requete (ecran titre du jeu)
        if (!res.ok || url.pathname !== "/api/daily" || request.method !== "GET" || url.searchParams.get("records") !== "1") return res;
        const { records: list } = await (await records(env)).json();
        return json({ ...(await res.json()), records: list }, 200, { "Cache-Control": res.headers.get("Cache-Control") });
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname === "/api/verify" || url.pathname === "/api/verify/pending" || url.pathname === "/api/verify/stats" || url.pathname === "/api/verify/pack") {
      try {
        return await verify(request, env, url, { json, refuse });
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname === "/api/name" && request.method === "POST") {
      try {
        return await rename(request, env);
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname === "/api/quest") {
      try {
        return await quest(request, env, url, { json, refuse, limit, buildOf, readBuild, meOf, withMe, runnerCheck, prizes: { record: RECORD_PRIZE, first: FIRST_PRIZE } });
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname === "/api/champions" && request.method === "POST") return champions(request, env);
    if (url.pathname === "/api/legends" && request.method === "GET") {
      try {
        return await legends(env, meOf(url));
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname === "/api/tops" && request.method === "GET") {
      try {
        return await tops(env, url);
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname === "/api/records" && request.method === "GET") {
      try {
        return await records(env);
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname === "/api/replay" && request.method === "GET") {
      try {
        return await replay(env, url);
      } catch (e) {
        console.error(e);
        return refuse("server", 500);
      }
    }
    if (url.pathname !== "/api/scores") {
      if (url.pathname.startsWith("/api/")) return refuse("not_found", 404);
      return env.ASSETS.fetch(request);
    }
    try {
      if (request.method === "GET") return await board(request, env, url);
      if (request.method === "POST") return await submit(request, env);
      return refuse("method", 405);
    } catch (e) {
      console.error(e);
      return refuse("server", 500);
    }
  },
};

export { Room } from "./room.js";

// Pour les essais (node --test).
export { check, multAllowed, runAllowed, expectedScore, scoreParts, versionAllowed, blockedName, cmpVersion, nameOk, rankOf };
