// Essais du classement : node --test worker/test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { check, multAllowed, expectedScore, scoreParts, bossBonus, versionAllowed, blockedName, nameOk, tallyLegends, meOf, inTeam, withMe } from "./index.js";

const env = { LATEST: "0.6.0", STAGES: "hyrule_field,lost_woods" };
const base = {
  map: "hyrule_field", version: "0.6.0", name: "LINK", time: 600.5, kills: 2400, level: 42, bosses: 2,
  won: true, character: "link", difficulty: 1, mult: 1.35,
};
const run = (o = {}) => {
  const s = { ...base, ...o };
  s.score = o.score ?? expectedScore(s);
  return s;
};

test("partie normale acceptee", () => assert.equal(check(run(), env), null));
test("1.1.4 : score arrete a l'apparition du boss final, bonus de vitesse", () => {
  // meme calcul que le jeu (profile.rs, score_formula)
  assert.equal(expectedScore({ kills: 1400, time: 600, bosses: 2, won: true, mult: 2, bk: 1000, bt: 540, fast: 50 }), (10000 + 5400 + 2000 + 5000) * 3);
  // 1.2.3 : victoire sans chute ou avec une seule, par difficulte, ajoutee apres le multiplicateur (comme profile.rs)
  const won = { kills: 1400, time: 600, bosses: 2, won: true, mult: 2, bk: 1000, bt: 540, fast: 50, difficulty: 3 };
  assert.equal(expectedScore({ ...won, falls: 0 }), 67200 + 250000);
  assert.equal(expectedScore({ ...won, falls: 1 }), 67200 + 100000);
  assert.equal(expectedScore({ ...won, falls: 2 }), 67200);
  assert.equal(expectedScore({ ...won, falls: 0, difficulty: 0 }), 67200 + 50000);
  assert.equal(expectedScore({ ...won, falls: 1, difficulty: 1 }), 67200 + 40000);
  assert.equal(expectedScore({ ...won, falls: 0, difficulty: 2 }), 67200 + 150000);
  assert.equal(expectedScore({ ...won, won: false, falls: 0 }), (10000 + 5400 + 2000) * 3);
  // 1.3.3 : boss 2500 et victoire 15000 ; les versions precedentes gardent 1000 et 5000
  assert.equal(expectedScore({ ...won, version: "1.3.3" }), (10000 + 5400 + 5000 + 15000) * 3);
  assert.equal(expectedScore({ ...won, version: "1.3.2" }), 67200);
  assert.equal(check(run({ falls: -1 }), env), "bad_request");
  assert.equal(check(run({ falls: 0 }), env), null);
  assert.equal(check(run({ bk: 2000, bt: 540.2, fast: 26 }), env), null);
  assert.equal(check(run({ bk: 2000, bt: 540.2, fast: 0 }), env), null);
  assert.equal(check(run({ bk: 2000, bt: 540.2, fast: 27 }), env), "implausible");
  assert.equal(check(run({ bk: 2000, bt: 540.2, fast: 54 }), env), "implausible");
  assert.equal(check(run({ bk: 2401, bt: 540.2, fast: 6 }), env), "implausible");
  // 1.2.3 : bonus double (100 % a 12 %, de 8 en 8) ; les 1.2.2 gardent l'ancien
  const v3 = { version: "1.2.3", kw: 1, bk: 2000, bt: 540.2 }, e3 = { ...env, LATEST: "1.2.3" };
  assert.equal(check(run({ ...v3, fast: 100 }), e3), null);
  assert.equal(check(run({ ...v3, fast: 12 }), e3), null);
  assert.equal(check(run({ ...v3, fast: 46 }), e3), "implausible");
  assert.equal(check(run({ ...v3, fast: 4 }), e3), "implausible");
  assert.equal(check(run({ ...v3, version: "1.2.2", fast: 46 }), e3), null);
  assert.equal(check(run({ ...v3, version: "1.2.2", fast: 100 }), e3), "implausible");
  assert.equal(check(run({ bk: 2000, bt: 540.2 }), env), "bad_request");
  // score calcule sans tenir compte du boss : refuse
  const s = run({ bk: 2000, bt: 540.2, fast: 50 });
  s.score = expectedScore({ ...s, bk: undefined, bt: undefined, fast: undefined });
  assert.equal(check(s, env), "implausible");
});

test("score falsifie refuse", () => assert.equal(check(run({ score: 99999999 }), env), "implausible"));
test("score du jeu (f32) accepte", () => {
  // le jeu calcule avec un multiplicateur f32 : 1.35f32 = 1.35000002384...
  const s = run();
  s.score = Math.round((2400 * 10 + 600 * 10 + 2000 + 5000) * 1.3500000238418579);
  assert.equal(check(s, env), null);
});
test("multiplicateur au-dela du maximum du jeu refuse", () => {
  const e = { ...env, MAX_MULT: "4.05" };
  assert.equal(check(run({ mult: 4.05 }), e), null);
  // le jeu envoie un f32 : 4.05f32 = 4.0500001907...
  assert.equal(check(run({ mult: 4.050000190734863 }), e), null);
  assert.equal(check(run({ mult: 5.5 }), e), "implausible");
});
test("multiplicateur impossible pour la difficulte refuse", () => {
  const e = { ...env, MAX_MULT: "4.05", DIFF_MULTS: "0.75,1,1.35,1.8", SEAL_BONUSES: "0.25,0.25,0.25,0.2,0.3" };
  // Normal sans Sceau, Facile avec deux Sceaux, Heros avec tous (f32 du jeu)
  assert.equal(check(run({ difficulty: 1, mult: 1 }), e), null);
  assert.equal(multAllowed(0.75 * 1.5, 0, e), true);
  assert.equal(check(run({ difficulty: 3, mult: 4.050000190734863 }), e), null);
  // multiplicateur du Heros annonce en Facile
  assert.equal(check(run({ difficulty: 0, mult: 1.8 }), e), "implausible");
  assert.equal(check(run({ difficulty: 1, mult: 1.37 }), e), "implausible");
});
test("trop d'ennemis refuse", () => assert.equal(check(run({ kills: 600 * 61 }), env), "implausible"));
test("victoire trop rapide refusee", () => assert.equal(check(run({ time: 120 }), env), "implausible"));
test("pseudo invalide refuse", () => {
  assert.equal(check(run({ name: "" }), env), "bad_name");
  assert.equal(check(run({ name: "ABCDEFGHIJKLM" }), env), "bad_name");
  assert.equal(check(run({ name: "<script>" }), env), "bad_name");
  assert.equal(check(run({ name: "FuCk3r" }), env), "bad_name");
});
test("noms ordinaires acceptes", () => {
  for (const n of ["Grape", "Computer", "Peacock", "Conor", "Essex", "Unique", "Torpedo", "Montenegro"]) {
    assert.equal(blockedName(n), false, n);
  }
});
test("titre de la Grande Fee", () => {
  assert.equal(check(run({ title: 3 }), env), null);
  assert.equal(check(run({ title: 8 }), env), null);
  assert.equal(check(run({ title: 9 }), env), "bad_request");
  // 1.5.0 : prestige, 16 par triangle
  assert.equal(check(run({ title: 48 }), env), null);
  assert.equal(check(run({ title: 56 }), env), null);
  assert.equal(check(run({ title: 57 }), env), "bad_request");
  // 1.5.3 : Triforce rouge
  assert.equal(check(run({ title: 72 }), env), null);
  assert.equal(check(run({ title: 73 }), env), "bad_request");
  assert.equal(check(run({ title: 80 }), env), "bad_request");
  assert.equal(check(run({ title: "or" }), env), "bad_request");
});
test("stage inconnu refuse", () => assert.equal(check(run({ map: "arena_test" }), env), "bad_request"));
test("versions", () => {
  assert.equal(versionAllowed("0.6.0", "0.6.0"), true);
  assert.equal(versionAllowed("0.7.0", "0.6.0"), false);
  assert.equal(versionAllowed("0.5.1", "0.6.0"), true);
  assert.equal(versionAllowed("0.9.9", "1.0.0"), false);
  assert.equal(versionAllowed("1.0.0", "1.0.0"), true);
  assert.equal(check(run({ version: "0.9.0" }), { ...env, LATEST: "1.0.0" }), "old_version");
});

// 1.2 : bornes resserrees (partie forgee mais vraisemblable : 2 h et 432 000 ennemis passaient)
test("1.2 : duree, ennemis par seconde, boss final obligatoire, versions d'avant la 1.1.4", () => {
  const e = { ...env, LATEST: "1.2.0", MIN_VERSION: "1.1.4", FINAL_AT: "540" };
  const boss = { version: "1.2.0", kw: 1, bk: 2000, bt: 540.02, fast: 0 };
  assert.equal(check(run(boss), e), null);
  assert.equal(check(run({ ...boss, version: "1.1.3" }), e), "old_version");
  // plus de 20 min, plus de 30 ennemis par seconde
  assert.equal(check(run({ ...boss, time: 1201, bk: 2000 }), e), "implausible");
  assert.equal(check(run({ ...boss, kills: Math.ceil(600.5 * 30) + 1 }), e), "implausible");
  assert.equal(check(run({ ...boss, kills: Math.floor(600.5 * 30) }), e), null);
  // boss final passe sans ses champs, ou apparu trop tard
  assert.equal(check(run({ version: "1.2.0", kw: 1 }), e), "implausible");
  assert.equal(check(run({ version: "1.2.0", kw: 1, time: 530, won: false, bosses: 1 }), e), null);
  assert.equal(check(run({ ...boss, bt: 600 }), e), "implausible");
});

// 1.5.0 : Boss Rush : un temps, seulement pour une victoire, regles fixes
test("Boss Rush : temps, victoire et regles fixes", () => {
  const e = { LATEST: "1.5.0", STAGES: "hyrule_field,boss_rush", FINAL_AT: "570", MAX_MULT: "4.05", DIFF_MULTS: "0.6,1,1.6,2.5", DIFF_HP: "0.7,1,1.4,2", SEAL_BONUSES: "0.5", SEAL_HP: "1", SEAL_IDS: "seal_might" };
  const rush = (o = {}) => run({ map: "boss_rush", version: "1.5.0", time: 1267.46, bosses: 12, mult: 1, difficulty: 1, seals: [], kills: 6000, level: 60, ...o });
  assert.equal(expectedScore(rush()), 360000 - 126746);
  assert.equal(check(rush(), e), null);
  assert.equal(check(rush({ score: 360000 - 100000 }), e), "implausible");
  for (const o of [{ won: false }, { bosses: 11 }, { time: 600 }, { difficulty: 3 }, { mult: 2.5, difficulty: 3 }, { mult: 1.5, seals: ["seal_might"] }, { time: 3700 }])
    assert.equal(check(rush(o), e), "implausible", JSON.stringify(o));
  // les autres stages gardent leurs regles
  assert.equal(check(run({ version: "1.5.0", mult: 1, kw: 1, time: 1300 }), e), "implausible");
});

// 1.5.1 : rubis apres le multiplicateur, temps fixe d'une partie gagnee, instants exacts
test("1.5.1 : rubis, temps d'une victoire, instant de la mort du boss final", () => {
  const e = { LATEST: "1.5.1", STAGES: "hyrule_field,boss_rush", FINAL_AT: "570", MAX_MULT: "4.05", DIFF_MULTS: "0.6,1,1.6,2.5", DIFF_HP: "0.7,1,1.4,2", SEAL_BONUSES: "0.5", SEAL_HP: "1", SEAL_IDS: "seal_might" };
  const won = (o = {}) => run({ version: "1.5.1", kw: 1, mult: 1, bk: 2000, bt: 570, fast: 84, down: 582.35, rupees: 1234, falls: 2, seals: [], ...o });
  // meme partie et meme total que le jeu (profile.rs, rupees_and_won_time)
  assert.equal(expectedScore(won()), 40000 + 64400 + 12340);
  assert.equal(check(won(), e), null);
  assert.deepEqual([scoreParts(won()).time, scoreParts(won()).rupees, scoreParts(won()).down, scoreParts(won()).fight], [10000, 12340, 582.35, 12.35]);
  // perdue : 10 points par seconde, les rubis comptent aussi
  const lost = won({ won: false, time: 420.7, kills: 900, bosses: 1, level: 30, bk: undefined, bt: undefined, fast: undefined, down: undefined });
  assert.equal(expectedScore(lost), 18000 + 4200 + 5000 + 12340);
  assert.equal(check(lost, e), null);
  // version precedente : formule d'avant ; nouvelle version sans ses rubis : refusee
  assert.equal(scoreParts(won({ version: "1.5.0", rupees: undefined, down: undefined })).time, 5700);
  assert.equal(check(won({ rupees: undefined }), e), "bad_request");
  // 1.6.1 : part des fusions : dans le detail, sans changer le score
  assert.deepEqual([scoreParts(won({ fusions: 1000 })).fusions, scoreParts(won()).fusions], [10000, undefined]);
  assert.equal(expectedScore(won({ fusions: 1000 })), expectedScore(won()));
  for (const o of [{ fusions: -1 }, { fusions: 1235 }, { rupees: 9000, fusions: 6500 }]) assert.equal(check(won(o), e), "implausible", JSON.stringify(o));
  // 1.6.1 : combo et boss du milieu : multiplies, sans le bonus de vitesse du boss final ; jamais dans une version d'avant
  const e161 = { ...e, LATEST: "1.6.1" };
  const run161 = (o = {}) => won({ version: "1.6.1", combo: 3500, mid: 5.62, ...o });
  assert.deepEqual([scoreParts(run161()).combo, scoreParts(run161()).mid, scoreParts(run161()).mid_fight], [17500, bossBonus(run161().difficulty, 0)[0] * 1.84, 5.62]);
  assert.equal(expectedScore(run161({ mult: 5 })) - expectedScore(run161({ mult: 5, combo: undefined, mid: undefined })), (17500 + scoreParts(run161()).mid) * 5);
  assert.equal(scoreParts(run161({ mid: 60 })).mid, 0);
  assert.equal(check(run161(), e161), null);
  for (const o of [{ combo: 4001 }, { combo: -1 }, { mid: -1 }, { mid: 400 }, { version: "1.6.0" }]) assert.equal(check(run161(o), e161), "implausible", JSON.stringify(o));
  for (const o of [{ rupees: -1 }, { rupees: 2400 * 30 + 20001 }, { down: 560 }, { down: 601 }]) assert.equal(check(won(o), e), "implausible", JSON.stringify(o));
  // 1.5.2 : mini-boss : ses points apres le multiplicateur ; jamais avant 7:00, ni au Boss Rush, ni en 1.5.1
  const guest = (o = {}) => won({ version: "1.5.2", guest: true, ...o });
  for (const [map, n] of [["desert", 25000], ["swamp", 50000], ["ice_lake", 100000], ["pyramid", 150000], ["pyramid_wtf", 676767], ["mc_melari_mine", 60000], ["mc_castor_wilds", 110000], ["mc_wind_ruins", 110000], ["mc_dark_castle", 160000]]) {
    assert.equal(expectedScore(guest({ map, mult: 2 })), expectedScore(won({ map, mult: 2 })) + n);
    assert.equal(scoreParts(guest({ map })).guest, n);
  }
  assert.equal(check(guest(), { ...e, LATEST: "1.5.2" }), null);
  assert.equal(check(guest({ guest: false }), { ...e, LATEST: "1.5.2" }), null);
  assert.equal(check(guest({ guest: 3 }), { ...e, LATEST: "1.5.2" }), "bad_request");
  for (const o of [{ version: "1.5.1" }, { won: false, time: 400, kills: 900, bosses: 1, level: 30, bk: undefined, bt: undefined, fast: undefined, down: undefined }])
    assert.equal(check(guest(o), { ...e, LATEST: "1.5.2" }), "implausible", JSON.stringify(o));
  // Boss Rush : instant de la mort de chaque boss, espaces d'au moins 60 s, le dernier est le temps
  const marks = [104.5, ...Array.from({ length: 11 }, (_, k) => 200 + k * 70)];
  const rush = (o = {}) => run({ map: "boss_rush", version: "1.5.1", time: 900, bosses: 12, mult: 1, seals: [], kills: 6000, level: 60, marks, ...o });
  assert.equal(check(rush(), e), null);
  for (const o of [{ marks: undefined }, { marks: marks.slice(1) }, { time: 901 }, { marks: marks.map((t, k) => (k === 3 ? t - 20 : t)) }]) assert.equal(check(rush(o), e), "implausible", JSON.stringify(o));
});

// 0.9 : chaque ennemi vaut 10 x son poids de vie (difficulte, Sceau de la Force)
const env9 = {
  LATEST: "0.9.0", STAGES: "hyrule_field,lost_woods", MAX_MULT: "4.05", DIFF_MULTS: "0.75,1,1.35,1.8",
  SEAL_BONUSES: "0.25,0.25,0.25,0.2,0.3", DIFF_HP: "0.7,1.0,1.4,2.0", SEAL_HP: "1.5,1,1,1,1",
};
test("poids de vie : partie 0.9 acceptee, calcul entier comme le jeu", () => {
  assert.equal(check(run({ version: "0.9.0", difficulty: 2, mult: 1.35, kw: 1.4 }), env9), null);
  // Heros + Sceau de la Force, valeurs f32 du jeu : 2 x 1,5 = 2,9999998
  assert.equal(check(run({ version: "0.9.0", difficulty: 3, mult: 2.25, kw: 2.9999998 }), env9), null);
  assert.equal(expectedScore({ kills: 101, time: 0, bosses: 0, won: false, mult: 1, kw: 2.9999998 }), 3030);
  assert.equal(expectedScore({ kills: 100, time: 0, bosses: 0, won: false, mult: 1, kw: 0.7 }), 700);
});
test("poids de vie : absent apres la 0.8.0 refuse, accepte avant", () => {
  assert.equal(check(run({ version: "0.9.0", difficulty: 1, mult: 1 }), env9), "bad_request");
  assert.equal(check(run({ version: "0.8.0", difficulty: 1, mult: 1 }), env9), null);
});
test("poids de vie impossible refuse", () => {
  // Facile qui annonce la vie du Heros
  assert.equal(check(run({ version: "0.9.0", difficulty: 0, mult: 0.75, kw: 2 }), env9), "implausible");
  // Sceau de la Force dans le poids mais pas dans le multiplicateur
  assert.equal(check(run({ version: "0.9.0", difficulty: 1, mult: 1, kw: 1.5 }), env9), "implausible");
  // meme Sceau compte des deux cotes : accepte
  assert.equal(check(run({ version: "0.9.0", difficulty: 1, mult: 1.25, kw: 1.5 }), env9), null);
});

// ---------------------------------------------------------------------------------------------
// Salle de coop (worker/room.js) avec des sockets factices

import { Room } from "./room.js";

class FakeSocket {
  constructor() {
    this.sent = [];
    this.readyState = 1;
    this.att = null;
  }
  send(m) {
    this.sent.push(m);
  }
  close() {
    this.readyState = 3;
  }
  serializeAttachment(a) {
    this.att = structuredClone(a);
  }
  deserializeAttachment() {
    return this.att;
  }
}

function fakeRoom() {
  const socks = [];
  const store = new Map();
  const ctx = {
    getWebSockets: () => socks,
    acceptWebSocket: (ws) => socks.push(ws),
    storage: {
      get: async (k) => store.get(k),
      put: async (k, v) => store.set(k, v),
      delete: async (k) => store.delete(k),
      deleteAll: async () => store.clear(),
    },
  };
  globalThis.WebSocketPair = class {
    constructor() {
      this.a = new FakeSocket();
      this.b = new FakeSocket();
      return { 0: this.a, 1: this.b };
    }
  };
  const room = new Room(ctx, {});
  // la reponse 101 n'existe pas hors de Cloudflare : la socket cote salle suffit
  const join = async (create, v = "0.9.0") => {
    const before = socks.length;
    try {
      await room.fetch(new Request(`https://x/api/coop/ABCD?room=ABCD&v=${v}&create=${create ? 1 : 0}`));
    } catch {
      // Response 101 refusee par node : sans importance
    }
    return socks.length > before ? socks[socks.length - 1] : null;
  };
  return { room, socks, join };
}

const parse = (m) => [m.slice(0, m.indexOf(" ")), JSON.parse(m.slice(m.indexOf(" ") + 1))];

test("salle : places, relais, depart", async () => {
  const { room, join } = fakeRoom();
  const a = await join(true);
  assert.deepEqual(parse(a.sent[0]), ["S", { t: "hello", slot: 0, room: "ABCD", peers: [] }]);
  const b = await join(false);
  assert.deepEqual(parse(b.sent[0])[1].peers, [0]);
  assert.equal(parse(b.sent[0])[1].slot, 1);
  assert.deepEqual(parse(a.sent[1]), ["S", { t: "join", s: 1 }]);
  await room.webSocketMessage(b, '{"t":"in","k":5,"i":[1,2]}');
  assert.equal(a.sent[2], '1 {"t":"in","k":5,"i":[1,2]}');
  assert.equal(b.sent.length, 1, "pas de renvoi a l'expediteur");
  // la partie est lancee : plus d'arrivee
  await room.webSocketMessage(a, '{"t":"start","seed":1}');
  const c = await join(false);
  assert.deepEqual(parse(c.sent[0])[1], { t: "error", e: "started" });
  await room.webSocketMessage(a, '{"t":"lobby"}');
  // b part : a est prevenu, sa place se libere
  b.readyState = 3;
  await room.webSocketClose(b, 1000);
  assert.deepEqual(parse(a.sent[a.sent.length - 1]), ["S", { t: "leave", s: 1 }]);
});

test("salle : refus (code inconnu, autre version, pleine)", async () => {
  let r = fakeRoom();
  const x = await r.join(false);
  assert.deepEqual(parse(x.sent[0])[1], { t: "error", e: "no_room" });
  r = fakeRoom();
  await r.join(true);
  const v = await r.join(false, "0.8.0");
  assert.deepEqual(parse(v.sent[0])[1], { t: "error", e: "version" });
  r = fakeRoom();
  for (let k = 0; k < 4; k++) await r.join(k === 0);
  // les sockets refusees restent dans la liste factice : on ne garde que les 4 premieres
  r.socks.splice(4);
  const full = await r.join(false);
  assert.deepEqual(parse(full.sent[0])[1], { t: "error", e: "full" });
});

test("salle : un joueur qui inonde est deconnecte", async () => {
  const { room, join } = fakeRoom();
  const a = await join(true);
  const b = await join(false);
  for (let k = 0; k < 130; k++) await room.webSocketMessage(b, '{"t":"in","k":1,"i":[0]}');
  assert.equal(b.readyState, 3);
  assert.ok(a.sent.some((m) => m === 'S {"t":"leave","s":1}'));
});

test("coop : equipe acceptee, un classement par nombre de joueurs", () => {
  const team = { players: 3, team: ["LINK", "Zelda", "Impa"], character: "link,zelda,link", kills: 2400 * 2 };
  assert.equal(check(run(team), env), null);
  // une equipe tue plus : la limite suit le nombre de joueurs
  assert.equal(check(run({ ...team, kills: 600 * 31 * 2 }), env), null);
  assert.equal(check(run({ ...team, kills: 600 * 31 * 3 }), env), "implausible");
});
test("coop : equipe mal formee refusee", () => {
  assert.equal(check(run({ players: 2, team: ["LINK"], character: "link,link" }), env), "bad_name");
  assert.equal(check(run({ players: 2, team: ["LINK", "FuCk3r"], character: "link,link" }), env), "bad_name");
  assert.equal(check(run({ players: 2, team: ["LINK", "Zelda"], character: "link" }), env), "bad_request");
  assert.equal(check(run({ players: 5, team: ["A", "B", "C", "D", "E"], character: "a,b,c,d,e" }), env), "bad_request");
  // solo : un seul personnage
  assert.equal(check(run({ character: "link,zelda" }), env), "bad_request");
});

// Sauvegarde en ligne (worker/save.js)
import { linkCode, validData, LINK_CHARS, LINK_LEN } from "./save.js";
test("code de liaison : 6 lettres sans ambiguite", () => {
  for (let i = 0; i < 200; i++) {
    const c = linkCode();
    assert.equal(c.length, LINK_LEN);
    assert.ok([...c].every((ch) => LINK_CHARS.includes(ch)), c);
  }
});
test("sauvegarde : seul un code d'export raisonnable est garde", () => {
  assert.ok(validData("ASTP1:" + "QUJD".repeat(1000)));
  assert.ok(!validData("hello"));
  assert.ok(!validData("ASTP1:a b"));
  assert.ok(!validData({ data: "ASTP1:x" }));
  assert.ok(!validData("ASTP1:" + "a".repeat(300 * 1024)));
});

test("1.0 : bareme de score des defis, l'ancien refuse", () => {
  const e = { DIFF_MULTS: "0.6,1,1.6,2.5", SEAL_BONUSES: "0.5,0.5,0.5,0.4,0.6" };
  assert.equal(multAllowed(2.5 * 3.5, 3, e), true);
  assert.equal(multAllowed(1.6 * 1.5, 2, e), true);
  assert.equal(multAllowed(1.6 * 1.25, 2, e), false);
  assert.equal(multAllowed(1.35 * 1.25, 2, e), false);
});

// ---- 1.1.1 : nom du profil (renommage) et cle du joueur
test("renommage : memes regles de nom que les parties envoyees", () => {
  assert.equal(nameOk("ZELDA"), true);
  assert.equal(nameOk(" Link "), true);
  assert.equal(nameOk(""), false);
  assert.equal(nameOk("ABCDEFGHIJKLM"), false);
  assert.equal(nameOk("<b>"), false);
  assert.equal(nameOk(42), false);
});

// ---- 1.1.1 : defi du jour
import { pick, closed, reward, dailyCheck, dailySeals, DAY, GRACE } from "./daily.js";
import { ROSTER } from "./roster.js";

test("defi du jour : meme defi pour un jour, autre le lendemain, personnage public", () => {
  const st = ["hyrule_field", "desert", "lost_woods"];
  assert.deepEqual(pick(20000, st), pick(20000, st));
  const days = Array.from({ length: 30 }, (_, k) => pick(20000 + k, st));
  assert.ok(new Set(days.map((d) => d.character)).size > 20);
  assert.ok(days.every((d) => st.includes(d.map) && ROSTER.includes(d.character)));
  assert.ok(!ROSTER.includes("triforce_trophy"));
  // Sceaux du jour : jamais celui du hasard (aucun bonus de score) ; de 1 a tous, sans doublon
  const env = { SEAL_IDS: "seal_might,seal_swarm,seal_fury,seal_haste,seal_famine,seal_chance", SEAL_BONUSES: "0.5,0.5,0.5,0.4,0.6,0.0" };
  const seals = dailySeals(env);
  assert.deepEqual(seals, ["seal_might", "seal_swarm", "seal_fury", "seal_haste", "seal_famine"]);
  const picked = Array.from({ length: 200 }, (_, k) => pick(20000 + k, st, ROSTER, seals).seals.split(","));
  assert.ok(picked.every((p) => p.length >= 1 && p.length <= 5 && new Set(p).size === p.length && p.every((s) => seals.includes(s))));
  assert.deepEqual([...new Set(picked.map((p) => p.length))].sort(), [1, 2, 3, 4, 5]);
  assert.deepEqual([...new Set(picked.flat())].sort(), [...seals].sort());
  // 1.4.2 : Difficile ou Heros, les deux sortent
  const diffs = Array.from({ length: 60 }, (_, k) => pick(20000 + k, st).difficulty);
  assert.deepEqual([...new Set(diffs)].sort(), [2, 3]);
});
test("defi du jour : recompenses (podium ou participation) et jour fige apres la grace", () => {
  assert.deepEqual([1, 2, 3, 4, 90].map(reward), [1000000, 500000, 250000, 100000, 100000]);
  assert.equal(closed(100, 101 * DAY + GRACE - 1), false);
  assert.equal(closed(100, 101 * DAY + GRACE), true);
});
test("defi du jour : partie valable seulement pour le defi, en Heros avec le Sceau du jour, apres 3 min", () => {
  const e = { DIFF_MULTS: "0.6,1.0,1.6,2.5", DIFF_HP: "0.7,1.0,1.4,2.0", SEAL_IDS: "seal_might,seal_fury", SEAL_BONUSES: "0.5,0.5", SEAL_HP: "1.5,1" };
  const def = { map: "desert", character: "zelda", seals: "seal_might" };
  const now = 100 * DAY + 5000;
  const ok = { day: 100, map: "desert", character: "zelda", difficulty: 3, mult: 3.75, kw: 3, time: 200 };
  assert.equal(dailyCheck(ok, def, now, e), null);
  assert.equal(dailyCheck({ ...ok, key: "0123456789abcdef0123456789abcdef" }, def, now, e), null);
  assert.equal(dailyCheck({ ...ok, key: "x" }, def, now, e), "bad_request");
  assert.equal(dailyCheck({ ...ok, time: 179 }, def, now, e), "too_short");
  assert.equal(dailyCheck({ ...ok, character: "link" }, def, now, e), "daily_over");
  assert.equal(dailyCheck({ ...ok, difficulty: 1, mult: 1, kw: 1 }, def, now, e), "implausible");
  assert.equal(dailyCheck({ ...ok, mult: 2.5, kw: 2 }, def, now, e), "implausible");
  // autre Sceau que celui du jour (meme bonus de score, autre vie des ennemis)
  assert.equal(dailyCheck({ ...ok, kw: 2 }, def, now, e), "implausible");
  assert.equal(dailyCheck({ ...ok, mult: 2.5, kw: 2 }, { ...def, seals: "seal_fury" }, now, e), "implausible");
  assert.equal(dailyCheck({ ...ok, kw: 2 }, { ...def, seals: "seal_fury" }, now, e), null);
  // deux Sceaux : bonus additionnes, vies multipliees
  assert.equal(dailyCheck({ ...ok, mult: 5, kw: 3 }, { ...def, seals: "seal_might,seal_fury" }, now, e), null);
  // 1.4.2 : jour en Difficile : la partie doit l'etre aussi, avec ses multiplicateurs (jour sans difficulte : Heros)
  const hard = { ...def, difficulty: 2 };
  assert.equal(dailyCheck({ ...ok, difficulty: 2, mult: 1.6 * 1.5, kw: 1.4 * 1.5 }, hard, now, e), null);
  assert.equal(dailyCheck(ok, hard, now, e), "implausible");
  assert.equal(dailyCheck(ok, { ...def, difficulty: null }, now, e), null);
  assert.equal(dailyCheck(ok, { ...def, seals: "seal_might,seal_fury" }, now, e), "implausible");
  // la veille : acceptee pendant la grace seulement
  assert.equal(dailyCheck({ ...ok, day: 99 }, def, now, e), null);
  assert.equal(dailyCheck({ ...ok, day: 99 }, def, 100 * DAY + GRACE, e), "daily_over");
  assert.equal(dailyCheck({ ...ok, day: 101 }, def, now, e), "daily_over");
});

test("code de liaison : essais limites par adresse (pas de recherche en masse)", async () => {
  const { save } = await import("./save.js");
  const json = (body, status = 200) => ({ body, status });
  const refuse = (error, status = 400) => json({ ok: false, error }, status);
  const db = { prepare: () => assert.fail("la base ne doit pas etre lue au-dela de la limite") };
  const url = new URL("https://x/api/save/link/ABCDEF");
  const r = await save(new Request(url, { method: "POST" }), { DB: db }, url, { json, refuse, ipHash: async () => "ip", limit: async () => false });
  assert.deepEqual([r.status, r.body.error], [429, "rate_limited"]);
});

test("sauvegarde en ligne : un envoi parti d'une version depassee est refuse avec la sauvegarde du serveur", async () => {
  const { save } = await import("./save.js");
  const json = (body, status = 200) => ({ body, status });
  const refuse = (error, status = 400) => json({ ok: false, error }, status);
  const key = "0123456789abcdef0123456789abcdef";
  const keyHash = [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(key)))]
    .map((x) => x.toString(16).padStart(2, "0"))
    .join("");
  // base factice : une seule sauvegarde, en version 3 (un autre appareil a deja envoye)
  const row = { id: "0123456789abcdef", key_hash: keyHash, rev: 3, data: "ASTP1:serveur" };
  const db = {
    prepare: (sql) => ({
      bind: (...a) => ({
        first: async () => {
          if (sql.startsWith("SELECT")) return { ...row };
          const base = a[3];
          if (base !== null && base !== row.rev) return null;
          Object.assign(row, { data: a[1], rev: row.rev + 1 });
          return { rev: row.rev };
        },
      }),
    }),
  };
  const put = (body) => {
    const url = new URL(`https://x/api/save/${row.id}`);
    const req = new Request(url, { method: "PUT", headers: { "X-Save-Key": key }, body: JSON.stringify(body) });
    return save(req, { DB: db }, url, { json, refuse, ipHash: async () => "ip", limit: async () => true });
  };
  const stale = await put({ data: "ASTP1:ici", base: 2 });
  assert.deepEqual([stale.status, stale.body.error, stale.body.rev, stale.body.data], [409, "conflict", 3, "ASTP1:serveur"]);
  assert.equal(row.data, "ASTP1:serveur");
  const merged = await put({ data: "ASTP1:reunie", base: 3 });
  assert.deepEqual([merged.status, merged.body.rev, row.data], [200, 4, "ASTP1:reunie"]);
  // jeu d'avant la 1.2 (pas de base) : remplace comme avant
  const old = await put({ data: "ASTP1:ancien" });
  assert.deepEqual([old.status, old.body.rev, row.data], [200, 5, "ASTP1:ancien"]);
});

// 1.2.1 : Sceaux annonces et equipement de fin de partie
import { sealsOk, buildOf, readBuild } from "./index.js";

test("sealsOk : les Sceaux expliquent le multiplicateur et le poids de vie", () => {
  const e = {
    DIFF_MULTS: "0.6,1.0,1.6,2.5", DIFF_HP: "0.7,1.0,1.4,2.0",
    SEAL_IDS: "seal_might,seal_swarm,seal_fury,seal_haste,seal_famine,seal_chance",
    SEAL_BONUSES: "0.5,0.5,0.5,0.4,0.6,0.0", SEAL_HP: "1.3,1,1,1,1,1",
  };
  const all5 = ["seal_might", "seal_swarm", "seal_fury", "seal_haste", "seal_famine"];
  assert.ok(sealsOk({ difficulty: 3, mult: 8.75, kw: 2.6, seals: all5 }, e));
  assert.ok(sealsOk({ difficulty: 3, mult: 8.75, kw: 2.6, seals: [...all5, "seal_chance"] }, e));
  assert.ok(sealsOk({ difficulty: 1, mult: 1, kw: 1, seals: [] }, e));
  assert.ok(sealsOk({ difficulty: 1, mult: 1, kw: 1 }, e), "parties sans Sceaux annonces (avant 1.2.1)");
  // Sceaux qui ne collent pas au multiplicateur, au poids de vie, doublons, inconnus
  assert.ok(!sealsOk({ difficulty: 3, mult: 8.75, kw: 2.6, seals: ["seal_might"] }, e));
  assert.ok(!sealsOk({ difficulty: 1, mult: 1.5, kw: 1, seals: ["seal_might"] }, e), "Puissance : vie x1.3");
  assert.ok(sealsOk({ difficulty: 1, mult: 1.5, kw: 1, seals: ["seal_swarm"] }, e));
  assert.ok(!sealsOk({ difficulty: 1, mult: 2, kw: 1, seals: ["seal_swarm", "seal_swarm"] }, e));
  assert.ok(!sealsOk({ difficulty: 1, mult: 1, kw: 1, seals: ["seal_nope"] }, e));
  assert.ok(!sealsOk({ difficulty: 1, mult: 1, kw: 1, seals: "seal_might" }, e));
});

test("buildOf : forme stricte, relue telle quelle", () => {
  const b = { weapons: [["sword", 8], ["great_flight", 1]], items: [["cucco", 5]], relics: ["relic_fire"], skin: "link_red" };
  const kept = buildOf(b);
  assert.deepEqual(readBuild(kept), b);
  assert.equal(buildOf(undefined), "");
  assert.equal(readBuild(""), null);
  assert.equal(readBuild(null), null);
  assert.equal(buildOf([]), null);
  assert.equal(buildOf({ weapons: [["Sword!", 1]] }), null);
  assert.equal(buildOf({ weapons: [["sword", 0]] }), null);
  assert.equal(buildOf({ weapons: Array(13).fill(["sword", 1]) }), null);
  assert.equal(buildOf({ relics: [1] }), null);
  assert.equal(buildOf({ skin: "<script>" }), null);
  assert.deepEqual(readBuild(buildOf({})), { weapons: [], items: [], relics: [], skin: "" });
});

import { replayOf } from "./index.js";
import { questCheck } from "./quest.js";
import { dispatchVerify } from "./verify.js";

test("replayOf : replay solo de la meme partie, taille bornee", () => {
  const rep = (o = {}) => JSON.stringify({ format: 1, version: "1.2.1", map: "hyrule_field", character: "link", input_z: "eJw=", acts: [], ...o });
  const s = (replay, o = {}) => ({ map: "hyrule_field", character: "link", version: "1.2.1", replay, ...o });
  assert.equal(replayOf(s(undefined)), "");
  assert.equal(replayOf(s(rep())), rep());
  assert.equal(replayOf(s(rep({ map: "lost_woods" }))), null, "autre stage");
  assert.equal(replayOf(s(rep({ character: "zelda" }))), null, "autre personnage");
  assert.equal(replayOf(s(rep({ version: "1.2.0" }))), null, "autre version");
  assert.equal(replayOf(s(rep(), { players: 2, team: ["A", "B"] })), null, "coop sans ses heros");
  // 1.4.1 : coop : les personnages de l'equipe, dans l'ordre des heros (l'hote d'abord)
  const team = rep({ coop: { heroes: [{ character: "link" }, { character: "zelda" }] } });
  const duo = { players: 2, team: ["A", "B"], character: "link,zelda" };
  assert.equal(replayOf(s(team, duo)), team);
  assert.equal(replayOf(s(team, { ...duo, character: "zelda,link" })), null, "autre ordre");
  assert.equal(replayOf(s(team, { ...duo, players: 3, team: ["A", "B", "C"], character: "link,zelda,link" })), null, "autre equipe");
  assert.equal(replayOf(s(team)), null, "replay de coop pour une partie solo");
  assert.equal(replayOf(s("{oops")), null);
  assert.equal(replayOf(s(42)), null);
  assert.equal(replayOf(s(rep({ input_z: 3 }))), null);
  assert.equal(replayOf(s(rep({ god: true }))), null, "invincible");
  assert.equal(replayOf(s(rep({ give: ["bow"] }))), null, "objets donnes");
  assert.equal(replayOf(s(rep({ god: false, give: [] }))), rep({ god: false, give: [] }));
  assert.equal(replayOf(s(rep({ pad: "x".repeat(400000) }))), null, "trop gros");
});

// 1.2.2 : renommage avec les cles d'autres appareils, sur une vraie base SQLite en memoire (meme
// interface que D1 : prepare/bind/all/first/run/batch ; un parametre en trop est refuse, comme D1)
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
import worker from "./index.js";
import { sha } from "./daily.js";
import { pack, unpack } from "./replays.js";
import { dropReplays, cleanup } from "./index.js";

/// 1.4.1 : le verificateur confirme toutes les parties en attente (leur replay redonne le score).
async function verifyAll(env) {
  const auth = { Authorization: `Bearer ${env.VERIFY_KEY}`, "Content-Type": "application/json" };
  for (const r of env.DB.raw.prepare(`SELECT id FROM scores WHERE verified = 0 ORDER BY id`).all()) {
    const res = await worker.fetch(new Request("http://x/api/verify", { method: "POST", headers: auth, body: JSON.stringify({ table: "scores", id: r.id, ok: true, got: null }) }), env);
    assert.equal(res.status, 200, await res.clone().text());
  }
}

function fakeD1() {
  const db = new DatabaseSync(":memory:");
  db.exec(readFileSync(new URL("./schema.sql", import.meta.url), "utf8"));
  const stmt = (sql, args = []) => ({
    // D1 refuse `undefined`
    bind: (...a) => (assert.ok(!a.includes(undefined), sql), stmt(sql, a)),
    exec() {
      const s = db.prepare(sql);
      return /^\s*(SELECT|WITH)|RETURNING/i.test(sql) ? { results: s.all(...args) } : (s.run(...args), { results: [] });
    },
    async all() { return this.exec(); },
    async first() { return this.exec().results[0] ?? null; },
    async run() { return { ...this.exec(), meta: { size_after: out.size ?? null } }; },
  });
  const out = {
    raw: db,
    prepare: (sql) => stmt(sql),
    async batch(list) {
      db.exec("BEGIN");
      try {
        const out = list.map((s) => s.exec());
        db.exec("COMMIT");
        return out;
      } catch (e) {
        db.exec("ROLLBACK");
        throw e;
      }
    },
  };
  return out;
}

test("renommage : les parties et le pseudo des anciennes cles rejoignent le profil", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const [a, b] = ["a".repeat(32), "b".repeat(32)];
  const [ha, hb] = [await sha(a), await sha(b)];
  const row = (map, name, kh) =>
    DB.raw.prepare(`INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, key_hash)
      VALUES (?, '1.2.1', ?, 100, 300, 50, 10, 0, 0, 'link', 1, 1, 'x', 1, ?)`).run(map, name, kh);
  row("desert", "Poop", ha);
  row("swamp", "Poop", hb);
  DB.raw.prepare(`INSERT INTO names (name, key_hash) VALUES ('poop', ?)`).run(hb);
  DB.raw.prepare(`INSERT INTO titles (name, title) VALUES ('poop', 3)`).run();
  // meme jour du defi joue sur les deux appareils
  for (const kh of [ha, hb]) DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created) VALUES (7, ?, 'Poop', 1, 200, 1, 0, 1)`).run(kh);
  const call = (body) =>
    worker.fetch(new Request("http://x/api/name", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) }), { DB });
  // sans l'ancienne cle : seul le profil est renomme
  let r = await call({ key: a, name: "Holy C" });
  assert.equal(r.status, 200, await r.clone().text());
  assert.deepEqual(DB.raw.prepare(`SELECT map, name FROM scores ORDER BY map`).all().map((x) => `${x.map}:${x.name}`), ["desert:Holy C", "swamp:Poop"]);
  // avec : toutes les parties et le jour du defi, sous la cle du profil ; ancien pseudo libere, offrande gardee
  r = await call({ key: a, name: "Holy C", old: [b] });
  assert.equal(r.status, 200, await r.clone().text());
  assert.deepEqual(DB.raw.prepare(`SELECT DISTINCT name, key_hash FROM scores`).all().map((x) => [x.name, x.key_hash]), [["Holy C", ha]]);
  assert.deepEqual(DB.raw.prepare(`SELECT name FROM daily`).all().map((x) => x.name), ["Holy C", "Holy C"]);
  assert.deepEqual(DB.raw.prepare(`SELECT name, key_hash FROM names`).all().map((x) => [x.name, x.key_hash]), [["holy c", ha]]);
  assert.equal(DB.raw.prepare(`SELECT title FROM titles WHERE name = 'holy c'`).get().title, 3);
  // l'offrande ne reste pas au pseudo libere (qui le reprendrait en heriterait)
  assert.deepEqual(DB.raw.prepare(`SELECT name FROM titles`).all().map((x) => x.name), ["holy c"]);
  // 1.5.3 : effet choisi par le joueur : il remplace le precedent, meme plus petit, jusqu'au nom simple ; visible au classement
  const shown = async () => (await (await worker.fetch(new Request("http://x/api/scores?map=desert"), { DB })).json()).scores[0].title;
  DB.raw.prepare(`UPDATE scores SET title = 3`).run();
  for (const title of [8, 2, 0, 16 + 5]) {
    assert.equal((await call({ key: a, name: "Holy C", title })).status, 200);
    assert.equal(await shown(), title);
  }
  for (const title of [9, -1, 80, "2"]) assert.equal((await call({ key: a, name: "Holy C", title })).status, 400);
  // un autre joueur ne change pas l'effet de ce pseudo
  assert.equal((await call({ key: "c".repeat(32), name: "Holy C", title: 1 })).status, 409);
  assert.equal(await shown(), 16 + 5);
  // cles mal formees : refusees
  assert.equal((await call({ key: a, name: "Holy C", old: ["zz"] })).status, 400);
});

// 1.2.3 : detail du score garde a l'envoi, relu dans le classement (fenetre de la partie)
test("detail du score : envoye, garde, relu dans le classement", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.2.3", STAGES: "hyrule_field", VERIFY_KEY: "k" };
  const s = { ...base, version: "1.2.3", kw: 1, bk: 2000, bt: 540.2, fast: 92, falls: 0 };
  s.score = expectedScore(s);
  const p = scoreParts(s);
  // base : Normal (difficulte 1)
  assert.deepEqual(p, { kills: 20000, time: 5400, bosses: 2000, won: 5000, fast: 92, clean: 100000, mult: 1.35 });
  assert.equal(Math.round(Math.floor(((20000 + 5400 + 2000 + 5000) * 192) / 100) * 1.35) + 100000, s.score);
  const post = await worker.fetch(new Request("http://x/api/scores", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(s) }), env);
  assert.equal(post.status, 200, await post.clone().text());
  // 1.4.1 : cachee jusqu'a la verification de son replay
  assert.equal((await (await worker.fetch(new Request("http://x/api/scores?map=hyrule_field"), env)).json()).scores.length, 0);
  await verifyAll(env);
  const board = await (await worker.fetch(new Request("http://x/api/scores?map=hyrule_field"), env)).json();
  assert.equal(board.scores[0].falls, 0);
  assert.deepEqual(board.scores[0].parts, p);
});

test("Legendes d'Hyrule : or / argent / bronze par classement, chaque equipier compte", () => {
  const rows = [
    { name: "Holy C", rank: 1 }, { name: "MM", rank: 2 }, { name: "holy c + Lonk", rank: 1 },
    { name: "Lonk", rank: 3 }, { name: "MM", rank: 1 },
  ];
  const l = tallyLegends(rows, new Map([["mm", 4]]));
  assert.deepEqual(l.map((e) => [e.rank, e.name, e.gold, e.silver, e.bronze]),
    [[1, "Holy C", 2, 0, 0], [2, "MM", 1, 1, 0], [3, "Lonk", 1, 0, 1]]);
  assert.equal(l[1].title, 4);
});

test("1.3.0 : place du joueur hors de la liste (me=)", async () => {
  const u = (q) => new URL("https://x/api/scores?" + q);
  assert.equal(meOf(u("me=Holy%20C")), "holy c");
  assert.equal(meOf(u("me=a%25b")), null);
  assert.equal(meOf(u("")), null);
  assert.ok(inTeam("Zelda + Holy C", "holy c"));
  assert.ok(!inTeam("Holy Cow", "holy c"));
  const res = () => new Response(JSON.stringify({ scores: [{ rank: 1, name: "MM" }] }), { headers: { "Content-Type": "application/json" } });
  const mine = { rank: 140, name: "Holy C" };
  assert.deepEqual((await (await withMe(res(), "scores", "holy c", async () => mine)).json()).me, mine);
  // deja dans la liste, ou pas classe : reponse telle quelle
  assert.equal((await (await withMe(res(), "scores", "mm", async () => mine)).json()).me, undefined);
  assert.equal((await (await withMe(res(), "scores", "holy c", async () => null)).json()).me, undefined);
});

// 1.4.2 : Hall of Fame : Legendes (solo) et coop (2 a 4 joueurs) a part ; `legends` garde les deux pour la 1.4.1
test("legendes : listes solo et coop separees, liste commune gardee", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.4.1", STAGES: "hyrule_field" };
  const add = (name, players, score) =>
    DB.raw
      .prepare(
        `INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, players, verified)
         VALUES ('hyrule_field', '1.4.1', ?, ?, 600, 1, 1, 1, 1, 'link', 0, 1, '', 1, ?, 1)`
      )
      .run(name, score, players);
  add("Solo", 1, 100);
  add("Ana + Bob", 2, 300);
  add("Ana + Bob + Cid", 3, 200);
  const r = await (await worker.fetch(new Request("http://x/api/legends"), env)).json();
  assert.deepEqual(r.solo.map((e) => [e.name, e.gold]), [["Solo", 1]]);
  assert.deepEqual(r.coop.map((e) => [e.name, e.gold]), [["Ana", 2], ["Bob", 2], ["Cid", 1]]);
  assert.equal(r.legends.length, 4);
});

// 1.3.2 : records marques a l'envoi (lecture de quelques lignes) ; menage dans la tache quotidienne
test("records du monde : marques a l'envoi, menage quotidien", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.2.3", STAGES: "hyrule_field", VERIFY_KEY: "k" };
  const send = async (name, kills) => {
    const s = { ...base, version: "1.2.3", name, kw: 1, bk: kills, bt: 540.2, fast: 92, falls: 0 };
    s.score = expectedScore(s);
    const r = await worker.fetch(new Request("http://x/api/scores", { method: "POST", headers: { "Content-Type": "application/json", "CF-Connecting-IP": name }, body: JSON.stringify(s) }), env);
    assert.equal(r.status, 200, await r.clone().text());
    await verifyAll(env); // 1.4.1 : record fixe a la verification
  };
  await send("Aaa", 2000); // premier du stage : record
  await send("Bbb", 1900); // moins bon
  await send("Ccc", 2100); // record battu
  const rec = await (await worker.fetch(new Request("http://x/api/records"), env)).json();
  assert.deepEqual(rec.records.map((r) => r.name), ["Ccc", "Aaa"]);
  // 1.4.5 : les memes dans la reponse du defi du jour, seulement si le jeu les demande
  const both = await (await worker.fetch(new Request("http://x/api/daily?records=1"), env)).json();
  assert.deepEqual([both.ok, both.records], [true, rec.records]);
  assert.equal("records" in (await (await worker.fetch(new Request("http://x/api/daily"), env)).json()), false);
  // menage : journal d'envois de plus d'un jour, empreintes de plus de 30 jours, replays orphelins
  const now = Math.floor(Date.now() / 1000);
  DB.raw.prepare(`INSERT INTO submits (ip, created) VALUES ('old', ?)`).run(now - 2 * 86400);
  DB.raw.prepare(`UPDATE scores SET created = ? WHERE name = 'Aaa'`).run(now - 31 * 86400);
  DB.raw.prepare(`INSERT INTO replays (id, data, created) VALUES ('orphan', '{}', 0)`).run();
  await worker.scheduled({}, env);
  assert.equal(DB.raw.prepare(`SELECT COUNT(*) AS n FROM submits WHERE ip = 'old'`).get().n, 0);
  assert.equal(DB.raw.prepare(`SELECT ip FROM scores WHERE name = 'Aaa'`).get().ip, "");
  assert.equal(DB.raw.prepare(`SELECT COUNT(*) AS n FROM replays WHERE id = 'orphan'`).get().n, 0);
  assert.notEqual(DB.raw.prepare(`SELECT ip FROM scores WHERE name = 'Ccc'`).get().ip, "");
});

// 1.3.2 : place apres un envoi comptee sur les parties au-dessus (index) : meme resultat que l'ancien
// calcul sur tout le classement (casse des pseudos, plusieurs parties par pseudo). Egalites a la meme seconde : la premiere
// arrivee (`id`), comme dans le classement ; avant, les deux avaient la meme place
import { rankOf } from "./index.js";
test("place apres un envoi : celle du classement montre, une place par pseudo", async () => {
  const DB = fakeD1();
  let seed = 7;
  const rnd = (n) => ((seed = (seed * 48271) % 2147483647), seed % n);
  const names = ["Aa", "aa", "Bb", "Cc", "cC", "Dd", "Ee", "Ff"];
  for (let i = 0; i < 300; i++)
    DB.raw.prepare(`INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, players)
      VALUES (?, '1.3.2', ?, ?, 300, 50, 10, 0, 0, 'link', 1, 1, '', ?, ?)`).run(["desert", "swamp"][rnd(2)], names[rnd(8)], rnd(20) * 100, rnd(50), 1 + rnd(2));
  const old = DB.raw.prepare(
    `WITH best AS (
       SELECT k, score, created, id FROM (
         SELECT lower(name) AS k, score, created, id,
                ROW_NUMBER() OVER (PARTITION BY lower(name) ORDER BY score DESC, created ASC, id ASC) AS rn
         FROM scores WHERE map = ?1 AND players = ?3
       ) WHERE rn = 1
     )
     SELECT COUNT(*) AS n FROM best, (SELECT score AS s, created AS c, id AS i FROM best WHERE k = lower(?2)) AS me
     WHERE best.score > me.s OR (best.score = me.s AND (best.created < me.c OR (best.created = me.c AND best.id < me.i)))`);
  const bestOf = DB.raw.prepare(`SELECT id, name, score, created FROM scores WHERE map = ?1 AND players = ?3 AND lower(name) = lower(?2) ORDER BY score DESC, created ASC, id ASC LIMIT 1`);
  let n = 0;
  for (const map of ["desert", "swamp"]) for (const players of [1, 2]) for (const name of names) {
    const best = bestOf.get(map, name, players);
    if (!best) continue;
    assert.equal(await rankOf(DB, map, players, best), old.get(map, name, players).n + 1, `${map} ${players} ${name}`);
    n++;
  }
  assert.ok(n >= 20);
  // l'index par pseudo sert bien a lire les parties d'un pseudo
  const plan = DB.raw.prepare(`EXPLAIN QUERY PLAN SELECT name, score, created FROM scores WHERE map = 'desert' AND players = 1 AND lower(name) = lower('Aa') ORDER BY score DESC, created ASC LIMIT 1`).all();
  assert.match(plan.map((p) => p.detail).join(" "), /scores_lname/);
});

test("place : seules les parties au-dessus sont lues (index du classement)", () => {
  const DB = fakeD1();
  const plan = DB.raw.prepare(`EXPLAIN QUERY PLAN SELECT COUNT(DISTINCT lower(name)) AS n FROM scores INDEXED BY scores_map_players
    WHERE map = 'desert' AND players = 1 AND score >= 5 AND (score > 5 OR created < 3) AND lower(name) != 'x'`).all();
  assert.match(plan.map((p) => p.detail).join(" "), /scores_map_players \(map=\? AND players=\? AND score>\?\)/);
});

// 1.3.3 : historique des podiums du defi du jour (jours figes seulement ; 7 jours pour le jeu, tous pour le site)
test("historique du defi du jour : top 3 des jours figes, meilleure partie par pseudo", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, STAGES: "hyrule_field", SEAL_IDS: "seal_might", SEAL_BONUSES: "0.5" };
  const today = Math.floor(Date.now() / 1000 / 86400);
  const add = (day, name, score, created, kh = name) =>
    DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created) VALUES (?, ?, ?, ?, 300, 10, 1, ?)`).run(day, kh, name, score, created);
  for (let day = today - 12; day <= today; day++) {
    DB.raw.prepare(`INSERT INTO daily_days (day, map, character, seals, seed) VALUES (?, 'desert', 'link', 'seal_might', 1)`).run(day);
    add(day, "Aaa", 500, 1); add(day, "Bbb", 400, 2); add(day, "Ccc", 400, 1); add(day, "Ddd", 100, 1);
    // meme pseudo depuis un autre appareil, moins bien : compte une fois
    add(day, "aaa", 450, 3, "other");
  }
  const get = async (q) => (await worker.fetch(new Request("http://x/api/daily/history" + q), env)).json();
  const week = await get("");
  const last = Math.floor(Date.now() / 1000) >= today * 86400 + 7200 ? today : today - 1;
  // aujourd'hui (et hier pendant la grace) : pas encore fige
  assert.equal(week.days[0].day, last - 1);
  assert.equal(week.days.length, 7);
  assert.deepEqual(week.days[0].scores.map((e) => [e.rank, e.name]), [[1, "Aaa"], [2, "Ccc"], [3, "Bbb"]]);
  assert.equal(week.days[0].map, "desert");
  assert.deepEqual(week.days[0].seals, ["seal_might"]);
  assert.equal(week.days[0].scores[0].character, "link");
  const all = await get("?days=all");
  assert.equal(all.days.length, last - (today - 12));
});

// 1.6.0 : les stages du DLC (1.7.0 : et l'arbre Mojo) sortent au defi du jour comme les autres, jamais les deux stages caches
test("defi du jour : les stages du DLC en sont, pas les stages caches", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const mc = ["hyrule_field", "minish_woods", "melari_mine", "castor_wilds", "royal_valley", "wind_ruins", "dark_castle"].map((s) => "mc_" + s).concat("inside_deku");
  const daily = async (stages) => {
    const res = await worker.fetch(new Request("http://x/api/daily"), { DB: fakeD1(), STAGES: stages.join(","), SEAL_IDS: "seal_might", SEAL_BONUSES: "0.5" });
    assert.equal(res.status, 200);
    return (await res.json()).map;
  };
  for (const s of mc) assert.equal(await daily(["pyramid_wtf", s, "boss_rush"]), s);
  // tous sortent, a peu pres autant les uns que les autres
  const n = {};
  for (let d = 20817; d < 20817 + 3650; d++) n[pick(d, [...mc, "desert"]).map] = (n[pick(d, [...mc, "desert"]).map] ?? 0) + 1;
  assert.ok([...mc, "desert"].every((s) => n[s] > 325), JSON.stringify(n));
});

test("recompenses du defi du jour : rang, rubis et personnage du jour", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, STAGES: "hyrule_field", SEAL_IDS: "seal_might", SEAL_BONUSES: "0.5" };
  const day = Math.floor(Date.now() / 1000 / 86400) - 3;
  const key = "0123456789abcdef0123456789abcdef";
  const kh = [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(key)))].map((b) => b.toString(16).padStart(2, "0")).join("");
  DB.raw.prepare(`INSERT INTO daily_days (day, map, character, seals, seed) VALUES (?, 'desert', 'zelda', '', 1)`).run(day);
  const add = (name, score, h) => DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created) VALUES (?, ?, ?, ?, 300, 10, 1, 1)`).run(day, h, name, score);
  add("Aaa", 900, "a"); add("Me", 500, kh);
  const r = await (await worker.fetch(new Request("http://x/api/daily/claim", { method: "POST", body: JSON.stringify({ key }) }), env)).json();
  assert.deepEqual(r.rewards, [{ day, rank: 2, rupees: 500000, character: "zelda" }]);
});

// 1.4.1 : derniere version seulement ; partie cachee (classement, top 3, defi du jour, recompenses) jusqu'a
// ce que le verificateur confirme son replay
test("1.4.1 : parties en attente de verification cachees, anciennes versions refusees", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.2.3", MIN_VERSION: "1.2.3", STAGES: "hyrule_field", VERIFY_KEY: "k" };
  const post = (s) => worker.fetch(new Request("http://x/api/scores", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(s) }), env);
  const old = { ...base, version: "1.2.2", kw: 1, bk: 2000, bt: 540.2, fast: 92, falls: 0 };
  old.score = expectedScore(old);
  assert.equal((await post(old)).status, 409);
  const s = { ...old, version: "1.2.3" };
  s.score = expectedScore(s);
  assert.equal((await post(s)).status, 200);
  const shown = async () => [
    (await (await worker.fetch(new Request("http://x/api/scores?map=hyrule_field"), env)).json()).scores.length,
    Object.keys((await (await worker.fetch(new Request("http://x/api/tops?players=1"), env)).json()).stages).length,
  ];
  assert.deepEqual(await shown(), [0, 0]);
  await verifyAll(env);
  assert.deepEqual(await shown(), [1, 1]);
  // defi du jour : la partie en attente n'a ni podium ni recompense ; elle les aura une fois verifiee
  const day = Math.floor(Date.now() / 1000 / 86400) - 3;
  const key = "0123456789abcdef0123456789abcdef";
  const kh = [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(key)))].map((b) => b.toString(16).padStart(2, "0")).join("");
  DB.raw.prepare(`INSERT INTO daily_days (day, map, character, seals, seed) VALUES (?, 'desert', 'zelda', '', 1)`).run(day);
  const add = (name, score, h, v) => DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, verified) VALUES (?, ?, ?, ?, 300, 10, 1, 1, ?)`).run(day, h, name, score, v);
  add("Cheat", 900, kh, 0); add("Old", 500, "o", null);
  const hist = await (await worker.fetch(new Request("http://x/api/daily/history?days=all"), env)).json();
  assert.deepEqual(hist.days.find((d) => d.day === day).scores.map((e) => e.name), ["Old"]);
  const claim = async () => (await (await worker.fetch(new Request("http://x/api/daily/claim", { method: "POST", body: JSON.stringify({ key }) }), env)).json()).rewards;
  assert.deepEqual(await claim(), []);
  DB.raw.prepare(`UPDATE daily SET verified = 1 WHERE key_hash = ?`).run(kh);
  assert.deepEqual((await claim()).map((r) => r.rank), [1]);
  // replay obligatoire des la 1.4.1 (sans lui, pas de verification possible)
  assert.equal(replayOf({ version: "1.4.1" }), null);
  assert.equal(replayOf({ version: "1.4.0" }), "");
});

test("1.4.1 : le cron du worker lance verify.yml seulement s'il y a des parties en attente et un jeton", async () => {
  const DB = fakeD1();
  const calls = [];
  const f = async (url, init) => (calls.push([url, init]), { status: 204 });
  assert.equal(await dispatchVerify({ DB, GH_DISPATCH_TOKEN: "t" }, f), null);
  DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, verified) VALUES (1, 'k', 'A', 1, 1, 1, 0, 1, 0)`).run();
  assert.equal(await dispatchVerify({ DB }, f), null);
  assert.equal(await dispatchVerify({ DB, GH_DISPATCH_TOKEN: "t" }, f), 204);
  assert.equal(calls.length, 1);
  assert.match(calls[0][0], /actions\/workflows\/verify\.yml\/dispatches$/);
  assert.equal(JSON.parse(calls[0][1].body).ref, "main");
});

test("1.4.1 : points des boss et de la victoire selon la difficulte et les Sceaux (comme profile::boss_bonus)", () => {
  assert.deepEqual([0, 1, 2].map((d) => bossBonus(d, 6)), [[2500, 15000], [5000, 15000], [10000, 30000]]);
  assert.deepEqual([0, 1, 3, 6].map((n) => bossBonus(3, n)), [[20000, 50000], [25000, 59000], [35000, 75000], [50000, 100000]]);
  const s = { kills: 1000, time: 600, bosses: 2, won: true, mult: 1, difficulty: 3, seals: ["seal_might", "seal_fury", "seal_swarm"] };
  assert.equal(expectedScore({ ...s, version: "1.4.1" }), 20000 + 6000 + 70000 + 75000);
  // ennemis hors du bonus de vitesse (+50 %), comme profile.rs
  assert.equal(expectedScore({ ...s, difficulty: 1, seals: [], version: "1.4.1", bk: 1000, bt: 600, fast: 50 }), 20000 + ((6000 + 10000 + 15000) * 3) / 2);
  assert.equal(expectedScore({ ...s, version: "1.4.0" }), 10000 + 6000 + 5000 + 15000);
});


test("1.4.1 : 3 premiers de chaque stage, un par pseudo, par nombre de joueurs", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const add = (map, name, score, players = 1) =>
    DB.raw.prepare(`INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, players)
      VALUES (?, '1.4.1', ?, ?, 300, 50, 10, 0, 0, 'link', 1, 1, '', 1, ?)`).run(map, name, score, players);
  add("desert", "Aa", 500); add("desert", "aa", 900); add("desert", "Bb", 800); add("desert", "Cc", 700); add("desert", "Dd", 600);
  add("swamp", "Ee", 100); add("swamp", "Ff", 300, 2);
  const r = await (await worker.fetch(new Request("http://x/api/tops?players=1"), { DB })).json();
  assert.deepEqual(r.stages.desert.map((e) => [e.rank, e.name, e.score]), [[1, "aa", 900], [2, "Bb", 800], [3, "Cc", 700]]);
  assert.deepEqual(r.stages.swamp.map((e) => e.name), ["Ee"]);
  const r2 = await (await worker.fetch(new Request("http://x/api/tops?players=2"), { DB })).json();
  assert.deepEqual(Object.keys(r2.stages), ["swamp"]);
});

test("1.4.1 : verification par replay : cle exigee, parties de la version, refus garde dans rejected", async () => {
  const DB = fakeD1();
  const rep = (v) => JSON.stringify({ format: 1, version: v, map: "desert", character: "link", input_z: "", acts: [] });
  // r1 compresse (1.4.1), r2 et r3 en texte (avant)
  DB.raw.prepare(`INSERT INTO replays (id, data, created) VALUES ('00000000000000a1', ?, 1), ('r2', ?, 1), ('r3', ?, 1)`).run(await pack(rep("1.4.1")), rep("1.4.1"), rep("1.4.0"));
  const row = (score, replay, v = "1.4.1") =>
    DB.raw.prepare(`INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, replay)
      VALUES ('desert', ?, 'A', ?, 300, 50, 10, 0, 0, 'link', 1, 1, 'x', 1, ?)`).run(v, score, replay);
  row(500, "00000000000000a1");
  row(900, "r2");
  row(700, "r3", "1.4.0");
  DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, replay, version) VALUES (7, 'k', 'A', 800, 200, 1, 0, 1, '00000000000000a1', '1.4.1')`).run();
  const env = { DB, VERIFY_KEY: "s3cret" };
  const call = (path, init = {}, key = "s3cret") =>
    worker.fetch(new Request(`http://x${path}`, { ...init, headers: { "Content-Type": "application/json", ...(key ? { Authorization: `Bearer ${key}` } : {}) } }), env);
  assert.equal((await call("/api/verify/pending?version=1.4.1", {}, null)).status, 401);
  assert.equal((await call("/api/verify/pending?version=1.4.1", {}, "faux!!")).status, 401);
  let r = await (await call("/api/verify/pending?version=1.4.1")).json();
  assert.deepEqual(r.runs.map((x) => [x.table, x.score]).sort(), [["daily", 800], ["scores", 500], ["scores", 900]]);
  // le verificateur recoit le texte, compresse ou non en base
  assert.ok(r.runs.every((x) => JSON.parse(x.replay).version === "1.4.1"));
  assert.equal((await (await call("/api/verify/stats")).json()).replays, 3);
  // le jeu aussi (bouton Revoir)
  assert.equal((await (await worker.fetch(new Request("http://x/api/replay?id=00000000000000a1"), env)).json()).data, rep("1.4.1"));
  const post = (b) => call("/api/verify", { method: "POST", body: JSON.stringify(b) });
  const id = (s) => DB.raw.prepare(`SELECT id FROM scores WHERE score = ?`).get(s).id;
  assert.equal((await post({ table: "scores", id: id(500), ok: true, got: 500 })).status, 200);
  assert.equal((await post({ table: "scores", id: id(900), ok: false, got: 12 })).status, 200);
  assert.equal((await post({ table: "nope", id: 1, ok: true, got: 1 })).status, 400);
  // verifiee : plus en attente ; refusee : hors du classement, ligne gardee
  assert.deepEqual(DB.raw.prepare(`SELECT score, verified FROM scores ORDER BY score`).all().map((x) => [x.score, x.verified]), [[500, 1], [700, null]]);
  const rej = DB.raw.prepare(`SELECT tbl, row, got FROM rejected`).all();
  assert.equal(rej.length, 1);
  assert.equal(JSON.parse(rej[0].row).score, 900);
  assert.equal(rej[0].got, 12);
  r = await (await call("/api/verify/pending?version=1.4.1")).json();
  assert.deepEqual(r.runs.map((x) => x.table), ["daily"]);
});

// 1.4.5 : corrections de l'audit
import { dailyReplayOk } from "./daily.js";
test("1.4.5 : replay du defi du jour : graine, difficulte et Sceaux du jour, ni marchand ni relique", () => {
  const def = { seed: 42, difficulty: 2, seals: "seal_a,seal_b" };
  const rep = (o = {}) => JSON.stringify({ seed: 42, difficulty: 2, seals: ["seal_b", "seal_a"], acts: [[5, { t: "reward", r: { Blessing: ["Might", 0.12] } }]], ...o });
  assert.ok(dailyReplayOk(rep(), def));
  assert.ok(dailyReplayOk(rep({ seals: undefined }), { ...def, seals: "" }));
  assert.ok(!dailyReplayOk(rep({ seed: 43 }), def));
  assert.ok(!dailyReplayOk(rep({ difficulty: 0 }), def));
  assert.ok(!dailyReplayOk(rep({ seals: [] }), def));
  assert.ok(!dailyReplayOk(rep({ acts: [[5, { t: "reward", r: { Relic: 3 } }]] }), def));
  assert.ok(!dailyReplayOk(rep({ acts: [[5, { t: "merchant", w: "bow" }]] }), def));
  // 1.5.1 : personnage modifie
  assert.ok(dailyReplayOk(rep({ mods: { stats: [] } }), def));
  assert.ok(!dailyReplayOk(rep({ mods: { own_weapon: "bow" } }), def));
  assert.ok(!dailyReplayOk(rep({ mods: { own_stats: [["Might", 0.15]] } }), def));
});

test("1.4.5 : resultat pour un score remplace entre-temps : la nouvelle partie reste en attente", async () => {
  const DB = fakeD1();
  const env = { DB, VERIFY_KEY: "k" };
  const post = (b) => worker.fetch(new Request("http://x/api/verify", { method: "POST", headers: { Authorization: "Bearer k" }, body: JSON.stringify(b) }), env);
  DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, verified) VALUES (7, 'k', 'A', 900, 200, 1, 0, 1, 0)`).run();
  const id = DB.raw.prepare(`SELECT rowid AS id FROM daily`).get().id;
  const row = () => DB.raw.prepare(`SELECT score, verified FROM daily`).all().map((r) => [r.score, r.verified]);
  assert.equal((await post({ table: "daily", id, ok: true, got: 500, score: 500 })).status, 200);
  assert.deepEqual(row(), [[900, 0]]);
  assert.equal((await post({ table: "daily", id, ok: false, got: 1, score: 500 })).status, 404);
  assert.deepEqual(row(), [[900, 0]]);
  assert.equal((await post({ table: "daily", id, ok: true, got: 900, score: 900 })).status, 200);
  assert.deepEqual(row(), [[900, 1]]);
});

test("1.4.5 : de faux scores en attente au nom d'une equipe n'effacent pas ses vraies parties ; 3 gardees a la verification", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.2.3", STAGES: "hyrule_field", VERIFY_KEY: "k" };
  const send = async (kills) => {
    const s = { ...base, version: "1.2.3", players: 2, team: ["Ana", "Bob"], character: "link,zelda", kw: 1, kills, bk: kills, bt: 540.2, fast: 92, falls: 0 };
    s.score = expectedScore(s);
    const r = await worker.fetch(new Request("http://x/api/scores", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(s) }), env);
    assert.equal(r.status, 200, await r.clone().text());
  };
  const kept = (v) => DB.raw.prepare(`SELECT kills FROM scores WHERE verified = ? ORDER BY kills`).all(v).map((r) => r.kills);
  await send(1000);
  await verifyAll(env);
  for (const k of [2000, 2001, 2002]) await send(k); // faux, en attente
  assert.deepEqual(kept(1), [1000]);
  await verifyAll(env); // confirmes : la plus faible part
  assert.deepEqual(kept(1), [2000, 2001, 2002]);
  await send(900); // moins bonne que les 3 gardees : rien n'est ecrit
  assert.deepEqual(kept(0), []);
});

test("1.4.5 : le cron ignore les parties en attente d'une ancienne version ; codes de liaison perimes effaces", async () => {
  const DB = fakeD1();
  const f = async () => ({ status: 204 });
  const env = { DB, GH_DISPATCH_TOKEN: "t", LATEST: "1.4.5" };
  const add = (v) => DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, verified, version) VALUES (1, ?1, 'A', 1, 1, 1, 0, 1, 0, ?1)`).run(v);
  add("1.4.2");
  assert.equal(await dispatchVerify(env, f), null);
  add("1.4.5");
  assert.equal(await dispatchVerify(env, f), 204);
  DB.raw.prepare(`INSERT INTO links (code, id, key, expires) VALUES ('OLD', 'a', 'k', 10), ('NEW', 'b', 'k', 2000)`).run();
  await cleanup(DB, 1000);
  assert.deepEqual(DB.raw.prepare(`SELECT code FROM links`).all().map((r) => r.code), ["NEW"]);
});

test("1.4.5 : palmares : pseudo de la derniere journee jouee, medailles cumulees sans tenir compte de la casse", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const add = (day, kh, name, score) => DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created) VALUES (?, ?, ?, ?, 300, 1, 0, 1)`).run(day, kh, name, score);
  add(1, "a", "AAA", 9); add(1, "b", "Bbb", 5); add(2, "a", "Aaa", 4); add(2, "b", "Bbb", 7);
  add(3, "c", "Ccc", 9); add(3, "b", "Bbb", 8); add(3, "d", "Ddd", 7); add(3, "e", "Eee", 6);
  DB.raw.prepare(`INSERT INTO titles (name, title) VALUES ('aaa', 2)`).run();
  const r = await (await worker.fetch(new Request("http://x/api/daily/medals"), { DB })).json();
  assert.deepEqual(r.medals.map((m) => [m.name, m.gold, m.silver, m.bronze, m.played, m.title]), [["Bbb", 1, 2, 0, 3, 0], ["Aaa", 1, 1, 0, 2, 2], ["Ccc", 1, 0, 0, 1, 0], ["Ddd", 0, 0, 1, 1, 0]]);
});

test("1.4.1 : replays compresses (texte rendu a l'identique, plus petit) ; defi du jour : podium garde, les autres 7 jours", async () => {
  const text = JSON.stringify({ format: 1, input_z: "eJzt".repeat(2000), sums: Array.from({ length: 800 }, (_, i) => i * 7919) });
  const z = await pack(text);
  assert.ok(z.length < text.length / 2);
  assert.equal(await unpack(z), text);
  assert.equal(await unpack(Array.from(z)), text);
  assert.equal(await unpack(text), text);
  const DB = fakeD1();
  const add = (day, k, score) => {
    DB.raw.prepare(`INSERT INTO replays (id, data, created) VALUES (?, 'x', 1)`).run(`r${day}${k}`);
    DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, replay) VALUES (?, ?, ?, ?, 1, 1, 0, 1, ?)`).run(day, k, k, score, `r${day}${k}`);
  };
  for (const [k, sc] of [["a", 9], ["b", 8], ["c", 7], ["d", 6]]) {
    add(100, k, sc);
    add(105, k, sc);
  }
  await DB.batch(dropReplays(DB, 110));
  const kept = DB.raw.prepare(`SELECT day, key_hash FROM daily WHERE replay IS NOT NULL ORDER BY day, key_hash`).all().map((x) => `${x.day}${x.key_hash}`);
  assert.deepEqual(kept, ["100a", "100b", "100c", "105a", "105b", "105c", "105d"]);
  assert.equal(DB.raw.prepare(`SELECT COUNT(*) AS n FROM replays`).get().n, 7);
});

test("1.4.1 : au-dela de 450 Mo, les parties apres la 100e place perdent leur replay (pas les scores)", async () => {
  const DB = fakeD1();
  for (let i = 1; i <= 103; i++) {
    DB.raw.prepare(`INSERT INTO replays (id, data, created) VALUES (?, 'x', 1)`).run(`r${i}`);
    DB.raw.prepare(`INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, replay)
      VALUES ('desert', '1.4.1', ?, ?, 300, 50, 10, 0, 0, 'link', 1, 1, '', 1, ?)`).run(`P${i}`, 1000 - i, `r${i}`);
  }
  const count = () => DB.raw.prepare(`SELECT COUNT(*) AS n FROM replays`).get().n;
  DB.size = 300e6;
  await cleanup(DB, 1e9);
  assert.equal(count(), 103);
  DB.size = 460e6;
  await cleanup(DB, 1e9);
  assert.equal(count(), 100);
  assert.equal(DB.raw.prepare(`SELECT COUNT(*) AS n FROM scores`).get().n, 103);
  assert.equal(DB.raw.prepare(`SELECT name FROM scores WHERE replay IS NULL ORDER BY score DESC LIMIT 1`).get().name, "P101");
});

test("1.4.5 : salle : ni refuse ni joueur parti ne comptent, meme si leur socket tarde a se fermer", async () => {
  const { room, join } = fakeRoom();
  const a = await join(true);
  const other = await join(false, "0.8.0");
  other.readyState = 2; // refuse, fermeture en cours
  const b = await join(false);
  assert.equal(parse(b.sent[0])[1].t, "hello");
  for (let k = 0; k < 130; k++) await room.webSocketMessage(b, '{"t":"in","k":1,"i":[0]}');
  b.readyState = 2;
  const n = a.sent.length;
  await room.webSocketMessage(b, '{"t":"in","k":1,"i":[0]}');
  assert.equal(a.sent.length, n, "plus rien d'un joueur deconnecte");
  const c = await join(false);
  assert.deepEqual(parse(c.sent[0])[1].peers, [0]);
});

test("1.4.5 : defi du jour : le score verifie reste montre tant que le nouveau attend, et apres un refus", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.4.5", STAGES: "hyrule_field", VERIFY_KEY: "k", DIFF_MULTS: "0.6,1,1.6,2.5", DIFF_HP: "0.7,1,1.4,2", SEAL_IDS: "", SEAL_BONUSES: "", SEAL_HP: "" };
  const day = Math.floor(Date.now() / 1000 / 86400);
  const key = "0123456789abcdef0123456789abcdef";
  DB.raw.prepare(`INSERT INTO daily_days (day, map, character, seals, seed, difficulty) VALUES (?, 'hyrule_field', 'link', '', 42, 2)`).run(day);
  const send = async (kills) => {
    const s = { ...base, version: "1.4.5", name: "Ana", day, key, kills, difficulty: 2, mult: 1.6, kw: 1.4, won: false, bosses: 0, time: 200, level: 20, falls: 0, seals: [] };
    s.replay = JSON.stringify({ format: 1, version: "1.4.5", map: s.map, character: "link", seed: 42, difficulty: 2, input_z: "", acts: [], kills });
    s.score = expectedScore(s);
    const r = await worker.fetch(new Request("http://x/api/daily", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(s) }), env);
    assert.equal(r.status, 200, await r.clone().text());
    return { score: s.score, ...(await r.json()) };
  };
  const auth = { Authorization: "Bearer k", "Content-Type": "application/json" };
  const pending = async () => (await (await worker.fetch(new Request("http://x/api/verify/pending?version=1.4.5", { headers: auth }), env)).json()).runs;
  const judge = async (score, ok) => {
    const r = (await pending()).find((x) => x.score === score);
    const res = await worker.fetch(new Request("http://x/api/verify", { method: "POST", headers: auth, body: JSON.stringify({ table: r.table, id: r.id, ok, got: score, score }) }), env);
    assert.equal(res.status, 200, await res.clone().text());
  };
  const board = async () => (await (await worker.fetch(new Request("http://x/api/daily"), env)).json()).scores.map((e) => e.score);
  const a = await send(300);
  assert.equal(a.best, a.score);
  assert.deepEqual(await board(), []);
  await judge(a.score, true);
  assert.deepEqual(await board(), [a.score]);
  const c = await send(500), b = await send(400);
  assert.equal(b.best, c.score);
  assert.deepEqual(await board(), [a.score], "l'ancien score reste montre");
  await send(500); // deja envoyee
  await send(200); // moins bien que la partie verifiee
  assert.deepEqual((await pending()).map((r) => r.score), [c.score, b.score]);
  await judge(c.score, false);
  assert.deepEqual(await board(), [a.score], "refusee : l'ancien score reste");
  assert.equal(DB.raw.prepare(`SELECT tbl FROM rejected`).get().tbl, "daily_wait");
  // le replay d'une partie en attente survit au menage ; celui de la partie refusee part
  await cleanup(DB, Math.floor(Date.now() / 1000));
  assert.equal(DB.raw.prepare(`SELECT COUNT(*) AS n FROM replays`).get().n, 2);
  assert.equal(await dispatchVerify({ ...env, GH_DISPATCH_TOKEN: "t" }, async () => ({ status: 204 })), 204);
  // jour termine : rien n'est paye tant qu'une meilleure partie attend, puis une seule fois
  const claim = async () => (await (await worker.fetch(new Request("http://x/api/daily/claim", { method: "POST", body: JSON.stringify({ key }) }), env)).json()).rewards.length;
  for (const t of ["daily", "daily_wait", "daily_days"]) DB.raw.prepare(`UPDATE ${t} SET day = day - 3`).run();
  assert.equal(await claim(), 0);
  await judge(b.score, true);
  assert.deepEqual(DB.raw.prepare(`SELECT score, verified FROM daily`).all().map((r) => [r.score, r.verified]), [[b.score, 1]]);
  assert.equal(DB.raw.prepare(`SELECT COUNT(*) AS n FROM daily_wait`).get().n, 0);
  assert.deepEqual([await claim(), await claim()], [1, 0]);
});

// 1.6.1 : records deja tenus a la sortie : la migration les releve, le jeu les fait payer une fois
test("1.6.1 : champions du monde payes une seule fois", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.2.3", STAGES: "hyrule_field" };
  const key = (c) => c.repeat(32);
  const h = {};
  for (const c of "abcd") h[c] = await sha(key(c));
  const row = (map, players, name, kh, score, created = 1, verified = 1) =>
    DB.raw.prepare(`INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, players, key_hash, verified)
      VALUES (?, '1.6.0', ?, ?, 600, 1, 1, 1, 1, 'link', 1, 1, '', ?, ?, ?, ?)`).run(map, name, score, created, players, kh, verified);
  for (const [n, c] of [["ana", "a"], ["bob", "b"], ["cid", "c"]]) DB.raw.prepare(`INSERT INTO names VALUES (?, ?)`).run(n, h[c]);
  row("hyrule_field", 1, "Ana", h.a, 900), row("hyrule_field", 1, "Bob", h.b, 800);
  row("desert", 1, "Ana", h.a, 700, 1), row("desert", 1, "Bob", h.b, 700, 2); // egalite : le premier arrive
  row("desert", 1, "Cid", h.c, 999, 3, 0); // pas verifiee
  row("swamp", 1, "Bob", h.b, 500), row("swamp", 1, "Bob", h.b, 400); // seul classe : il tient le record quand meme
  row("swamp", 2, "Cid + Zoe", "", 500), row("swamp", 2, "Ana + Bob", "", 400);
  const sql = readFileSync(new URL("./migrations/0161_champions.sql", import.meta.url), "utf8");
  DB.raw.exec(sql);
  DB.raw.exec(sql); // relancee : rien de plus
  const ask = async (c, o = {}) => (await worker.fetch(new Request("http://x/api/champions", { method: "POST", body: JSON.stringify({ key: key(c), ...o }) }), env)).json();
  assert.deepEqual(await ask("a"), { ok: true, records: [{ map: "desert", players: 1, amount: 5000000 }, { map: "hyrule_field", players: 1, amount: 5000000 }] });
  assert.equal((await ask("a")).records.length, 2, "reponse perdue : toujours a payer");
  await ask("a", { done: true });
  assert.deepEqual((await ask("a")).records, []);
  assert.deepEqual((await ask("b")).records, [{ map: "swamp", players: 1, amount: 1000000 }]);
  assert.deepEqual((await ask("c")).records, [{ map: "swamp", players: 2, amount: 5000000 }]);
  // cle changee (autre appareil) : le cadeau suit
  const res = await worker.fetch(new Request("http://x/api/name", { method: "POST", headers: { "CF-Connecting-IP": "z" }, body: JSON.stringify({ key: key("d"), name: "Cid", old: [key("c")] }) }), env);
  assert.equal(res.status, 200, await res.text());
  assert.equal((await ask("d")).records.length, 1);
  assert.equal((await ask("?")).ok, false);
});

// 1.6.1 : rubis du record battu : celui d'un autre seulement
test("1.6.1 : 5 000 000 de rubis pour le record d'un autre, 1 000 000 pour un premier record, rien pour le sien", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const env = { DB: fakeD1(), LATEST: "1.2.3", STAGES: "hyrule_field", VERIFY_KEY: "k" };
  const keys = {};
  let ip = 0;
  const send = async (name, kills, o = {}) => {
    const s = { ...base, version: "1.2.3", name, kw: 1, bk: kills, bt: 540.2, fast: 92, falls: 0, key: keys[name], kills, ...o };
    s.score = expectedScore(s);
    const j = await (await worker.fetch(new Request("http://x/api/scores", { method: "POST", headers: { "Content-Type": "application/json", "CF-Connecting-IP": `ip${ip++}` }, body: JSON.stringify(s) }), env)).json();
    if (j.key) keys[name] = j.key;
    return [j.record, j.prize];
  };
  assert.deepEqual(await send("Aaa", 2000), [true, 1000000], "premier record du stage");
  await verifyAll(env);
  assert.deepEqual(await send("Aaa", 2010), [true, undefined], "le sien, ameliore");
  await verifyAll(env);
  assert.deepEqual(await send("Bbb", 1900), [false, undefined]);
  assert.deepEqual(await send("Bbb", 2100), [true, 5000000], "record battu");
  assert.deepEqual(await send("Bbb", 2100), [true, 5000000], "reponse perdue, partie renvoyee");
  assert.deepEqual(await send("Bbb", 2110), [true, undefined], "deja le sien, en attente");
  await verifyAll(env);
  assert.deepEqual(await send("Aaa", 2200), [true, 5000000], "repris");
  // coop : chacun gagne ; la meme equipe dans un autre ordre bat son propre record
  const team = (...t) => ({ players: 2, team: t, character: "link,zelda", key: undefined });
  assert.deepEqual(await send("Ana", 2000, team("Ana", "Bob")), [true, 1000000]);
  await verifyAll(env);
  assert.deepEqual(await send("Bob", 2050, team("Bob", "Ana")), [true, undefined]);
  await verifyAll(env);
  assert.deepEqual(await send("Cid", 2100, team("Cid", "Bob")), [true, 5000000]);
  assert.deepEqual(await send("Cid", 2100, team("Cid", "Bob")), [true, 5000000]);
});

// 1.5.1 : la scene du record du monde (champ `record` de la reponse), pendant que les parties attendent leur verification
test("1.5.1 : record annonce a l'envoi : parties en attente, envoi repete, coop", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.2.3", STAGES: "hyrule_field", VERIFY_KEY: "k" };
  const keys = {};
  let ip = 0;
  const send = async (name, kills, o = {}) => {
    const s = { ...base, version: "1.2.3", name, kw: 1, bk: kills, bt: 540.2, fast: 92, falls: 0, key: keys[name], kills, ...o };
    s.score = expectedScore(s);
    const r = await worker.fetch(new Request("http://x/api/scores", { method: "POST", headers: { "Content-Type": "application/json", "CF-Connecting-IP": `ip${ip++}` }, body: JSON.stringify(s) }), env);
    const j = await r.json();
    if (j.key) keys[name] = j.key;
    return { status: r.status, ...j };
  };
  // classement vide : le premier envoi est un record ; en attente, il compte deja pour les suivants
  assert.equal((await send("Aaa", 2000)).record, true);
  assert.equal((await send("Bbb", 1900)).record, false, "moins bon que la partie en attente");
  await verifyAll(env);
  assert.equal((await send("Bbb", 2100)).record, true, "record battu, avant toute verification");
  assert.equal((await send("Bbb", 2050)).record, false, "moins bon que sa propre partie en attente");
  // un score en attente d'un autre joueur (peut-etre faux) n'empeche pas la scene : seules les parties verifiees comptent
  assert.equal((await send("Ccc", 2060)).record, true);
  // reponse perdue, partie renvoyee : meme reponse, sans deuxieme ligne
  const again = await send("Bbb", 2100);
  assert.deepEqual([again.status, again.ok, again.record], [200, true, true]);
  assert.equal(DB.raw.prepare(`SELECT COUNT(*) AS n FROM scores WHERE name = 'Bbb' AND score = (SELECT MAX(score) FROM scores)`).get().n, 1);
  // la partie d'un autre, recopiee sous son nom : refusee
  assert.equal((await send("Bbb", 2100, { key: "f".repeat(32) })).status, 409);
  // coop : chaque jeu envoie la meme partie, chacun a sa scene
  const team = { players: 2, team: ["Ana", "Bob"], character: "link,zelda", key: undefined };
  const a = await send("Ana", 2000, team), b = await send("Ana", 2000, team);
  assert.deepEqual([a.record, a.rank, b.record, b.rank], [true, 1, true, 1], JSON.stringify([a, b]));
  await verifyAll(env);
  const late = await send("Ana", 2000, team);
  assert.deepEqual([late.record, late.rank], [true, 1], "deja verifiee quand le deuxieme joueur l'envoie");
  assert.equal(DB.raw.prepare(`SELECT COUNT(*) AS n FROM scores WHERE players = 2`).get().n, 1);
});

test("1.5.1 : record du defi du jour annonce meme si les autres parties attendent leur verification", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const DB = fakeD1();
  const env = { DB, LATEST: "1.4.5", STAGES: "hyrule_field", VERIFY_KEY: "k", DIFF_MULTS: "0.6,1,1.6,2.5", DIFF_HP: "0.7,1,1.4,2", SEAL_IDS: "", SEAL_BONUSES: "", SEAL_HP: "" };
  const day = Math.floor(Date.now() / 1000 / 86400);
  DB.raw.prepare(`INSERT INTO daily_days (day, map, character, seals, seed, difficulty) VALUES (?, 'hyrule_field', 'link', '', 42, 2)`).run(day);
  const send = async (name, kills) => {
    const key = (name.charCodeAt(0) % 16).toString(16).repeat(32);
    const s = { ...base, version: "1.4.5", name, day, key, kills, difficulty: 2, mult: 1.6, kw: 1.4, won: false, bosses: 0, time: 200, level: 20, falls: 0, seals: [] };
    s.replay = JSON.stringify({ format: 1, version: "1.4.5", map: s.map, character: "link", seed: 42, difficulty: 2, input_z: "", acts: [], kills });
    s.score = expectedScore(s);
    const r = await worker.fetch(new Request("http://x/api/daily", { method: "POST", headers: { "Content-Type": "application/json", "CF-Connecting-IP": name }, body: JSON.stringify(s) }), env);
    assert.equal(r.status, 200, await r.clone().text());
    return (await r.json()).record;
  };
  assert.equal(await send("Ana", 300), false, "seul du jour : personne a battre");
  assert.equal(await send("Bob", 400), true, "mieux que la partie en attente");
  assert.equal(await send("Cid", 350), false, "moins bon que la partie en attente");
  DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, verified) VALUES (?, 'z', 'Zed', 1, 200, 1, 0, 0, 1)`).run(day);
  assert.equal(await send("Cid", 360), true, "une partie verifiee : elle seule compte");
});

// 1.5.1 : code permanent d'une sauvegarde en ligne
import { WORDS, newWords, readWords } from "./words.js";

test("code permanent : 512 mots reconnus a leurs quatre premieres lettres", () => {
  assert.equal(WORDS.length, 512);
  assert.ok(WORDS.every((w) => /^[A-Z]{3,8}$/.test(w)));
  assert.equal(new Set(WORDS.map((w) => w.slice(0, 4))).size, 512);
  // un mot de trois lettres n'est le debut d'aucun autre
  for (const w of WORDS.filter((w) => w.length === 3)) assert.equal(WORDS.filter((o) => o.startsWith(w)).length, 1, w);
  for (let k = 0; k < 200; k++) {
    const c = newWords();
    assert.equal(new Set(c.split(" ")).size, 5);
    assert.equal(readWords(c), c);
    assert.equal(readWords(c.split(" ").map((w) => w.slice(0, 4).toLowerCase()).join("  - ")), c);
  }
  for (const bad of ["", null, 12, "ZELDA", "ZELDA LINK MOON OCEAN", "ZELDA LINK MOON OCEAN XXXX", "ZELDA LINK MOON OCEAN HERO KING", "A".repeat(101)]) assert.equal(readWords(bad), null);
});

test("code permanent : toujours le meme, redonne la sauvegarde, suit le pseudo, s'en va avec elle", async () => {
  const DB = fakeD1();
  const env = { DB, LATEST: "1.5.1", STAGES: "hyrule_field" };
  let ip = 1;
  const api = async (method, path, body, key) => {
    const headers = { "CF-Connecting-IP": `10.0.0.${ip}`, ...(key ? { "X-Save-Key": key } : {}) };
    const r = await worker.fetch(new Request(`http://x/api/save${path}`, { method, headers, body: body && JSON.stringify(body) }), env);
    return { status: r.status, ...(await r.json()) };
  };
  const codes = () => env.DB.raw.prepare(`SELECT words, save, name FROM codes ORDER BY created, words`).all();
  const a = await api("POST", "", { data: "ASTP1:un", name: "Epona", words: "" });
  assert.equal(readWords(a.words), a.words);
  assert.deepEqual(codes().map((c) => [c.words, c.save, c.name]), [[a.words, a.id, "Epona"]]);
  // envoi suivant : meme code, pseudo a jour
  const b = await api("PUT", `/${a.id}`, { data: "ASTP1:deux", base: 1, name: "Navi", words: a.words }, a.key);
  assert.deepEqual([b.rev, b.words], [2, a.words]);
  assert.equal(codes()[0].name, "Navi");
  assert.equal((await api("GET", `/${a.id}`, null, a.key)).words, a.words);
  // autre appareil : les quatre premieres lettres de chaque mot suffisent
  const c = await api("POST", "/words", { words: a.words.split(" ").map((w) => w.slice(0, 4)).join(" ").toLowerCase() });
  assert.deepEqual([c.id, c.key, c.rev, c.data, c.words], [a.id, a.key, 2, "ASTP1:deux", a.words]);
  assert.equal((await api("POST", "/words", { words: "ZELDA LINK MOON OCEAN HERO" })).error, "bad_code");
  assert.equal((await api("POST", "/words", { words: "ZELDA" })).status, 400);
  assert.equal((await api("POST", `/${a.id}/words`, { name: "Navi" }, "0".repeat(32))).status, 404);
  // le code de liaison le donne aussi
  const link = await api("POST", `/${a.id}/link`, null, a.key);
  assert.equal((await api("POST", `/link/${link.code}`)).words, a.words);
  // sauvegarde faite par un jeu d'avant : pas de code, puis un code des que le nouveau jeu le demande
  const old = await api("POST", "", { data: "ASTP1:vieux" });
  assert.ok(old.id && old.words === undefined);
  assert.equal((await api("PUT", `/${old.id}`, { data: "ASTP1:vieux2", base: 1 }, old.key)).words, undefined);
  const w = await api("POST", `/${old.id}/words`, { name: "Saria", words: "" }, old.key);
  assert.equal(readWords(w.words), w.words);
  assert.equal((await api("POST", `/${old.id}/words`, { name: "Saria", words: "" }, old.key)).words, w.words);
  // coupee : le code ne donne plus rien ; reactivee : le meme revient, sauf s'il sert a un autre
  await api("DELETE", `/${a.id}`, null, a.key);
  assert.equal((await api("POST", "/words", { words: a.words })).status, 404);
  assert.equal((await api("POST", "", { data: "ASTP1:trois", name: "Navi", words: a.words })).words, a.words);
  ip++;
  const other = await api("POST", "", { data: "ASTP1:autre", name: "Voleur", words: a.words });
  assert.ok(other.words !== a.words && readWords(other.words));
  assert.equal(codes().length, 3);
  // rangee compressee, rendue a l'identique ; une sauvegarde d'avant, en texte, se lit toujours
  const text = `ASTP1:${btoa("(\n    version: 5,\n    stages: {},\n    rupees: 123,\n)\n".repeat(200))}`;
  const big = await api("POST", "", { data: text, name: "Ruto", words: "" });
  const kept = () => DB.raw.prepare(`SELECT data FROM saves WHERE id = ?`).get(big.id).data;
  assert.ok(kept() instanceof Uint8Array && kept().length < text.length / 20);
  assert.equal((await api("GET", `/${big.id}`, null, big.key)).data, text);
  assert.equal((await api("POST", "/words", { words: big.words })).data, text);
  const clash = await api("PUT", `/${big.id}`, { data: "ASTP1:abc", base: 9 }, big.key);
  assert.deepEqual([clash.error, clash.data], ["conflict", text]);
  DB.raw.prepare(`UPDATE saves SET data = ? WHERE id = ?`).run(text, big.id);
  assert.equal((await api("GET", `/${big.id}`, null, big.key)).data, text);
  // recherche en masse : meme limite que les envois de scores
  let last;
  for (let k = 0; k < 60; k++) last = await api("POST", "/words", { words: "ZELDA LINK MOON OCEAN HERO" });
  assert.equal(last.status, 429);
});

// 1.7.0 : audit de la 1.6.1
const noCache = () => { globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } }; };
const claimOf = (env) => async (key, token) => (await worker.fetch(new Request("http://x/api/daily/claim", { method: "POST", body: JSON.stringify({ key, token }) }), env)).json();

test("1.7.0 : memes scores a la meme seconde : la place annoncee est celle du classement", async () => {
  noCache();
  const DB = fakeD1();
  const env = { DB, STAGES: "desert" };
  for (const n of ["Ana", "Bob", "Cid"]) DB.raw.prepare(`INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, verified)
    VALUES ('desert', '1.6.1', ?, 100, 300, 50, 10, 0, 0, 'link', 1, 1, '', 5, 1)`).run(n);
  const board = async (me) => (await worker.fetch(new Request(`http://x/api/scores?map=desert${me ? `&me=${me}` : ""}`), env)).json();
  assert.deepEqual((await board()).scores.map((e) => [e.rank, e.name]), [[1, "Ana"], [2, "Bob"], [3, "Cid"]]);
  const row = DB.raw.prepare(`SELECT * FROM scores WHERE name = ?`);
  for (const [n, rank] of [["Ana", 1], ["Bob", 2], ["Cid", 3]]) assert.equal(await rankOf(DB, "desert", 1, row.get(n)), rank);
});

test("1.7.0 : defi du jour, egalite a la meme seconde : podium, palmares et primes concordent", async () => {
  noCache();
  const DB = fakeD1();
  const env = { DB, STAGES: "hyrule_field" };
  const claim = claimOf(env);
  const day = Math.floor(Date.now() / 1000 / 86400) - 3;
  for (const k of "dabc") DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, verified) VALUES (?, ?, ?, 100, 300, 10, 1, 1, 1)`).run(day, await sha(k.repeat(32)), k);
  const podium = (await (await worker.fetch(new Request("http://x/api/daily/history?days=all"), env)).json()).days[0].scores.map((e) => e.name);
  assert.deepEqual(podium, ["d", "a", "b"]);
  const medals = (await (await worker.fetch(new Request("http://x/api/daily/medals"), env)).json()).medals;
  assert.deepEqual(medals.map((m) => [m.name, m.gold, m.silver, m.bronze]), [["d", 1, 0, 0], ["a", 0, 1, 0], ["b", 0, 0, 1]]);
  const paid = [];
  for (const k of "cbad") paid.push(...(await claim(k.repeat(32))).rewards.map((x) => [k, x.rank, x.rupees]));
  assert.deepEqual(paid, [["c", 4, 100000], ["b", 3, 250000], ["a", 2, 500000], ["d", 1, 1000000]]);
});

test("1.7.0 : defi du jour : une partie envoyee a la derniere seconde et verifiee apres ne fait pas deux premiers prix", async (t) => {
  noCache();
  const DB = fakeD1();
  const env = { DB, LATEST: "1.4.5", STAGES: "hyrule_field", VERIFY_KEY: "k", DIFF_MULTS: "0.6,1,1.6,2.5", DIFF_HP: "0.7,1,1.4,2", SEAL_IDS: "", SEAL_BONUSES: "", SEAL_HP: "" };
  const claim = claimOf(env), key = (c) => c.repeat(32);
  const day = 20000, end = (day + 1) * DAY + GRACE;
  t.mock.timers.enable({ apis: ["Date"], now: (end - 1) * 1000 });
  DB.raw.prepare(`INSERT INTO daily_days (day, map, character, seals, seed, difficulty) VALUES (?, 'hyrule_field', 'link', '', 42, 2)`).run(day);
  const send = async (c, kills) => {
    const s = { ...base, version: "1.4.5", name: `P${c}`, day, key: key(c), kills, difficulty: 2, mult: 1.6, kw: 1.4, won: false, bosses: 0, time: 200, level: 20, falls: 0, seals: [] };
    s.replay = JSON.stringify({ format: 1, version: "1.4.5", map: s.map, character: "link", seed: 42, difficulty: 2, input_z: "", acts: [], kills });
    s.score = expectedScore(s);
    return (await worker.fetch(new Request("http://x/api/daily", { method: "POST", headers: { "Content-Type": "application/json", "CF-Connecting-IP": c }, body: JSON.stringify(s) }), env)).status;
  };
  const verifyOne = async (c) => {
    const w = DB.raw.prepare(`SELECT id, score FROM daily_wait WHERE name = ?`).get(`P${c}`);
    await worker.fetch(new Request("http://x/api/verify", { method: "POST", headers: { Authorization: "Bearer k", "Content-Type": "application/json" }, body: JSON.stringify({ table: "daily_wait", id: w.id, ok: true, got: w.score, score: w.score }) }), env);
  };
  for (const [c, kills] of [["a", 500], ["b", 400], ["c", 300], ["d", 200]]) {
    assert.equal(await send(c, kills), 200);
    await verifyOne(c);
  }
  assert.equal(await send("e", 600), 200);
  assert.deepEqual(await claim(key("a")), { ok: true, rewards: [], pending: [] }, "jour pas encore fige");
  t.mock.timers.setTime(end * 1000);
  assert.equal(await send("f", 700), 400, "jour fige");
  // le podium attend la partie de E ; la participation, non ; E sait que son jour sera paye
  assert.deepEqual(await claim(key("a")), { ok: true, rewards: [], pending: [day] });
  assert.deepEqual(await claim(key("e")), { ok: true, rewards: [], pending: [day] });
  assert.deepEqual((await claim(key("d"))).rewards.map((x) => [x.rank, x.rupees]), [[4, 100000]]);
  await verifyOne("e");
  const paid = [];
  for (const c of "abce") paid.push(...(await claim(key(c))).rewards.map((x) => [c, x.rank, x.rupees]));
  assert.deepEqual(paid, [["a", 2, 500000], ["b", 3, 250000], ["c", 4, 100000], ["e", 1, 1000000]]);
  for (const c of "abcde") assert.deepEqual(await claim(key(c)), { ok: true, rewards: [], pending: [] });
});

test("1.7.0 : defi du jour : une partie jamais verifiee ne bloque pas le podium plus d'un jour", async (t) => {
  noCache();
  const DB = fakeD1();
  const claim = claimOf({ DB, STAGES: "hyrule_field" });
  const day = 20000, end = (day + 1) * DAY + GRACE, h = await sha("a".repeat(32));
  t.mock.timers.enable({ apis: ["Date"], now: end * 1000 });
  DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, verified) VALUES (?, ?, 'a', 100, 300, 10, 1, 1, 1)`).run(day, h);
  DB.raw.prepare(`INSERT INTO daily_wait (day, key_hash, name, score, time, kills, won, created) VALUES (?, 'x', 'x', 200, 300, 10, 1, ?)`).run(day, end - 1);
  assert.deepEqual(await claim("a".repeat(32)), { ok: true, rewards: [], pending: [day] });
  t.mock.timers.setTime((end - 1 + DAY) * 1000);
  assert.deepEqual((await claim("a".repeat(32))).rewards.map((x) => x.rupees), [1000000]);
});

test("1.7.0 : defi du jour : reponse perdue : la meme demande redonne la recompense, une autre jamais", async () => {
  noCache();
  const DB = fakeD1();
  const claim = claimOf({ DB, STAGES: "hyrule_field" });
  const day = Math.floor(Date.now() / 1000 / 86400) - 3, k = "a".repeat(32);
  const add = async (d) => DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, verified) VALUES (?, ?, 'a', 100, 300, 10, 1, 1, 1)`).run(d, await sha(k));
  await add(day);
  const first = await claim(k, 123456789012);
  assert.equal(first.rewards[0].rupees, 1000000);
  assert.deepEqual(await claim(k, 123456789012), first, "reponse perdue");
  assert.deepEqual((await claim(k, 99)).rewards, [], "demande suivante, ou autre appareil");
  assert.deepEqual((await claim(k)).rewards, [], "jeu 1.6.1");
  // jeu 1.6.1 (sans token) : paye une fois, comme avant
  await add(day - 1);
  assert.equal((await claim(k)).rewards.length, 1);
  assert.deepEqual([(await claim(k)).rewards, (await claim(k, 1)).error, (await claim(k, "x")).error], [[], "bad_request", "bad_request"]);
});

test("1.7.0 : au-dela de 450 Mo : 100 replays par classement montre ; ni parties en attente, ni derniers records", async () => {
  const DB = fakeD1();
  const add = (name, score, id, verified = 1, record = 0) => {
    DB.raw.prepare(`INSERT INTO replays (id, data, created) VALUES (?, 'x', 1)`).run(id);
    DB.raw.prepare(`INSERT INTO scores (map, version, name, score, time, kills, level, bosses, won, character, difficulty, mult, ip, created, replay, verified, record)
      VALUES ('desert', '1.6.1', ?, ?, 300, 50, 10, 0, 0, 'link', 1, 1, '', 1, ?, ?, ?)`).run(name, score, id, verified, record);
  };
  // 120 joueurs, trois parties chacun
  for (let i = 0; i < 360; i++) add(`P${Math.floor(i / 3)}`, 10000 - i, `r${i}`);
  add("Wait", 5, "wait", 0);
  add("P3", 6, "rec", 1, 1);
  DB.size = 460e6;
  await cleanup(DB, 1e9);
  const kept = new Set(DB.raw.prepare(`SELECT id FROM replays`).all().map((x) => x.id));
  for (let p = 0; p < 120; p++) assert.equal(kept.has(`r${p * 3}`), p < 100, `P${p}`);
  assert.ok(kept.has("wait") && kept.has("rec"));
  assert.equal(kept.size, 102);
});

test("1.7.0 : defi du jour : le replay des trois du podium reste, meme avec un pseudo sur deux appareils", async () => {
  const DB = fakeD1();
  const add = (kh, name, score, verified = 1) => {
    DB.raw.prepare(`INSERT INTO replays (id, data, created) VALUES (?, 'x', 1)`).run(kh);
    DB.raw.prepare(`INSERT INTO daily (day, key_hash, name, score, time, kills, won, created, replay, verified) VALUES (100, ?, ?, ?, 1, 1, 0, 1, ?, ?)`).run(kh, name, score, kh, verified);
  };
  add("a1", "Ana", 9), add("a2", "ana", 8), add("x", "Faux", 10, 0), add("b", "Bob", 7), add("c", "Cid", 7), add("d", "Dan", 7);
  await DB.batch(dropReplays(DB, 110));
  assert.deepEqual(DB.raw.prepare(`SELECT id FROM replays ORDER BY id`).all().map((x) => x.id), ["a1", "b", "c"]);
});

test("1.7.0 : empreintes d'adresse effacees au bout de 30 jours partout, sans attendre un nouvel envoi", async () => {
  const DB = fakeD1();
  const now = 1e9, old = now - 31 * DAY, recent = now - 29 * DAY;
  for (const [id, at] of [["old", old], ["new", recent]]) {
    DB.raw.prepare(`INSERT INTO saves (id, key_hash, data, rev, ip, created, updated) VALUES (?, 'k', 'd', 1, 'iphash', ?, ?)`).run(id, at, at);
    DB.raw.prepare(`INSERT INTO rejected (tbl, row, got, created) VALUES ('scores', ?, 1, ?)`).run(JSON.stringify({ name: id, ip: "iphash", score: 5 }), at);
  }
  DB.raw.prepare(`INSERT INTO rejected (tbl, row, got, created) VALUES ('daily_wait', '{"name":"d"}', 1, ?)`).run(old);
  await cleanup(DB, now);
  assert.deepEqual(DB.raw.prepare(`SELECT id, ip FROM saves ORDER BY id`).all().map((x) => [x.id, x.ip]), [["new", "iphash"], ["old", ""]]);
  assert.deepEqual(DB.raw.prepare(`SELECT row FROM rejected ORDER BY id`).all().map((x) => JSON.parse(x.row)), [{ name: "old", ip: "", score: 5 }, { name: "new", ip: "iphash", score: 5 }, { name: "d" }]);
});

// 1.7.0 : Master Quest : le plus de stages gagnes, puis le plus longtemps ; une ligne par joueur ; rubis du record une seule fois
test("1.7.0 : classement de la Master Quest", async () => {
  globalThis.caches = { default: { delete: async () => true, match: async () => undefined, put: async () => {} } };
  const env = { DB: fakeD1(), LATEST: "1.7.0", MIN_VERSION: "1.7.0", VERIFY_KEY: "s3cret", FINAL_AT: "570", STAGES: "hyrule_field,desert,swamp,boss_rush" };
  const keys = {};
  const tree = "inside_deku";
  let ip = 0, seed = 0;
  const auth = { Authorization: "Bearer s3cret", "Content-Type": "application/json" };
  const pending = async () => (await (await worker.fetch(new Request("http://x/api/verify/pending?version=1.7.0", { headers: auth }), env)).json()).runs;
  const settle = async (q, ok) => (await worker.fetch(new Request("http://x/api/verify", { method: "POST", headers: auth, body: JSON.stringify({ table: "quests", id: q.id, seed: q.quest.seed, ok, got: 0 }) }), env)).status;
  const verifyQuests = async () => { for (const q of await pending()) assert.equal(await settle(q, true), 200); };
  const last = (s, game = s.wins + 1, o = {}) => JSON.stringify({ format: 1, version: s.version, map: game > s.wins ? s.fell : s.stages.at(-1), character: s.character, input_z: "", acts: [], mods: { quest: { game } }, ...o });
  const post = async (o) => (await worker.fetch(new Request("http://x/api/quest", { method: "POST", headers: { "Content-Type": "application/json", "CF-Connecting-IP": `q${ip++}` }, body: JSON.stringify(o) }), env)).json();
  const order = ["desert", "swamp", "hyrule_field"];
  // le premier dans l'arbre, puis le tour
  const nth = (k) => (k ? order[(k - 1) % 3] : tree);
  const make = (...a) => { const s = bare(...a); return { replay: last(s), ...s }; };
  const bare = (name, wins, time, o = {}) => ({
    version: "1.7.0", name, key: keys[name], seed: `176${seed++}0000000000000000`.slice(0, 19), character: "link", wins, time, kills: 9000, level: 90, title: 0,
    stages: Array.from({ length: wins }, (_, k) => nth(k)), fell: nth(wins), build: { weapons: [["sword", 8]], items: [], relics: [], skin: "" }, ...o,
  });
  const send = async (...a) => {
    const j = await post(make(...a));
    if (j.key) keys[a[0]] = j.key;
    await verifyQuests();
    return [j.rank, j.record, j.prize ?? 0];
  };
  const board = async (q = "") => (await worker.fetch(new Request(`http://x/api/quest?${q}`), env)).json();
  assert.deepEqual(await send("Ana", 2, 1300), [1, true, 1000000], "premier record");
  assert.deepEqual(await send("Bob", 2, 1250), [2, false, 0], "a egalite, le plus longtemps est devant");
  const win = make("Bob", 4, 2600);
  const first = await post(win);
  // en attente : cachee, l'ancienne reste montree ; son replay est celui de la partie ou il meurt
  assert.deepEqual((await board()).runs.map((r) => [r.name, r.wins]), [["Ana", 2], ["Bob", 2]]);
  const [q] = await pending();
  assert.deepEqual([q.table, q.quest.wins, q.quest.fell, JSON.parse(q.replay).mods.quest.game], ["quests", 4, win.fell, 5]);
  assert.deepEqual([first.rank, first.record, first.prize], [1, true, 5000000], "record d'un autre battu");
  assert.deepEqual(await post(win), first, "reponse perdue : la meme");
  assert.equal(await settle({ id: q.id, quest: { seed: "1" } }, true), 404, "remplacee pendant la verification");
  await verifyQuests();
  assert.deepEqual(await send("Bob", 5, 3000), [1, true, 0], "le sien, ameliore");
  // refusee : hors du classement, la precedente reste ; les replays encore montres sont gardes
  await post(make("Bob", 9, 9000));
  assert.equal(await settle((await pending())[0], false), 200);
  assert.deepEqual((await board()).runs.map((r) => [r.name, r.wins]), [["Bob", 5], ["Ana", 2]]);
  await env.DB.batch(dropReplays(env.DB, 30000));
  const kept = env.DB.raw.prepare(`SELECT id FROM replays ORDER BY id`).all().map((x) => x.id);
  assert.deepEqual(kept, (await board()).runs.map((r) => r.replay).sort());
  // jeu ferme deux fois pendant un stage : la derniere partie gagnee
  const cut = make("Dan", 2, 1290);
  assert.equal((await post({ ...cut, replay: last(cut, 2) })).ok, true);
  assert.equal(await settle((await pending())[0], false), 200);
  assert.deepEqual(await send("Bob", 1, 700), [1, false, 0], "moins bien : sa meilleure reste");
  const b = await board("me=ana");
  assert.deepEqual(b.runs.map((r) => [r.rank, r.name, r.wins]), [[1, "Bob", 5], [2, "Ana", 2]]);
  assert.deepEqual([b.runs[1].stages, b.runs[1].fell, b.runs[1].build.weapons], [[tree, "desert"], "swamp", [["sword", 8]]]);
  // impossibles
  for (const [why, o] of [
    ["implausible", { time: 900 }], ["implausible", { time: 99999 }], ["implausible", { kills: 900000 }], ["bad_request", { stages: [tree] }], ["bad_request", { stages: ["desert", "swamp"] }], ["bad_request", { stages: [tree, tree] }], ["bad_request", { wins: 0, stages: [] }],
    ["bad_request", { stages: [tree, "boss_rush"] }], ["implausible", { stages: [tree, "desert"], fell: "desert" }], ["bad_request", { seed: 12 }], ["bad_request", { build: { weapons: 3 } }],
    ["bad_request", { replay: undefined }], ["bad_request", { replay: "{" }], ["bad_request", { replay: last(make("Cid", 2, 1300), 1) }], ["bad_request", { replay: last(make("Cid", 2, 1300), 3, { god: true }) }],
    ["bad_request", { replay: last(make("Cid", 2, 1300), 3, { map: "desert" }) }], ["old_version", { version: "1.6.1" }], ["bad_name", { name: "<b>" }], ["name_taken", { name: "Ana" }],
  ]) assert.equal((await post(make("Cid", 2, 1300, o))).error, why, JSON.stringify(o));
  // le tour a commence dans la quete d'avant : deux restaient, puis un tour entier ; un stage revenu trop tot, non
  const tour = (...v) => questCheck({ wins: v.length, kills: 9000, level: 90, time: v.length * 700, seed: "1", stages: [tree, ...v.slice(0, -1)], fell: v.at(-1) }, env);
  assert.equal(tour("desert", "swamp", "desert", "hyrule_field", "swamp", "hyrule_field"), null);
  assert.equal(tour("desert", "swamp", "desert", "swamp", "desert"), "implausible");
  // profil renomme, deux appareils reunis : sa meilleure quete, une seule fois
  const res = await worker.fetch(new Request("http://x/api/name", { method: "POST", headers: { "CF-Connecting-IP": "z" }, body: JSON.stringify({ key: keys.Ana, name: "Zed", old: [keys.Bob] }) }), env);
  assert.equal(res.status, 200, await res.text());
  assert.deepEqual((await board()).runs.map((r) => [r.rank, r.name, r.wins]), [[1, "Zed", 5]]);
});

// 1.7.0 : premier stage de la Master Quest : son classement a lui. Seul : la premiere partie d'une quete ; en coop : une partie ordinaire
test("1.7.0 : classement de l'arbre Mojo", () => {
  const map = "inside_deku";
  const s = { map, version: "1.7.0", name: "Ana", character: "link", players: 1 };
  const rep = (o) => JSON.stringify({ format: 1, version: "1.7.0", map: s.map, character: "link", input_z: "", acts: [], ...o });
  const quest = (game) => ({ mods: { quest: { game } } });
  const ok = (o, more = {}) => replayOf({ ...s, ...more, replay: rep({ map: more.map ?? map, ...o }) }) !== null;
  assert.ok(ok(quest(1)));
  assert.ok(!ok(quest(2)), "pas la premiere partie de la quete");
  assert.ok(!ok({ mods: {} }), "stage lance hors d'une quete");
  // defi du jour tombe sur l'arbre Mojo : une partie ordinaire, jamais une partie de quete
  const daily = (o) => replayOf({ ...s, replay: rep(o) }, true) !== null;
  assert.ok(daily({ mods: {} }) && !daily(quest(1)));
  assert.ok(!ok(quest(1), { map: "desert" }) && !ok(quest(4), { map: "desert" }), "une partie de quete n'a pas de score ailleurs");
  assert.ok(ok({ mods: {} }, { map: "desert" }));
  const duo = { players: 2, team: ["Ana", "Bob"], character: "link,zelda" };
  const coop = { coop: { heroes: [{ character: "link" }, { character: "zelda" }] } };
  assert.ok(ok(coop, duo) && !ok({ ...coop, ...quest(1) }, duo));
  // jamais tire pour la suite de la quete
  assert.equal(questCheck({ wins: 1, kills: 9000, level: 90, time: 1300, seed: "1", stages: [map], fell: map }, { STAGES: `desert,swamp,${map}`, FINAL_AT: "570" }), "bad_request");
});
