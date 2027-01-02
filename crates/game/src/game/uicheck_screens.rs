//! Verification des placements (`--uicheck`) : remplit le monde au maximum, puis dessine chaque
//! ecran dans toutes les langues et plusieurs formats de vue, et signale chevauchements, textes
//! qui depassent et caracteres manquants. Sorti de game.rs (outil de developpement).
use super::*;
use sim::defs::Stat;

/// Bonus pousses a l'extreme (ecrans `caps_<sorte>_...`) : aucun, tout en malus, au maximum, au-dela.
const CAPS: [&str; 4] = ["rien", "malus", "max", "plus"];

/// Boss de fin a bouclier (immunise au controle), `rows` rangees de coeurs (24 coeurs au plus, tous les bonus reunis), `count` rubis et
/// ennemis vaincus : le haut de l'ecran au plus charge (ecrans `jeu_boss_<rangees>_<compteurs>`, `--menu boss_hud`).
pub(super) fn boss_test(w: &mut World, rows: u32, count: u32) {
    if let Some(k) = w.content.enemy_index("flail_knight") {
        let i = w.spawn_enemy(k, w.player.pos + Vec2::new(0.0, 90.0));
        w.horde.cc_lock[i] = 99.0;
        let uid = w.horde.uid[i];
        (w.boss_uid, w.final_uid, w.final_at) = (Some(uid), Some(uid), Some((w.time, 0)));
    }
    let p = &mut w.player;
    p.max_hp = (rows as f32 * 100.0).min(240.0);
    p.hp = p.max_hp - 5.0;
    (p.rupees, p.kills) = (count, count);
    w.mods.revives = 2;
}

/// 1.6.1 : jauge de combo a `secs` secondes (`--menu combo:14`, ecrans `jeu_combo_<palier>`).
pub(super) fn combo_test(w: &mut World, secs: f32) {
    let c = &w.content.rules.combo;
    let tier = if secs >= c.full { 2 } else { (secs >= c.half) as u8 };
    let p = &mut w.player;
    (p.combo_t, p.combo_tier, p.kill_t) = (secs.min(c.full), tier, 0.0);
}

/// Bonus de partie qui amenent chaque caracteristique du joueur a cet extreme. Au-dela : les plus gros totaux possibles
/// (boutique, offrandes, reliques et objets au complet).
fn caps_test(w: &World, kind: &str) -> Vec<(Stat, f32)> {
    let far = [
        (Stat::Might, -0.3, 1.47),
        (Stat::Area, -0.25, 1.27),
        (Stat::Cooldown, 0.2, -0.36),
        (Stat::Amount, -2.0, 4.0),
        (Stat::Duration, -0.25, 1.6),
        (Stat::Speed, -0.25, 1.05),
        (Stat::MoveSpeed, -0.2, 1.03),
        (Stat::MaxHp, -15.0, 155.0),
        (Stat::Armor, -2.5, 17.5),
        (Stat::Magnet, -0.5, 3.92),
        (Stat::DashCooldown, 0.2, -0.95),
        (Stat::Regen, -0.1, 1.3),
        (Stat::Luck, -0.3, 1.5),
        (Stat::Growth, -0.6, 0.92),
    ];
    let now = w.bonus();
    let to = |(s, low, high): (Stat, f32, f32)| match kind {
        "malus" => low,
        "max" => w.content.rules.cap(s).unwrap_or(high),
        "plus" => high,
        _ => 0.0,
    };
    w.mods.stats.iter().copied().chain(far.map(|f| (f.0, to(f) - now.get(f.0)))).collect()
}

impl Game {
    /// Verification des placements : tous les ecrans, toutes les langues, plusieurs formats de vue.
    pub(super) fn ui_check(&mut self, ctx: &mut Ctx) {
        use crate::uicheck::{Report, VIEWS};
        let real_view = ctx.view;
        let c = self.content.clone();
        // Options : libelle le plus long du mode performances (« ... 30 FPS »)
        self.settings.perf = 2;
        // format d'image : « 4:3, bandes noires »
        (ctx.aspect, self.settings.bezel) = (engine::gfx::Aspect::Classic, 0);
        // monde rempli au maximum : 6 armes, 6 objets, gros compteurs, boss
        let mut picks = 0;
        for k in 0..c.weapons.len() as u16 {
            if !c.weapons[k as usize].evolved && picks < 6 {
                self.world.apply_offer(Offer::NewWeapon(k));
                for _ in 0..8 {
                    self.world.apply_offer(Offer::UpgradeWeapon(k));
                }
                picks += 1;
            }
        }
        for k in 0..c.passives.len().min(6) as u16 {
            self.world.apply_offer(Offer::NewPassive(k));
        }
        let p = &mut self.world.player;
        p.level = 99;
        p.kills = 99_999;
        p.rupees = 9_999;
        self.world.time = 599.0;
        if let Some(h) = c.enemy_index("hinox") {
            let at = self.world.player.pos + Vec2::new(60.0, 0.0);
            let i = self.world.spawn_enemy(h, at);
            self.world.boss_uid = Some(self.world.horde.uid[i]);
        }
        let mut offers: Vec<Offer> = (0..c.weapons.len() as u16).map(Offer::NewWeapon).collect();
        offers.extend((0..c.passives.len() as u16).map(Offer::NewPassive));
        offers.extend((0..c.weapons.len() as u16).filter(|&k| self.world.weapon_level(k).is_some()).map(Offer::UpgradeWeapon));
        offers.extend([Offer::Heal, Offer::Rupees]);
        let evo = c.weapons.iter().enumerate().find_map(|(k, w)| {
            let e = w.evolution.as_ref()?;
            Some((k as u16, c.weapon_index(&e.into)?))
        });
        self.menu_t = 5.0;
        // profil fictif : premier stage gagne, le suivant vient de s'ouvrir
        if let Some(first) = self.stage_ids.first().cloned() {
            let r = self.profile.stages.entry(first).or_default();
            r.wins = 1;
            r.runs = 3;
            r.best_time = 512.0;
        }
        self.last_banked = 1234;
        for id in chars::roster(&self.content) {
            self.profile.char_log.insert(id, crate::charstats::CharStats { runs: 1234, wins: 567, best: 9_876_543 });
        }
        self.last_unlocked = self.stage_ids.get(1).cloned();
        // pire cas de l'ecran de victoire : toutes les reliques et beaucoup de personnages d'un coup
        self.last_relics = self.meta.relics.iter().map(|r| r.id.clone()).collect();
        self.last_chars = chars::roster(&self.content).into_iter().take(8).collect();
        self.last_modes = vec!["ui.minish_name", "ui.master_quest"];
        self.last_trophies = vec![("characters", 0), ("elites", 1), ("master_sword", 2), ("chests", 1), ("quest", 0), ("minish", 1)];
        // boutique : un peu de tout (niveaux, benediction, relique equipee, Sceau actif)
        self.profile.rupees = 98765;
        if let Some(it) = self.meta.shop.first() {
            self.profile.shop.insert(it.id.clone(), it.max);
        }
        if let Some(it) = self.meta.shop.get(1) {
            self.profile.shop.insert(it.id.clone(), 2);
        }
        if let Some(b) = self.meta.blessings.first() {
            self.profile.blessings.insert(b.id.clone());
        }
        if let Some(r) = self.meta.relics.first() {
            self.profile.relics.insert(r.id.clone());
            self.profile.equipped.push(r.id.clone());
        }
        if let Some(s) = self.meta.seals.first() {
            self.profile.seals.insert(s.id.clone());
        }
        // Sceau du hasard actif (son tirage dans le detail) et Avis de recherche du jour (page a part)
        if let Some(s) = &self.meta.luck {
            self.profile.seals.insert(s.id.clone());
        }
        chars::refresh_wanted(&self.content, &mut self.profile, 1);
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        for (k, id) in self.content.enemy_ids.iter().enumerate() {
            if k % 2 == 0 {
                self.profile.bestiary.insert(id.clone(), 123456);
            }
        }
        for id in self.content.weapon_ids.iter().chain(&self.content.passive_ids).step_by(2) {
            self.profile.armory.insert(id.clone(), 99);
        }
        self.profile.totals.kills = 9_876_543;
        self.profile.totals.time = 360000.0;
        // joueurs et classements : noms les plus larges, scores sur le premier stage, classement mondial plein
        self.profile.name = "WWWWWWWWWWWW".into();
        self.profile.avatar = 19;
        let first = self.stage_ids.first().cloned().unwrap_or_default();
        // 1.2.1 : equipement le plus charge (6 armes et 6 objets au niveau max, 5 reliques) et tous les Sceaux
        let full = crate::profile::Build {
            weapons: self.content.weapon_ids.iter().rev().take(6).map(|id| (id.clone(), 99)).collect(),
            items: self.content.passive_ids.iter().take(6).map(|id| (id.clone(), 99)).collect(),
            relics: self.meta.relics.iter().take(5).map(|r| r.id.clone()).collect(),
            skin: String::new(),
        };
        let all_seals: Vec<String> = self.meta.seals.iter().chain(&self.meta.luck).map(|s| s.id.clone()).collect();
        for k in 0..profiles::KEEP_SCORES {
            let rec = ScoreRecord {
                score: 9_876_543 - k as u64 * 1000,
                time: 3599.0,
                kills: 99_999,
                level: 99,
                bosses: 9,
                won: k % 2 == 0,
                character: self.opts.character.clone(),
                difficulty: 3,
                mult: 2.5,
                kw: Some(3.0),
                boss: Some((99_998, 570.0, 50)),
                falls: Some(0),
                version: "10.20.30".into(),
                published: k == 1,
                team: Vec::new(),
                seals: Some(all_seals.clone()),
                build: Some(full.clone()),
                replay: Some("x".into()),
                rupees: Some(99_999),
                fusions: Some(3_000),
                combo: Some(57),
                mid: Some(59.99),
                down: Some(599.99),
                ..Default::default()
            };
            self.profile.add_score(&first, rec);
        }
        self.last_score = Some((9_876_543, true));
        self.last_parts =
            Some(crate::profile::ScoreParts { kills: 1_234_560, time: 10_000, bosses: 2_000, won: 5_000, fast: 46, clean: 250_000, mult: 2.5, flat: false, fusions: 30_000, combo: 45_600, mid: 100_000, mid_fight: 59.99, rupees: 999_990, guest: 676_767, down: 599.99, fight: 29.99 });
        self.slots = (0..profiles::SLOTS)
            .map(|k| {
                let mut p = Profile::fresh(k, "WWWWWWWWWWWW", k * 3);
                p.scores = self.profile.scores.clone();
                p.totals.time = 360000.0;
                p.totals.kills = 9_876_543;
                Some(p)
            })
            .collect();
        let entries: Vec<online::Entry> = (1..=100)
            .map(|r| online::Entry {
                rank: r,
                name: "WWWWWWWWWWWW".into(),
                score: 99_999_999 - r as u64,
                character: self.opts.character.clone(),
                time: 3599.0,
                kills: 99_999,
                won: true,
                difficulty: 3,
                // titres longs (tous les niveaux) dans le detail
                title: r % 4,
                seals: Some(all_seals.clone()),
                build: Some(full.clone()),
                replay: Some("x".into()),
                // une ligne sur deux : partie d'une version precedente (mention sous le detail, pas de Revoir)
                version: if r % 2 == 0 { "1.3.2".into() } else { String::new() },
                falls: Some(12),
                // une ligne sur trois : partie d'avant la 1.5.1 (ni rubis, ni instants exacts)
                parts: Some(crate::profile::ScoreParts {
                    kills: if r % 3 == 1 { 9_999_990 } else { 5_199_896 }, // 99 998 avant le boss final (Heros, tous les Sceaux)
                    time: 36_000,
                    bosses: 9_000,
                    won: 5_000,
                    fast: if r % 3 == 0 { 52 } else { 0 },
                    clean: 250_000,
                    mult: 8.75,
                    flat: true,
                    rupees: if r % 3 == 0 { 0 } else { 999_990 },
                    fusions: if r % 3 == 0 { 0 } else { 30_000 },
                    combo: if r % 3 == 0 { 0 } else { 45_600 },
                    mid: if r % 3 == 0 { 0 } else { 100_000 },
                    mid_fight: if r % 3 == 0 { 0.0 } else { 59.99 },
                    guest: if r % 2 == 0 { 150_000 } else { 0 },
                    down: if r % 3 == 0 { 0.0 } else { 659.99 },
                    fight: if r % 3 == 0 { 0.0 } else { 89.99 },
                }),
                marks: Vec::new(),
            })
            .collect();
        // 1.3.0 : place du joueur hors du top (ligne en tete, rang large)
        let me = online::Entry { rank: 99_999, name: self.profile.name.clone(), ..entries[0].clone() };
        let board = online::Board { me: Some(me), scores: entries };
        // coop a 4 : pseudos les plus larges, tous les personnages
        let team = vec!["WWWWWWWWWWWW".to_string(); 4];
        let team_chars = [self.opts.character.as_str(); 4].join(",");
        let mut coop_board = board.clone();
        for e in &mut coop_board.scores {
            e.name = team.join(crate::scores::TEAM_SEP);
            e.character = team_chars.clone();
        }
        // 1.3.0 : palmares du defi et Legendes d'Hyrule : pseudos et nombres les plus larges
        let medals: Vec<online::Medal> = (1..=12u32)
            .map(|k| online::Medal { rank: k, name: "WWWWWWWWWWWW".into(), gold: 999, silver: 999, bronze: 999, played: 9999, title: k % 9 })
            .collect();
        let me = Some(online::Medal { rank: 99_999, name: self.profile.name.clone(), ..medals[0].clone() });
        self.online.medals.set(NetStatus::Done(online::Medals { medals: medals.clone(), me: me.clone() }));
        self.online.legends.set(NetStatus::Done(online::Legends { solo: medals.clone(), solo_me: me.clone(), coop: medals, coop_me: me }));
        // 1.3.3 : historique des podiums : 7 jours (le plus ancien : « il y a 7 jours »), stages differents
        let today = crate::profile::today();
        let days = (1..=7u32)
            .map(|k| online::HistoryDay {
                day: today - k,
                map: self.stage_ids.get(k as usize % self.stage_ids.len().max(1)).cloned().unwrap_or_default(),
                character: self.opts.character.clone(),
                seals: all_seals.clone(),
                scores: board.scores.iter().take(3).cloned().collect(),
            })
            .collect();
        self.online.history.set(NetStatus::Done(online::History { days }));
        for k in 0..profiles::KEEP_SCORES {
            let rec = ScoreRecord { score: 99_999_999 - k as u64, time: 3599.0, kills: 99_999, level: 99, bosses: 9, won: true, character: team_chars.clone(), difficulty: 3, mult: 2.5, kw: Some(3.0), boss: None, falls: None, version: "10.20.30".into(), published: k == 1, team: team.clone(), ..Default::default() };
            self.profile.add_score(&first, rec);
        }
        // 1.5.3 : historique : stage, defi du jour publie, coop, Boss Rush perdu
        let widest = self.stage_ids.iter().max_by_key(|id| crate::stages::stage_name(&self.lang, id).len()).cloned().unwrap_or_default();
        let old = ScoreRecord { score: 99_999_999, time: 3599.0, kills: 99_999, level: 99, won: true, character: self.opts.character.clone(), difficulty: 3, falls: Some(0), at: 1_800_000_000, ..Default::default() };
        let runs = [
            ScoreRecord { daily: Some((20_800, widest.clone())), published: true, seals: Some(all_seals.clone()), ..old.clone() },
            ScoreRecord { character: team_chars.clone(), team: team.clone(), at: profiles::now(), ..old.clone() },
            old.clone(),
        ];
        let mut runs: Vec<crate::runs::Run> = runs.into_iter().map(|rec| crate::runs::Run { map: widest.clone(), rec }).collect();
        runs.push(crate::runs::Run { map: stages::RUSH.into(), rec: ScoreRecord { score: 0, won: false, at: 0, ..old } });
        self.runs = Some((self.profile.slot, runs));
        // encre exacte des lettres : pixels de l'atlas
        let mut rep = Report::with_atlas(engine::assets::Atlas::load(&ctx.root).1);
        for code in LANGS {
            self.lang = Lang::load(&ctx.root, code);
            let boss = self.lang.get("ui.boss").to_string();
            for &(w, h) in &VIEWS {
                let view = Vec2::new(w, h);
                ctx.view = view;
                self.world.view_half = view * 0.5;
                self.hud.banner(&boss, GOLD, 5.0);
                let mut screens: Vec<(String, State)> = vec![
                    ("titre".into(), State::Title { sel: 0 }),
                    ("modes".into(), State::Modes { sel: crate::modes::PAST }),
                    ("modes_ferme".into(), State::Modes { sel: crate::modes::QUEST }),
                    ("quete_quitter".into(), State::QuitAsk { item: 3, sel: 0 }),
                    ("quete_perdue".into(), State::QuitAsk { item: 3, sel: 1 }),
                    ("dlc_titre".into(), State::DlcTitle { t: crate::mctitle::DONE, sel: 0 }),
                    ("dlc_titre_retour".into(), State::DlcTitle { t: crate::mctitle::DONE, sel: crate::mctitle::BACK }),
                    ("dlc_titre_souche".into(), State::DlcTitle { t: 1.5, sel: 0 }),
                    ("titre_maj_dispo".into(), State::Title { sel: TITLE_UPDATE }),
                    ("titre_maj_telechargement".into(), State::Title { sel: 0 }),
                    ("titre_maj_prete".into(), State::Title { sel: TITLE_UPDATE }),
                    ("titre_maj_echec".into(), State::Title { sel: 0 }),
                    ("a_propos".into(), State::About { sel: 1, toast: 0.0 }),
                    ("a_propos_lien_ouvert".into(), State::About { sel: 0, toast: 1.0 }),
                    ("options_titre".into(), State::Options { sel: 0, from_title: true }),
                    ("jeu".into(), State::Playing),
                    ("pause".into(), State::Paused { sel: 0 }),
                    ("quitter_recommencer".into(), State::QuitAsk { item: 2, sel: 0 }),
                    ("quitter_titre".into(), State::QuitAsk { item: 3, sel: 1 }),
                    ("pause_bonus".into(), State::Paused { sel: 4 }),
                    ("options".into(), State::Options { sel: 3, from_title: false }),
                    ("fin".into(), State::Dead { t: 2.0, sel: 0 }),
                    ("fin_replay".into(), State::Dead { t: 2.0, sel: 2 }),
                ];
                for (k, chunk) in offers.chunks(3).enumerate() {
                    screens.push((format!("niveau_{k}"), State::LevelUp { offers: chunk.to_vec(), sel: 0, t: 1.0 }));
                }
                let ups: Vec<Offer> = offers.iter().copied().filter(|o| matches!(o, Offer::UpgradeWeapon(_))).take(3).collect();
                for t in [1.3, 1.75, 2.1, 3.2] {
                    screens.push((format!("coffre_{t}"), State::Chest { reward: ChestReward { evolution: None, upgrades: ups.clone() }, big: false, t }));
                }
                let ups: Vec<Offer> = offers.iter().copied().filter(|o| !matches!(o, Offer::Evolve(_))).take(3).collect();
                for (name, ups, t) in [("coffre_boss", ups.clone(), 6.5), ("coffre_boss_roule", ups, 3.4), ("coffre_boss_plein", vec![Offer::Rupees; 3], 6.5)] {
                    screens.push((name.into(), State::Chest { reward: ChestReward { evolution: None, upgrades: ups }, big: true, t }));
                }
                let ups = vec![Offer::Rupees; 3];
                screens.push(("coffre_plein".into(), State::Chest { reward: ChestReward { evolution: None, upgrades: ups }, big: false, t: 3.2 }));
                // recompenses de rencontre : toutes les reliques, benedictions et ameliorations
                let mut rw: Vec<Reward> = (0..self.meta.relics.len()).filter(|&k| self.meta.relics[k].encounter).map(Reward::Relic).collect();
                rw.extend(reward::BLESSINGS.iter().map(|&(s, v)| Reward::Blessing(s, v)));
                for slot in 0..self.world.weapons.len() {
                    let boost = sim::upgrades::WeaponBoost { amount: 1, cooldown: 0.15, ..Default::default() };
                    rw.push(Reward::Boost { slot, boost });
                }
                for (k, chunk) in rw.chunks(3).enumerate() {
                    screens.push((format!("recompense_{k}"), State::Reward { offers: chunk.to_vec(), sel: 0, t: 1.0 }));
                }
                // 0.6.3 : sorciere (pire cas : deux bonus aux textes longs, prix a 4 chiffres) et diseuse
                use crate::fortune::Phase;
                use sim::defs::Stat;
                let long = crate::witch::Potion { color: 0, bonus: vec![(Stat::Cooldown, -0.14), (Stat::DashCooldown, -0.2)], malus: (Stat::Growth, -0.12), price: 9999 };
                let mut offer = vec![long];
                offer.extend(crate::witch::roll(&mut Rng::new(5), 2.35, 1.8, 120.0).into_iter().take(2));
                self.witch_offer = offer;
                self.fortune_played = [1, 0];
                screens.push(("sorciere".into(), State::Witch { sel: 0, t: 1.0 }));
                screens.push(("sorciere_rien".into(), State::Witch { sel: 3, t: 1.0 }));
                for k in 0..3 {
                    screens.push((format!("morshu_{k}"), State::Morshu { sel: k, t: 1.0 }));
                }
                // 1.3.0 : marchand d'armes : toutes les armes passent dans la grille (six par ecran), curseur sur
                // une arme, sur « partir », et le message « pas assez de rubis » ; puis l'echange
                let base: Vec<u16> = (0..self.content.weapons.len() as u16).filter(|&i| !self.content.weapons[i as usize].evolved).collect();
                for k in 0..base.len().div_ceil(crate::merchant::OFFERS) {
                    screens.push((format!("marchand_{k}"), State::Merchant { sel: k % crate::merchant::OFFERS, t: 1.0, warn: 0.0 }));
                }
                screens.push(("marchand_parle".into(), State::Fairy { talk: crate::fairy_tip::Talk::Merchant, page: 0, t: 30.0, ask: None }));
                screens.push(("marchand_partir".into(), State::Merchant { sel: crate::merchant::LEAVE, t: 1.0, warn: 0.0 }));
                screens.push(("marchand_pauvre".into(), State::Merchant { sel: 2, t: 1.0, warn: 2.0 }));
                for (k, t) in [0.4, 0.85, 1.5, 2.4].into_iter().enumerate() {
                    screens.push((format!("marchand_echange_{k}"), State::Swap { t, slot: 0, old: base[0], new: base[base.len() - 1] }));
                }
                screens.push(("diseuse".into(), State::Fortune { phase: Phase::Menu, sel: 1, t: 1.0 }));
                screens.push(("diseuse_mise".into(), State::Fortune { phase: Phase::Stake, sel: 0, t: 1.0 }));
                for stake in crate::fortune::STAKES {
                    screens.push((format!("diseuse_coffres_{stake}"), State::Fortune { phase: Phase::Chests { stake }, sel: 1, t: 1.0 }));
                }
                for (k, mults) in [[3, 1, 0], [0, 3, 1], [1, 0, 3]].into_iter().enumerate() {
                    screens.push((format!("diseuse_ouverts_{k}"), State::Fortune { phase: Phase::Opened { stake: crate::fortune::STAKES[k], mults, pick: 0 }, sel: 0, t: 3.0 }));
                }
                for win in [true, false] {
                    screens.push((format!("diseuse_double_{win}"), State::Fortune { phase: Phase::Double { win }, sel: 0, t: 4.0 }));
                }
                screens.push(("diseuse_boule".into(), State::Fortune { phase: Phase::Double { win: true }, sel: 0, t: 0.8 }));
                // choix du stage (gagne, ouvert, verrouille, retour) et victoire
                for (k, name) in [(0usize, "stages_gagne"), (1, "stages_ouvert"), (2, "stages_verrouille")] {
                    screens.push((name.into(), State::StageSelect { sel: k }));
                }
                screens.push(("stages_retour".into(), State::StageSelect { sel: self.stage_ids.len() }));
                screens.push(("stages_dlc".into(), State::StageSelect { sel: 0 }));
                screens.push(("persos_dlc".into(), State::CharSelect { page: 0, sel: 1 }));
                // chaque personnage de chaque univers, puis Retour et le choix de l'univers
                for page in 0..chars::PAGES {
                    let nc = chars::page_of(&self.content, &self.profile, page).0.len();
                    for k in 0..nc + 2 {
                        screens.push((format!("persos_{page}_{k}"), State::CharSelect { page, sel: k }));
                    }
                    screens.push((format!("persos_perso_{page}"), State::CharSelect { page, sel: hub::AURA_ROW }));
                    // choix de la couleur (personnage valide) : clavier et souris
                    let ids = chars::page_of(&self.content, &self.profile, page).0;
                    if let Some(k) = ids.iter().position(|id| self.content.characters[id].skins.len() > 1) {
                        screens.push((format!("persos_couleur_{page}"), State::CharSelect { page, sel: k }));
                        screens.push((format!("persos_couleur_souris_{page}"), State::CharSelect { page, sel: k }));
                    }
                }
                // 1.5.0 : stages caches (rideaux fermes puis leves), fin du Boss Rush, records du monde
                for k in [stages::LAST + 1, stages::LAST + 2] {
                    screens.push((format!("stages_ferme_{k}"), State::StageSelect { sel: k }));
                    screens.push((format!("stages_leve_{k}"), State::StageSelect { sel: k }));
                }
                for sel in [hub::GO_ROW, 1] {
                    screens.push((format!("boss_rush_preparatifs_{}", if sel == 1 { "ligne" } else { "partir" }), State::Prep { tab: shop::TAB_RELICS, sel, stats: None }));
                }
                screens.push(("boss_rush_stats".into(), State::Prep { tab: shop::TAB_RELICS, sel: 1, stats: Some(0) }));
                for name in ["rush_fin", "rush_record", "rush_replay"] {
                    screens.push((name.into(), State::Victory { t: 12.0, sel: 0 }));
                }
                for map in ["lost_woods", stages::WTF, stages::RUSH] {
                    screens.push((format!("record_monde_{map}"), State::WorldRec { t: 5.0 }));
                }
                // 1.5.0 : auras : au debut, puis tout gagne, et la surprise
                for (k, name) in [(0usize, "auras_aucune"), (4, "auras_ouverte"), (11, "auras_verrou"), (12, "auras_retour")] {
                    screens.push((name.into(), State::Custom { tab: crate::custom::AURA, sel: k }));
                }
                for k in [0usize, 13, 49, 50] {
                    screens.push((format!("auras_toutes_{k}"), State::Custom { tab: crate::custom::AURA, sel: k }));
                }
                for (p, k) in [(1, 50usize), (1, 60), (1, 69), (3, 69), (3, 70)] {
                    screens.push((format!("auras_prestige_{p}_{k}"), State::Custom { tab: crate::custom::AURA, sel: k }));
                }
                screens.push(("auras_surprise".into(), State::AuraParty { t: 9.0 }));
                // 1.5.1 : recherche de personnages : chaque case vide, puis tout choisi, puis aucun resultat ; grille filtree
                let boxes = crate::charfind::layout(ctx.atlas.font("main"), &self.lang, view, crate::charfind::weapons(&self.content, &self.profile).len(), None).items.len();
                for cur in 0..boxes {
                    screens.push((format!("recherche_vide_{cur}"), State::CharFind { page: 0, sel: 0, cur }));
                    screens.push((format!("recherche_pleine_{cur}"), State::CharFind { page: 0, sel: 0, cur }));
                }
                screens.push(("recherche_rien".into(), State::CharFind { page: 0, sel: 0, cur: 0 }));
                for sel in 0..3 {
                    screens.push((format!("recherche_grille_{sel}"), State::CharSelect { page: 0, sel }));
                }
                // 1.5.1 : Personnalisation : chaque ligne (rien d'achete, tout achete et donne), les onglets, puis a qui le donner
                for (tab, n) in [(crate::custom::STATS, self.meta.custom.stats.len()), (crate::custom::WEAPON, crate::custom::weapons(&self.content).len())] {
                    for sel in (0..n).chain([hub::TABS_ROW]) {
                        for kind in ["vide", "sur", "plein"] {
                            screens.push((format!("perso_{kind}_{tab}_{sel}"), State::Custom { tab, sel }));
                        }
                    }
                    for k in 0..n {
                        screens.push((format!("perso_qui_{tab}_{k}"), State::CharSelect { page: 1, sel: k % 3 }));
                    }
                    for cur in 0..2 {
                        screens.push((format!("perso_cherche_{tab}_{cur}"), State::CharFind { page: 0, sel: 0, cur }));
                    }
                }
                for cur in 0..crate::charfind::STATS.len() + 3 {
                    for kind in ["vide", "deux", "rien"] {
                        screens.push((format!("perso_lot_{kind}_{cur}"), State::SetFind { sel: 0, cur }));
                    }
                }
                for sel in [0, 1, hub::SEARCH_ROW] {
                    for kind in ["un", "deux"] {
                        screens.push((format!("perso_lotliste_{kind}_0_{sel}"), State::Custom { tab: crate::custom::STATS, sel }));
                    }
                }
                screens.push(("perso_porte".into(), State::CharSelect { page: 1, sel: 0 }));
                screens.push(("perso_porte_2".into(), State::CharSelect { page: 1, sel: 1 }));
                for k in [0usize, 1, 30, 44, 49, 53, 59] {
                    screens.push((format!("perso_qui_{}_{k}", crate::custom::AURA), State::CharSelect { page: 1, sel: if k == 0 { hub::AURA_ROW } else { k % 2 } }));
                }
                screens.push((format!("perso_plein_{}_1", crate::custom::AURA), State::Custom { tab: crate::custom::AURA, sel: 1 }));
                // bilan complet : boss final vaincu vite (ligne du bonus de vitesse)
                self.world.final_at = Some((570.0, self.world.player.kills.saturating_sub(1)));
                self.world.final_down = Some(572.0);
                screens.push(("victoire".into(), State::Victory { t: 3.0, sel: 0 }));
                screens.push(("victoire_replay".into(), State::Victory { t: 3.0, sel: 2 }));
                // tirage du Sceau du hasard : plusieurs tirages arretes, et un rouleau qui tourne
                for seed in 0..12 {
                    screens.push((format!("hasard_{seed}"), State::ChanceReveal { t: 9.0 }));
                }
                screens.push(("hasard_tourne".into(), State::ChanceReveal { t: 0.9 }));
                // 1.3.0 : roulette : tirages arretes (prix de plus en plus longs), puis un tour en cours
                for seed in 0..12 {
                    screens.push((format!("hasard_roulette_{seed}"), State::Chance { t: 9.0, sel: crate::chance_roll::SPIN }));
                }
                screens.push(("hasard_roulette_tourne".into(), State::Chance { t: 0.9, sel: 0 }));
                // 1.3.0 : arrivee du heros : etincelles, puis bandeau stage / personnage / arme
                screens.push(("arrivee_etincelles".into(), State::Arrival { t: 0.9 }));
                screens.push(("arrivee_bandeau".into(), State::Arrival { t: 3.0 }));
                // reliques de la partie dans la pause : quelques-unes, six aux plus longs bonus, puis bien plus (icones et total)
                for n in [3, 6, 12] {
                    screens.push((format!("pause_reliques_{n}"), State::Paused { sel: 0 }));
                }
                // 1.5.1 : bonus et maximums : rien, tout en malus, tout au maximum, bien au-dela (pause, cartes, sorciere)
                let items: Vec<Offer> = (0..c.passives.len() as u16).map(Offer::NewPassive).collect();
                for kind in CAPS {
                    for sel in [0, menus::PAUSE_ITEMS.len()] {
                        screens.push((format!("caps_{kind}_pause_{sel}"), State::Paused { sel }));
                    }
                    for (k, chunk) in items.chunks(3).enumerate() {
                        for sel in 0..chunk.len() {
                            screens.push((format!("caps_{kind}_choix_{k}_{sel}"), State::LevelUp { offers: chunk.to_vec(), sel, t: 1.0 }));
                        }
                    }
                    for sel in 0..3 {
                        screens.push((format!("caps_{kind}_sorciere_{sel}"), State::Witch { sel, t: 1.0 }));
                    }
                }
                // page Stats des Preparatifs : tous les Sceaux et rien d'achete, puis tout achete ; curseur partout
                for kind in ["rien", "plus"] {
                    for (k, cur) in [0, hub::GO_ROW, hub::LUCK_ROW, hub::STATS_ROW].into_iter().enumerate() {
                        screens.push((format!("stats_{kind}_{k}"), State::Prep { tab: shop::TAB_RELICS, sel: 0, stats: Some(cur) }));
                    }
                }
                // resume du defi du jour : de 1 a tous les Sceaux possibles, d'autres reliques a chaque fois
                let seals: Vec<&str> = self.meta.seals.iter().map(|s| s.id.as_str()).collect();
                for k in 1..=seals.len() {
                    screens.push((format!("defi_{k}_{}", seals[..k].join(",")), State::DailyIntro { t: 9.0, sel: k % 5, held: 0.0 }));
                }
                // garde-robe avant le defi : tous les personnages a plusieurs tenues, achetees ou non ; presentation d'un replay : tous
                let who: Vec<(String, usize)> = self.content.characters.iter().map(|(id, d)| (id.clone(), d.skins.len())).collect();
                for (k, (id, n)) in who.into_iter().enumerate() {
                    for pick in std::iter::once(0).chain((n > 1).then(|| n - 1)) {
                        screens.push((format!("tenue_{pick}_{id}"), State::DailyDress { t: 9.0, who: id.clone(), pick, since: 9.0, got: None, ask: (pick > 0).then_some(0).filter(|_| k % 8 == 0) }));
                    }
                    screens.push((format!("presente_{}_{id}", k % (self.meta.custom.stats.len() + 1)), State::Present { t: 9.0, who: 0 }));
                }
                for tab in shop::SHOP.chain([shop::TAB_WARDROBE]) {
                    screens.push((format!("boutique_{tab}"), State::Shop { tab, sel: 1 }));
                }
                for tab in shop::PREP {
                    screens.push((format!("preparatifs_{tab}"), State::Prep { tab, sel: hub::GO_ROW, stats: None }));
                    screens.push((format!("preparatifs_{tab}_ligne"), State::Prep { tab, sel: 1, stats: None }));
                    screens.push((format!("preparatifs_{tab}_chance"), State::Prep { tab, sel: hub::LUCK_ROW, stats: None }));
                    screens.push((format!("preparatifs_{tab}_bouton_stats"), State::Prep { tab, sel: hub::STATS_ROW, stats: None }));
                }
                screens.push(("effet_nom".into(), State::Shop { tab: shop::TAB_OFFERINGS, sel: 1 }));
                screens.push(("boutique_retour".into(), State::Shop { tab: 0, sel: 99 }));
                // juke-box au hasard : la premiere ligne, une musique gardee, une retiree, une a vendre, le bas des deux colonnes
                for sel in [0, 1, 3, 9, 27, 30, 31, 47, 54, hub::TABS_ROW] {
                    screens.push((format!("hasard_musiques_{}", sel.min(99)), State::Shop { tab: shop::TAB_JUKEBOX, sel }));
                }
                for tab in 0..records::TABS.len() {
                    screens.push((format!("profil_{tab}"), State::Records { tab, sel: 1, armed: tab == records::TAB_SAVE }));
                }
                for sel in [1, 70, hub::SIDE_ROW] {
                    screens.push((format!("bestiaire_mc_{}", sel.min(99)), State::Records { tab: 0, sel, armed: false }));
                }
                for sel in [1, 8, hub::SIDE_ROW] {
                    screens.push((format!("bestiaire_arbre_{}", sel.min(99)), State::Records { tab: 0, sel, armed: false }));
                }
                // code permanent : sa ligne, sa fenetre (les mots les plus longs), sa saisie
                self.profile.words = "KAKARIKO MOUNTAIN CHAMPION HOOKSHOT UMBRELLA".into();
                screens.push(("mots_ligne".into(), State::Records { tab: records::TAB_SAVE, sel: records::SAVE_WORDS, armed: false }));
                screens.push(("mots_saisir".into(), State::Records { tab: records::TAB_SAVE, sel: records::SAVE_JOIN, armed: false }));
                screens.push(("mots_fenetre".into(), State::Words { sel: 0, gift: false, shown: true }));
                screens.push(("mots_caches".into(), State::Words { sel: 1, gift: true, shown: false }));
                screens.push(("mots_tapes".into(), State::NameEntry { purpose: NamePurpose::Link, text: self.profile.words.clone(), sel: 0 }));
                screens.push(("mots_tapes_faux".into(), State::NameEntry { purpose: NamePurpose::Link, text: "KAKARIKO MOUNTAIN CHAMPIAN HOOKSHOOT UMB".into(), sel: 0 }));
                // coupure de la sauvegarde en ligne a confirmer : avertissement detaille dans le panneau
                screens.push(("profil_coupure_en_ligne".into(), State::Records { tab: records::TAB_SAVE, sel: records::SAVE_CLOUD, armed: true }));
                // fiches de la Collection : chaque arme, fusion, objet, trophee et ennemi
                for tab in [records::TAB_WEAPONS, records::TAB_FUSIONS, records::TAB_ITEMS, records::TAB_TROPHIES] {
                    for k in records::card_items(&c, &self.meta, &self.profile, tab).0 {
                        screens.push((format!("fiche_{tab}_{k}"), State::Records { tab, sel: 1, armed: false }));
                    }
                }
                for k in 0..c.enemies.len() {
                    screens.push((format!("fiche_0_{k}"), State::Records { tab: 0, sel: 1, armed: false }));
                    screens.push((format!("fiche_0_{k}_achat"), State::Records { tab: 0, sel: 1, armed: false }));
                }
                for k in 0..chars::roster(&c).len() {
                    screens.push((format!("fiche_{}_{k}", records::CARD_CHARS), State::Records { tab: records::TAB_GALLERY, sel: 0, armed: false }));
                }
                screens.push(("joueurs".into(), State::Players { sel: 1 }));
                screens.push(("joueurs_supprimer".into(), State::Players { sel: players::DELETE }));
                for step in 0..3 {
                    screens.push((format!("joueurs_question_{step}"), State::DeleteAsk { step, sel: 1, t: 9.0 }));
                }
                screens.push(("nom".into(), State::NameEntry { purpose: NamePurpose::Rename, text: "WWWWWWWWWWWW".into(), sel: players::DONE }));
                screens.push(("nom_pseudo".into(), State::NameEntry { purpose: NamePurpose::Create(4), text: String::new(), sel: 0 }));
                screens.push(("nom_creation".into(), State::NameEntry { purpose: NamePurpose::Setup, text: "WWWWWWWWWWWW".into(), sel: 0 }));
                let glade = ["walk", "ouverte", "suite", "coupee", "reliques", "fusion", "fusion5", "bonus", "fusion_0", "fusion_1", "bonus_1", "morte", "mort_0", "mort_1", "adieu", "bilan", "quitter"];
                for what in (0..8).map(|k| format!("intro_{k}")).chain(glade.map(String::from)) {
                    screens.push((format!("clairiere_{what}"), State::Glade));
                }
                for wing in 0..gallery::kinds(&c).len() {
                    screens.push((format!("galerie_{wing}"), State::Gallery { wing }));
                }
                screens.push(("galerie_bouton".into(), State::Records { tab: records::TAB_GALLERY, sel: hub::GO_ROW, armed: false }));
                for sel in [0, 9, players::AVATAR_COUNT - 1] {
                    screens.push((format!("portraits_{sel}"), State::Avatars { sel, setup: true }));
                }
                for tab in 0..scores::TABS.len() {
                    screens.push((format!("classement_{tab}"), State::Scores { tab, sel: 1, stage: 0, players: 1 }));
                }
                for tab in [scores::WORLD, scores::DLC] {
                    screens.push((format!("classement_stages_{tab}"), State::Scores { tab, sel: 1, stage: 0, players: 1 }));
                }
                for sel in [0, 1, 3] {
                    screens.push((format!("classement_palmares_{sel}"), State::Scores { tab: scores::MEDALS, sel, stage: 0, players: 1 }));
                }
                screens.push(("classement_historique".into(), State::Scores { tab: scores::HISTORY, sel: 1, stage: 0, players: 1 }));
                for (name, sel) in [("classement_quete_0", 0), ("classement_quete_1", 1), ("classement_quete_2", 2), ("fenetrequete", 1)] {
                    screens.push((name.into(), State::Scores { tab: scores::QUEST, sel, stage: 0, players: 1 }));
                }
                screens.push(("classement_arbre".into(), State::Scores { tab: scores::TREE, sel: crate::worldboard::FIRST, stage: self.score_ids.len() - 1, players: 1 }));
                // fenetre d'une partie : toute recente, d'avant la 1.5.1, et du Boss Rush
                for k in [1, 3] {
                    screens.push((format!("fenetre_{k}"), State::Scores { tab: scores::WORLD, sel: k, stage: 0, players: 1 }));
                }
                screens.push(("fenetre_rush".into(), State::Scores { tab: scores::WORLD, sel: 1, stage: 0, players: 1 }));
                for sel in [0, 1, 3, 4, 5, 6] {
                    screens.push((format!("classement_tous_{sel}"), State::Scores { tab: scores::MINE, sel, stage: self.score_ids.len() + 1, players: 1 }));
                }
                // coop a 4 : equipe dans le detail (Mes parties) et classement mondial a part
                for tab in [scores::MINE, scores::WORLD, scores::DLC] {
                    screens.push((format!("classement_coop_{tab}"), State::Scores { tab, sel: scores::head(tab), stage: 0, players: 4 }));
                }
                for tab in 0..controls::TABS.len() {
                    let wait = Some((1, 1.0));
                    screens.push((format!("commandes_{tab}"), State::Controls { tab, sel: 1, wait, from_title: tab == 0 }));
                }
                screens.push(("commandes_reset".into(), State::Controls { tab: 0, sel: controls::RESET, wait: None, from_title: true }));
                // fusion proposee et fusion ultime au choix de niveau : bandeau, recette, halo
                for (name, into) in [("niveau_fusion", "combat_sword"), ("niveau_fusion_ultime", "master_sword")] {
                    if let Some(k) = self.world.content.weapon_index(into) {
                        let mut o = vec![Offer::Evolve(k)];
                        o.extend(offers.iter().copied().take(2));
                        screens.push((name.into(), State::LevelUp { offers: o, sel: 1, t: 1.0 }));
                    }
                }
                if let Some(e) = evo {
                    screens.push(("evolution".into(), State::Chest { reward: ChestReward { evolution: Some(e), upgrades: Vec::new() }, big: true, t: crate::chest::shift(true) + menus::EVO_DONE + 0.5 }));
                    for (k, t) in [0.85, 1.0, 1.15, 1.3].into_iter().enumerate() {
                        screens.push((format!("evolution_approche_{k}"), State::Chest { reward: ChestReward { evolution: Some(e), upgrades: Vec::new() }, big: true, t: crate::chest::shift(true) + t }));
                    }
                    let ups: Vec<Offer> = (0..3).filter_map(|k| self.world.weapons.get(k).map(|w| Offer::UpgradeWeapon(w.id))).collect();
                    screens.push(("evolution_grand_coffre".into(), State::Chest { reward: ChestReward { evolution: Some(e), upgrades: ups }, big: true, t: 6.5 }));
                }
                let mut few: Vec<menus::Unlock> = chars::roster(&c).into_iter().skip(1).take(3).map(menus::Unlock::Char).collect();
                few.extend(c.weapons.iter().enumerate().filter(|(_, w)| w.unlock.is_some()).take(2).map(|(k, _)| menus::Unlock::Weapon(k as u16)));
                screens.push(("deblocages".into(), State::Unlocks { items: few, t: 10.0, next: menus::AfterUnlock::Victory }));
                let mut many: Vec<menus::Unlock> = chars::roster(&c).into_iter().skip(1).take(6).map(menus::Unlock::Char).collect();
                many.extend(c.weapons.iter().enumerate().filter(|(_, w)| w.unlock.is_some()).map(|(k, _)| menus::Unlock::Weapon(k as u16)));
                screens.push(("deblocages_nombreux".into(), State::Unlocks { items: many, t: 20.0, next: menus::AfterUnlock::Dead }));
                // page suivante : tous les personnages d'un coup (bien plus qu'une page)
                let all: Vec<menus::Unlock> = chars::roster(&c).into_iter().map(menus::Unlock::Char).collect();
                screens.push(("deblocages_pages".into(), State::Unlocks { items: all, t: 20.0, next: menus::AfterUnlock::Victory }));
                for (name, talk) in [("fee", fairy_tip::Talk::Shop), ("fee_intro", fairy_tip::Talk::Intro), ("fee_prestige", fairy_tip::Talk::Prestige), ("fee_prestige_encore", fairy_tip::Talk::PrestigeAgain), ("fee_bravo", fairy_tip::Talk::Victory), ("fee_bravo_vaati", fairy_tip::Talk::Minish), ("fee_defi", fairy_tip::Talk::Daily), ("fee_baril", fairy_tip::Talk::Keg), ("fee_marchand", fairy_tip::Talk::Roamer), ("fee_debutant", fairy_tip::Talk::Helper), ("fee_cadeau", fairy_tip::Talk::Gift), ("fee_code", fairy_tip::Talk::Words), ("fee_fiere", fairy_tip::Talk::Proud)] {
                    for page in 0..talk.pages() {
                        screens.push((format!("{name}_{page}"), State::Fairy { talk, page, t: 30.0, ask: None }));
                    }
                }
                screens.push(("prestige_menu".into(), State::Title { sel: title::TRIFORCE }));
                for t in [0.6, 9.0] {
                    screens.push((format!("prestige_voix_{t}"), State::PrestigeAsk { sel: 1, t, sure: false }));
                }
                screens.push(("prestige_sur".into(), State::PrestigeAsk { sel: 1, t: 9.0, sure: true }));
                for t in [2.0, 5.0, 13.0, 21.0] {
                    screens.push((format!("prestige_temps_{t}"), State::Prestige { t }));
                    screens.push((format!("prestige_rouge_temps_{t}"), State::Prestige { t }));
                }
                // 1.5.4 : la fee sauve trois heros (vide, plein, recherche, recherche sans resultat, chaque bouton) ; recompenses du defi
                for page in 0..3 {
                    screens.push((format!("abri_fee_{page}"), State::Fairy { talk: fairy_tip::Talk::Shelter, page, t: 30.0, ask: None }));
                }
                // le portrait et la description de chaque heros
                for sel in 0..chars::roster(&self.content).iter().filter(|id| self.content.characters[*id].unlock.is_some()).count() {
                    screens.push((format!("abri_heros_{sel}"), State::Shelter { sel }));
                }
                screens.push(("abri_fee_rouge".into(), State::Fairy { talk: fairy_tip::Talk::ShelterDark, page: 0, t: 30.0, ask: None }));
                for (name, sel) in [("vide", 0), ("plein", hub::AURA_ROW), ("plein_liste", 150), ("plein_cherche", hub::SEARCH_ROW), ("un", 77), ("rien", 0)] {
                    screens.push((format!("abri_choix_{name}"), State::Shelter { sel }));
                }
                for t in [2.4, 3.6, 4.9, 9.0] {
                    screens.push((format!("abri_coffre_{t}"), State::ShelterScene { t }));
                }
                for r in 0..4 {
                    screens.push((format!("defi_paye_{r}"), State::Title { sel: 0 }));
                }
                screens.push(("prestige_rouge_menu".into(), State::Title { sel: title::TRIFORCE }));
                screens.push(("prestige_rouge_voix".into(), State::PrestigeAsk { sel: 1, t: 60.0, sure: false }));
                screens.push(("magikarp_achete".into(), State::Carp { t: 10.1, shop: 0 }));
                // 1.5.3 : generique : au clavier, au doigt (en cours, a la fin)
                for n in ["generique", "generique_doigt", "generique_doigt_fin"] {
                    let scroll = if n.ends_with("fin") { 1e6 } else { 400.0 };
                    screens.push((n.into(), State::Credits { t: 20.0, scroll, wait: 0.0 }));
                }
                screens.push(("fin_ganon".into(), State::GanonDeath { t: 5.0, pos: Vec2::ZERO }));
                screens.push(("fin_vaati".into(), State::GanonDeath { t: 6.0, pos: Vec2::ZERO }));
                for (n, scroll) in [("generique_vaati", 640.0), ("generique_fin_vaati", 1e6)] {
                    screens.push((n.into(), State::Credits { t: 20.0, scroll, wait: 0.0 }));
                }
                screens.push(("fee_passer".into(), State::Fairy { talk: fairy_tip::Talk::Shop, page: 2, t: 30.0, ask: Some(1) }));
                // choix entre deux armes qui partagent un objet partenaire (arc et lance-pierre : carquois)
                let pair: Vec<(usize, u16)> = ["silver_bow", "hyper_slingshot"].iter().filter_map(|id| c.weapon_index(id)).enumerate().collect();
                if pair.len() == 2 {
                    screens.push(("evolution_choix".into(), State::EvoChoice { options: pair, big: false, sel: 1, t: 2.0 }));
                }
                screens.push(("jeu_annonce_arme".into(), State::Playing));
                screens.extend([1, 2].map(|g| (format!("jeu_combo_{g}"), State::Playing)));
                for rows in 1..=3 {
                    for count in [999, 9_999, 12_345, 99_999] {
                        screens.push((format!("jeu_boss_{rows}_{count}"), State::Playing));
                    }
                }
                screens.push(("jeu_morshu".into(), State::Playing));
                // annonces des mini-boss (ligne, puis stage du mini-boss)
                for key in ["arrived", "left"] {
                    for (g, ..) in crate::profile::GUESTS {
                        screens.push((format!("jeu_invite_{key}_{g}"), State::Playing));
                    }
                }
                // coop en ligne : menu, code, salon (en connexion, plein), partie (allie qui choisit, a terre)
                screens.push(("coop_menu".into(), State::Coop { sel: 0 }));
                screens.push(("coop_code".into(), State::NameEntry { purpose: NamePurpose::Room, text: "KXQZ".into(), sel: 0 }));
                screens.push(("cloud_code".into(), State::NameEntry { purpose: NamePurpose::Link, text: "KXQZAB".into(), sel: 0 }));
                screens.push(("coop_salon".into(), State::Lobby { sel: 1 }));
                screens.push(("coop_salon_connexion".into(), State::Lobby { sel: 0 }));
                screens.push(("coop_salon_invite".into(), State::Lobby { sel: 0 }));
                // 1.7.0 : l'hote choisit le jeu, puis n'importe quel stage
                screens.push(("coop_modes".into(), State::Modes { sel: crate::modes::QUEST }));
                screens.push(("coop_stages".into(), State::StageSelect { sel: stages::LAST + 2 }));
                screens.push(("coop_stages_dlc".into(), State::StageSelect { sel: 6 }));
                screens.push(("coop_partie".into(), State::Playing));
                screens.push(("coop_partie_terre".into(), State::Playing));
                // choix en pleine partie : protection restante, puis finie
                let pick: Vec<Offer> = offers.iter().copied().take(3).collect();
                screens.push(("coop_partie_choix".into(), State::LevelUp { offers: pick.clone(), sel: 0, t: 1.0 }));
                screens.push(("coop_partie_choix_expose".into(), State::LevelUp { offers: pick, sel: 0, t: 1.0 }));
                // bestiaire vide : ou trouver chaque ennemi (en dernier : le profil y perd le sien)
                for book in [records::MAIN, records::MINISH, records::TREE] {
                    for sel in 0..records::bestiary_of(&c, &self.profile, book).len() {
                        screens.push((format!("bestiaire_{}_ou_{sel}", ["past", "mc", "arbre"][book]), State::Records { tab: 0, sel, armed: false }));
                    }
                }
                for sel in 0..self.meta.relics.len() {
                    screens.push((format!("relique_ou_{sel}"), State::Prep { tab: shop::TAB_RELICS, sel, stats: None }));
                }
                // ASTP_UICHECK=<debut> : seulement les ecrans dont le nom commence ainsi (mise au point)
                let only = std::env::var("ASTP_UICHECK").unwrap_or_default();
                for (name, st) in screens.into_iter().filter(|(n, _)| n.starts_with(&only)) {
                    self.hud.toasts.clear();
                    if name == "jeu_annonce_arme" {
                        if let Some(k) = c.weapon_index("ocarina") {
                            self.hud.toasts.push(crate::hud::Toast {
                                icon: self.vis.weapons[k as usize].icon,
                                title: self.lang.get("ui.weapon_unlocked").to_string(),
                                name: self.lang.get("weapon.ocarina.name").to_string(),
                                sub: self.lang.get("ui.weapon_unlocked_sub").to_string(),
                                t: 1.0,
                                life: 6.5,
                            });
                        }
                    }
                    self.updater.force_status(match name.as_str() {
                        "titre_maj_dispo" => UpdateStatus::Available(update::Release::sample("10.20.30")),
                        "titre_maj_telechargement" => UpdateStatus::Downloading { version: "10.20.30".into(), done: 99, total: 100 },
                        "titre_maj_prete" => UpdateStatus::Ready("10.20.30".into()),
                        "titre_maj_echec" => UpdateStatus::Failed(String::new()),
                        _ => UpdateStatus::Idle,
                    });
                    self.state = st;
                    // ses sept objets, trois par trois
                    if let Some(k) = name.strip_prefix("morshu_").and_then(|k| k.parse::<usize>().ok()) {
                        self.world.morshu_offer = sim::npc::MORSHU_GOODS[k * 2..k * 2 + 3].to_vec();
                    }
                    // ecrans de fin : le tableau des degats
                    crate::damage::sample(&mut self.world, false);
                    // defi du jour (« defi_<graine>_<sceau> ») : ses regles ; les autres ecrans sans defi
                    self.daily = name.strip_prefix("defi_").and_then(|r| r.split_once('_')).map(|(k, seal)| {
                        let mut rules = Profile::new();
                        rules.difficulty = DAILY_DIFFICULTY;
                        rules.seals = seal.split(',').map(String::from).collect();
                        rules.equipped = self.meta.daily_relics(k.parse().unwrap_or(0));
                        DailyRun { day: 0, rules }
                    });
                    let n = name.strip_prefix("pause_reliques_").and_then(|n| n.parse().ok()).unwrap_or(0);
                    self.run_relics = crate::meta::longest_relics(&self.meta.relics, n, n < 7);
                    if name.contains("_ou_") && name.starts_with("bestiaire_") {
                        self.profile.bestiary.clear();
                        self.profile.figurines.clear();
                    }
                    if name.starts_with("relique_ou_") {
                        self.profile.relics.clear();
                        self.profile.equipped.clear();
                    }
                    self.beast_book = if name.starts_with("bestiaire_mc") { records::MINISH } else if name.starts_with("bestiaire_arbre") { records::TREE } else { records::MAIN };
                    // fiche ouverte (« fiche_<onglet>_<element> » ; onglet 0 : bestiaire)
                    self.card = None;
                    self.beast = None;
                    // « _achat » : question d'achat de la figurine
                    let (short, ask) = name.strip_suffix("_achat").map_or((name.as_str(), false), |s| (s, true));
                    self.fig_ask = ask.then_some(0);
                    self.name_ask = (name == "effet_nom").then_some(5);
                    if name == "effet_nom" {
                        self.profile.title = 8;
                    }
                    if let Some((t, k)) = short.strip_prefix("fiche_").and_then(|r| r.split_once('_')).and_then(|(t, k)| Some((t.parse::<usize>().ok()?, k.parse::<usize>().ok()?))) {
                        if t == 0 {
                            self.beast = Some((k, ctx.real_time - 10.0));
                        } else {
                            self.card = Some((t, k, ctx.real_time - 10.0));
                        }
                    }
                    // galerie : Link devant l'aile de l'ecran
                    self.gallery = match self.state {
                        State::Gallery { wing } => Some(gallery::Room::new(&self.content, &self.meta, &self.profile, wing)),
                        _ => None,
                    };
                    let map = if name.starts_with("boss_rush") { stages::RUSH } else { "hyrule_field" };
                    self.opts.map = map.into();
                    let mut solo_world = self.coop_screen(ctx, &name);
                    if let Some((rows, count)) = name.strip_prefix("jeu_boss_").and_then(|r| r.split_once('_')) {
                        let mut w = World::new(self.content.clone(), "link", "hyrule_field", 3);
                        boss_test(&mut w, rows.parse().unwrap_or(1), count.parse().unwrap_or(0));
                        self.hud.banner(&boss, GOLD, 5.0);
                        self.hud.update(0.3, &w);
                        solo_world = Some(std::mem::replace(&mut self.world, w));
                    }
                    // 1.6.1 : combo avec le boss du milieu, compteurs pleins
                    if let Some(g) = name.strip_prefix("jeu_combo_").and_then(|r| r.parse().ok()) {
                        let mut w = World::new(self.content.clone(), "link", "hyrule_field", 3);
                        boss_test(&mut w, 3, 99_999);
                        (w.final_uid, w.final_at, w.mid_at) = (None, None, Some(w.time));
                        combo_test(&mut w, if g == 1 { 16.0 } else { 30.0 });
                        self.hud.combo.on = true;
                        self.hud.combo.reach(g);
                        self.hud.update(0.6, &w);
                        solo_world = Some(std::mem::replace(&mut self.world, w));
                    }
                    if name == "jeu_morshu" {
                        let mut w = World::new(self.content.clone(), "link", "hyrule_field", 3);
                        boss_test(&mut w, 1, 99_999);
                        self.hud.banner(self.lang.get("ui.morshu.arrived"), npcs::MORSHU, 5.0);
                        self.hud.update(0.3, &w);
                        solo_world = Some(std::mem::replace(&mut self.world, w));
                    }
                    if let Some((key, g)) = name.strip_prefix("jeu_invite_").and_then(|r| r.split_once('_')) {
                        let mut w = World::new(self.content.clone(), "link", "hyrule_field", 3);
                        boss_test(&mut w, 1, 99_999);
                        let line = self.lang.get(&format!("ui.guest.{key}")).replace("{n}", self.lang.get(&format!("enemy.{g}")));
                        self.hud.banner(&line, GOLD, 5.0);
                        self.hud.update(0.3, &w);
                        solo_world = Some(std::mem::replace(&mut self.world, w));
                    }
                    self.profile.aura_party = name.starts_with("auras_toutes");
                    // une aura differente a chaque page du defi : tous les noms y passent
                    if let State::DailyDress { who, pick, .. } = &self.state {
                        let k = (self.content.characters.keys().position(|c| c == who).unwrap_or(0) * 2 + pick.min(&1)) % (crate::aura::count(&Profile { prestige: 1, ..Default::default() }) - 1);
                        self.profile.auras.insert(who.clone(), crate::aura::id(k).to_string());
                    }
                    if let Some(p) = name.strip_prefix("auras_prestige_") {
                        self.profile.prestige = p[..1].parse().unwrap_or(1);
                    }
                    self.profile.stages.entry(self.stage_ids[stages::LAST].clone()).or_default().wins = !name.starts_with("stages_ferme") as u32;
                    (self.quest, self.glade, self.profile.quest) = (None, None, None);
                    if let Some(what) = name.strip_prefix("clairiere_") {
                        let before = self.world.clone();
                        self.state = self.quest_sample(ctx, what);
                        solo_world = Some(before);
                    }
                    if name == "quete_quitter" || name == "quete_perdue" {
                        self.quest = Some(Profile::default());
                        self.profile.quest = Some(crate::quest::Run { retried: name == "quete_perdue", ..Default::default() });
                    }
                    // trois modes ouverts avec une quete en cours, ou les deux fermes
                    if name == "modes" {
                        self.profile.quest = Some(crate::quest::Run { wins: 11, ..Default::default() });
                    }
                    self.profile.quest_open = name == "modes";
                    self.dlc = name.ends_with("_dlc");
                    self.world.map.dlc = if name.ends_with("_vaati") { 7 } else { 0 };
                    self.title_note = (self.lang.get("ui.dlc_locked").to_string(), if name == "titre_note" { 4.0 } else { 0.0 });
                    self.profile.curtains = true;
                    self.last_aura = (name == "victoire").then_some(8);
                    (self.watch, self.watch_back) = (None, None);
                    if matches!(name.as_str(), "fin_replay" | "victoire_replay" | "rush_replay") {
                        self.sample_watch();
                    }
                    if let Some((set, id)) = name.strip_prefix("presente_").and_then(|r| r.split_once('_')) {
                        self.sample_present(id, set.parse().unwrap_or(0));
                    }
                    let time = |t: f32| crate::rush::score(t);
                    self.rush_end = name.starts_with("rush_").then(|| crate::rush::End {
                        score: time(1267.46),
                        replay: name == "rush_replay",
                        before: Some(time(if name == "rush_fin" { 1251.0 } else { 1302.5 })),
                        marks: (0..12).map(|k| 104.0 + 105.7 * k as f32).collect(),
                    });
                    self.world_rec = name.strip_prefix("record_monde_").map(|map| {
                        let score = if map == stages::RUSH { time(1267.46) } else { 3_749_288 };
                        crate::worldrec::Rec { rupees: 5_000_000, ..self.world_record(map, score, shop::titled_name(4, "WWWWWWWWWWWW"), false) }
                    }).into_iter().collect();
                    if name.starts_with("abri_") {
                        self.show_shelter(if name.ends_with("vide") { 0 } else if name.ends_with("un") { 1 } else { 3 });
                        self.shelter.query = if name.ends_with("cherche") { "li" } else if name.ends_with("rien") { "WWWWWWWWWWWW" } else { "" }.into();
                    }
                    self.daily_party = name.strip_prefix("defi_paye_").and_then(|r| r.parse().ok()).map(|r: u32| {
                        let who = self.opts.character.clone();
                        (self.party(ctx, 9_876_543, (r > 0).then_some(r), &who), ctx.real_time - 6.0)
                    });
                    // personnage encore verrouille : texte d'indice et avancement
                    let kills = self.profile.totals.kills;
                    if name == "persos_verrouille" {
                        self.profile.totals.kills = 1234;
                    }
                    self.char_lock = name.starts_with("persos_couleur");
                    let device = ctx.input.last_device;
                    if name.starts_with("persos_couleur_souris") {
                        ctx.input.last_device = engine::input::Device::Mouse;
                    }
                    if name.starts_with("generique") {
                        let c = ending::Credits::new(ctx, &self.lang);
                        if let State::Credits { scroll, .. } = &mut self.state {
                            *scroll = scroll.min(c.stop);
                        }
                        self.credits = Some((c, chars::roster(&self.content)));
                        self.credits_replay = !name.ends_with("_vaati");
                        if name.contains("doigt") {
                            ctx.input.last_device = engine::input::Device::Touch;
                        }
                    }
                    let (fav, presets) = (self.profile.fav_chars.clone(), std::mem::take(&mut self.profile.char_presets));
                    if name.starts_with("recherche") {
                        use sim::defs::Stat;
                        let all = crate::charfind::Filter {
                            text: "WWWWWWWWWWWW".into(),
                            fav: true,
                            open: true,
                            stats: crate::charfind::STATS.map(|s| s.0).to_vec(),
                            weapons: crate::charfind::weapons(&self.content, &self.profile),
                        };
                        let some = crate::charfind::Filter { stats: vec![Stat::Luck, Stat::Might], ..Default::default() };
                        self.char_draft = match name.as_str() {
                            n if n.starts_with("recherche_pleine") || n == "recherche_rien" => all.clone(),
                            n if n.starts_with("recherche_grille") => some.clone(),
                            _ => Default::default(),
                        };
                        if name.starts_with("recherche_grille") {
                            self.char_query = some.clone();
                            self.profile.fav_chars.extend(chars::roster(&self.content));
                        }
                        if name.starts_with("recherche_pleine") {
                            self.profile.char_presets = vec![all, some, Default::default()];
                        }
                    }
                    // Personnalisation : « vide » rien d'achete, « sur » l'achat demande confirmation, sinon tout est a lui
                    let kept = (name.starts_with("perso_") || name.starts_with("auras_prestige") || name.starts_with("hasard_musiques") || name.starts_with("prestige_rouge")).then(|| self.profile.clone());
                    let scene = self.prestige_fx.as_ref().map(|l| l.level);
                    if name.starts_with("prestige_rouge") {
                        self.profile.prestige = if name.ends_with("voix") { 3 } else { 4 };
                        self.prestige_fx.iter_mut().for_each(|l| l.level = 4);
                    }
                    if name.starts_with("hasard_musiques") {
                        self.random_music();
                    }
                    let want: &[Stat] = match name.split('_').nth(2).filter(|_| name.starts_with("perso_lot")) {
                        Some("un") => &[Stat::MoveSpeed],
                        Some("deux") => &[Stat::DashCooldown, Stat::MoveSpeed],
                        Some("rien") => &[Stat::Might, Stat::MoveSpeed, Stat::Luck, Stat::Growth, Stat::Magnet, Stat::Speed],
                        _ => &[],
                    };
                    self.set_draft = want.to_vec();
                    self.set_query = if name.starts_with("perso_lotliste") { want.to_vec() } else { Vec::new() };
                    if name.starts_with("perso_") {
                        let mut at = name.split('_').filter_map(|k| k.parse::<usize>().ok());
                        let (tab, k) = (at.next().unwrap_or(0), at.next().unwrap_or(0));
                        self.profile.rupees = 250_000;
                        self.custom_ask = (name.starts_with("perso_sur") && k < crate::custom::count(&self.content, &self.meta, tab)).then_some(1);
                        if !name.starts_with("perso_vide") && !name.starts_with("perso_sur") {
                            self.show_custom();
                        }
                        if name.starts_with("perso_qui") || name.starts_with("perso_cherche") {
                            let id = match tab {
                                crate::custom::AURA => k.checked_sub(1).map_or("", crate::aura::id),
                                _ => crate::custom::item(&self.content, &self.meta, &self.profile, tab, k).map_or("", |i| i.id),
                            };
                            self.fit = Some(crate::custom::Fit { tab, id: id.to_string(), sel: k });
                        }
                    }
                    let players = if name.starts_with("classement_coop") { 4 } else { 1 };
                    self.online.force(&first, players, NetStatus::Done(if players > 1 { coop_board.clone() } else { board.clone() }));
                    self.online.force(crate::quest::FIRST, 1, NetStatus::Done(board.clone()));
                    self.sample_quests();
                    self.build_view = (name == "fenetrequete").then(|| self.score_view(ctx, scores::QUEST, 0, 1, 1)).flatten().map(|v| (v, 1));
                    self.build_view = self.build_view.take().or_else(|| name.strip_prefix("fenetre_").and_then(|k| {
                        let e = board.scores.get(k.parse().unwrap_or(1usize) - 1)?;
                        let mut v = self.with_scores_view(ctx, scores::WORLD, 0, 1, |v| Some(scores::entry_view(v, e, None)))?;
                        if k == "rush" {
                            v.marks = (0..12).map(|k| 104.0 + 180.7 * k as f32).collect();
                            v.score = crate::rush::clock(126_746);
                        }
                        v.publish = true;
                        // toutes les lignes du detail a la fois
                        if let Some(p) = &mut v.parts {
                            (p.guest, p.fast) = (150_000, p.fast.max(52));
                        }
                        // niveaux d'une vraie partie (un seul chiffre dans la case)
                        if let Some(b) = &mut v.build {
                            b.weapons.iter_mut().chain(&mut b.items).for_each(|x| x.1 = x.1.min(8));
                        }
                        Some((v, 1))
                    }));
                    let chance = (self.profile.seals.clone(), self.profile.chance_seed);
                    if name.starts_with("marchand") {
                        // page k de toutes les armes non evoluees (la derniere peut etre incomplete)
                        let base: Vec<u16> = (0..self.content.weapons.len() as u16).filter(|&i| !self.content.weapons[i as usize].evolved).collect();
                        let k: usize = name.rsplit('_').next().and_then(|k| k.parse().ok()).unwrap_or(0);
                        let n = crate::merchant::OFFERS;
                        self.merchant_offer = base.chunks(n).nth(k).unwrap_or(&base[..n]).to_vec();
                    }
                    if name.starts_with("hasard") && !name.starts_with("hasard_musiques") {
                        self.profile.seals.insert("luck".into());
                        let k: Option<u64> = name.rsplit('_').next().and_then(|k| k.parse().ok());
                        self.profile.chance_seed = k.unwrap_or(3);
                        // roulette : relances deja faites (prix jusqu'a 20 480 000)
                        if let Some((_, d)) = name.contains("roulette").then(|| self.chance()).flatten() {
                            let mut roll = crate::chance_roll::Roll::new(d);
                            roll.spins = k.unwrap_or(2) as u32;
                            roll.poor = if k.is_some_and(|k| k % 2 == 1) { 1.0 } else { 0.0 };
                            self.chance_roll = Some(roll);
                        }
                    }
                    // 1.5.1 : bonus du joueur pousses a l'extreme
                    let (own, bag) = (self.world.mods.clone(), self.profile.clone());
                    if let Some(kind) = CAPS.iter().find(|k| name.starts_with(&format!("caps_{k}_"))) {
                        self.world.mods.stats = caps_test(&self.world, kind);
                        // le plus de coeurs et de rubis : la colonne de gauche au plus haut
                        (self.world.player.max_hp, self.world.player.rupees) = if *kind == "plus" { (300.0, 99_999) } else { (30.0, 9_999) };
                        self.run_relics = self.meta.relics.iter().take(6).map(|r| r.id.clone()).collect();
                    }
                    self.fallback = (name.starts_with("caps_") && name.contains("_pause_") && !name.ends_with("_0")).then_some(Offer::Heal);
                    if name.starts_with("stats_") {
                        // rubis : les plus longs que quelqu'un puisse avoir, le bouton ne doit pas les toucher
                        self.profile.rupees = 20_480_000;
                        self.profile.relics = self.meta.relics.iter().map(|r| r.id.clone()).collect();
                        let plus = name.starts_with("stats_plus");
                        self.profile.shop = self.meta.shop.iter().filter(|_| plus).map(|i| (i.id.clone(), i.max)).collect();
                        self.profile.blessings = self.meta.blessings.iter().filter(|_| plus).map(|b| b.id.clone()).collect();
                        self.profile.seals = self.meta.seals.iter().filter(|_| !plus).map(|s| s.id.clone()).collect();
                        self.profile.equipped.clear();
                        for r in self.meta.relics.iter().filter(|_| plus) {
                            if self.meta.equip_refusal(&self.profile, &r.id).is_none() {
                                self.profile.equipped.push(r.id.clone());
                            }
                        }
                    }
                    let mut list = DrawList::default();
                    list.probe = Some(Vec::new());
                    self.draw(ctx, 1.0, &mut list);
                    if name.starts_with("caps_") || name.starts_with("stats_") {
                        (self.world.mods, self.profile) = (own, bag);
                        self.world.recompute_stats();
                        self.world.player.rupees = 9_999;
                        self.fallback = None;
                    }
                    (self.profile.seals, self.profile.chance_seed) = chance;
                    ctx.input.last_device = device;
                    if let (Some(l), Some(level)) = (&mut self.prestige_fx, scene) {
                        l.level = level;
                    }
                    if let Some(p) = kept {
                        self.profile = p;
                    }
                    (self.fit, self.custom_ask) = (None, None);
                    self.char_lock = false;
                    self.char_query = Default::default();
                    (self.profile.fav_chars, self.profile.char_presets) = (fav, presets);
                    self.profile.totals.kills = kills;
                    if let Some(w) = solo_world {
                        self.world = w;
                        // annonce refermee
                        self.hud.banner(&boss, GOLD, 5.0);
                    }
                    self.coop_close();
                    self.others_vis.clear();
                    self.coop_names.clear();
                    rep.analyze(list.probe.as_deref().unwrap_or(&[]), view, ctx.atlas.font("main"), &name, code);
                }
            }
        }
        ctx.view = real_view;
        self.build_view = None;
        self.daily_party = None;
        self.shelter = Default::default();
        (self.credits, self.credits_replay) = (None, false);
        self.gallery = None;
        self.card = None;
        self.beast = None;
        self.fig_ask = None;
        self.name_ask = None;
        self.hud.toasts.clear();
        self.state = State::Title { sel: 0 };
        let text = rep.print();
        // sortie fermee (verification arretee en route) : pas un plantage
        let _ = std::io::Write::write_all(&mut std::io::stdout(), format!("{text}\n").as_bytes());
    }

    /// Ecrans de la coop : salle factice (4 joueurs aux noms longs) ; partie a 4 avec le monde commun.
    /// Rend le monde solo a remettre apres le dessin.
    pub(super) fn coop_screen(&mut self, ctx: &Ctx, name: &str) -> Option<World> {
        if !name.starts_with("coop_") || name == "coop_menu" || name == "coop_code" {
            return None;
        }
        let players = [("WWWWWWWWWWWW", "link", true), ("Zelda", "zelda", false), ("MMMMMMMMMMMM", "co_monoco", true), ("Impa", "sheik", true)];
        let mut s = crate::coop::Session::demo(&players);
        match name {
            "coop_salon_connexion" => s.status = crate::coop::Status::Connecting,
            "coop_salon_invite" => s.slot = 1,
            _ => {}
        }
        if !name.starts_with("coop_partie") {
            self.coop = Some(s);
            return None;
        }
        let heroes: Vec<crate::coop::Hero> = players
            .iter()
            .enumerate()
            .map(|(k, p)| crate::coop::Hero { slot: k as u8, name: p.0.into(), character: p.1.into(), prestige: 3, skin: String::new(), aura: String::new(), mods: sim::mods::RunMods::default() })
            .collect();
        let start = crate::coop::Start { seed: 3, map: self.world.map_id.clone(), delay: 4, view: [240.0, 135.0], heroes, difficulty: 1, seals: Vec::new() };
        let mut w = crate::coop::build_world(&self.content, &start, 0);
        for (k, h) in w.others.iter_mut().enumerate() {
            h.player.pos = Vec2::new(-60.0 + k as f32 * 60.0, 30.0);
            h.player.prev = h.player.pos;
        }
        // un allie choisit sa recompense, un autre est a terre (a moitie releve)
        w.others[0].pending_levels = 1;
        w.others[0].player.choose_t = 4.0;
        if name.starts_with("coop_partie_choix") {
            w.pending_levels = 1;
            w.player.choose_t = if name.ends_with("expose") { 12.0 } else { 3.2 };
        }
        w.others[1].player.alive = false;
        w.others[1].player.revive = 1.5;
        if name == "coop_partie_terre" {
            w.player.alive = false;
        }
        self.others_vis = start.heroes.iter().map(|h| self.ally_vis(&ctx.atlas, &h.character, &h.skin)).collect();
        self.coop_names = start.heroes.iter().map(|h| h.name.clone()).collect();
        s.run = Some(crate::coop::Run::new(start, 0));
        self.coop = Some(s);
        Some(std::mem::replace(&mut self.world, w))
    }
}
