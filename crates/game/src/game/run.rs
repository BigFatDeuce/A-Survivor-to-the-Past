//! Deroulement d'une partie : preparation, pas de simulation, commandes du joueur, menus en attente, retour au titre.
use super::*;

/// Ce que portait le joueur d'un record : essais des boss avec un vrai equipement.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Gear {
    pub mods: sim::mods::RunMods,
    pub relics: Vec<String>,
    /// Armes et objets, avec leur niveau.
    pub gear: Vec<(String, u32)>,
}

impl Gear {
    pub fn wear(&self, w: &mut World) {
        w.set_mods(self.mods.clone());
        w.weapons.clear();
        w.passives.clear();
        for (id, level) in &self.gear {
            let (new, up) = match (w.content.weapon_index(id), w.content.passive_index(id)) {
                (Some(k), _) => (Offer::NewWeapon(k), Offer::UpgradeWeapon(k)),
                (_, Some(k)) => (Offer::NewPassive(k), Offer::UpgradePassive(k)),
                _ => continue,
            };
            w.apply_offer(new);
            (1..*level).for_each(|_| w.apply_offer(up));
        }
        w.player.hp = w.player.max_hp;
    }
}

impl Game {
    /// 1.4.1 : marchand de depart debloque (7e stage gagne une fois) : il vient alors sur tous les stages.
    pub(super) fn merchant_open(&self) -> bool {
        self.stage_ids.get(npcs::MERCHANT_STAGE).is_some_and(|s| self.profile.won(s))
    }

    /// Essais (--boss-hp, --spawn) : par-dessus les modificateurs de la partie, demo comprise.
    pub(super) fn test_mods(&mut self) {
        if let Some(g) = self.opts.gear.as_ref().filter(|_| self.opts.demo) {
            g.wear(&mut self.world);
        }
        if self.opts.boss_hp.is_some() || self.opts.spawn.is_some() {
            let mut m = self.world.mods.clone();
            m.boss_hp *= self.opts.boss_hp.unwrap_or(1.0);
            m.spawn_rate *= self.opts.spawn.unwrap_or(1.0);
            self.world.set_mods(m);
        }
    }

    /// Bonus de la boutique, reliques, difficulte et Sceaux pour la partie qui commence.
    pub(super) fn apply_mods(&mut self) {
        // replay : les modificateurs et armes verrouillees de la partie enregistree
        if let Some(w) = &self.watch {
            if let Some(m) = &w.rep.mods {
                self.world.set_mods(m.clone());
            }
            self.world.locked_weapons = w.rep.locked.clone();
            return;
        }
        if (self.opts.demo && self.opts.replay_out.is_none()) || self.opts.bench.is_some() || self.opts.uicheck {
            return;
        }
        let mut m = self.hero_mods();
        // essai des replays : sorciere ; invincible, assez de force pour les boss (coffres, reliques, diseuse)
        if self.chaos(1).is_some() {
            m.witch = true;
        }
        if self.chaos(1).is_some() && self.opts.god && self.quest.is_none() {
            m.stats.extend([(sim::defs::Stat::Might, 4.0), (sim::defs::Stat::Area, 0.6), (sim::defs::Stat::Amount, 2.0)]);
        }
        // 1.5.0 : la fee des debutants
        m.revives += self.helper_fairy() as u32;
        // Master Quest : deux fees par partie, +5 % de vie et de monstres a chacune, et le heros tel qu'il etait
        if let (Some(_), Some(q)) = (&self.quest, &self.profile.quest) {
            m = q.mods(m);
        }
        self.world.set_mods(m);
        // armes a debloquer (mini-boss) : pas proposees tant que le joueur ne les a pas gagnees
        let p = self.rules();
        self.world.locked_weapons = (0..self.content.weapons.len())
            .filter(|&k| self.content.weapons[k].unlock.is_some() && !p.weapons.contains(&self.content.weapon_ids[k]))
            .map(|k| k as u16)
            .collect();
    }

    /// 1.5.0 : partie seul d'un nouveau joueur sur le premier stage (`stages::helped`).
    pub(super) fn helper_fairy(&self) -> bool {
        self.coop.is_none() && self.plain() && stages::helped(&self.stage_ids, &self.profile, &self.world.map_id)
    }

    /// Mini-boss vaincu : debloque les armes qui l'attendaient, pour cette partie et les suivantes.
    pub(super) fn unlock_weapons_from(&mut self, ctx: &mut Ctx, kind: u16) {
        let eid = self.content.enemy_ids[kind as usize].clone();
        let ids: Vec<u16> = self
            .world
            .locked_weapons
            .iter()
            .copied()
            .filter(|&w| self.content.weapons[w as usize].unlock.as_deref() == Some(eid.as_str()))
            .collect();
        if ids.is_empty() {
            return;
        }
        for w in ids {
            self.world.locked_weapons.retain(|&x| x != w);
            let wid = self.content.weapon_ids[w as usize].clone();
            self.profile.weapons.insert(wid.clone());
            self.run_new_weapons.push(w);
            // Master Sword : fusion ultime (epee + bouclier), annoncee avec la fanfare de l'epee
            let ultimate = self.content.weapons[w as usize].evolved;
            let (title, sub) = if ultimate { ("ui.ultimate_unlocked", crate::menus::ultimate_sub_key(&self.lang, &wid)) } else { ("ui.weapon_unlocked", "ui.weapon_unlocked_sub".to_string()) };
            if ultimate {
                self.sfx(ctx, "evo_merge");
                self.juice.flash([1.0, 0.8, 1.0, 0.5], 0.4);
            }
            self.hud.toasts.push(crate::hud::Toast {
                icon: self.vis.weapons[w as usize].icon,
                title: self.lang.get(title).to_string(),
                name: self.lang.get(&format!("weapon.{wid}.name")).to_string(),
                sub: self.lang.get(&sub).to_string(),
                t: 0.0,
                life: 6.5,
            });
        }
        self.sfx(ctx, "weapon_unlock");
        let root = ctx.root.clone();
        self.profile.save(&root);
        // cet enregistrement n'a pas les gains de la partie en cours : point de reprise a l'image suivante
        self.checkpoint_at = 0.0;
    }

    /// Reliques actives de la partie : celles equipees, puis celles gagnees en cours de partie (actives
    /// tout de suite). Essais et captures : seulement celles de la partie, pas celles du profil.
    pub(super) fn active_relics(&self) -> Vec<&crate::meta::Relic> {
        let profile = !((self.opts.demo && self.opts.replay_out.is_none()) || self.opts.bench.is_some());
        let p = self.rules();
        let active: Vec<&String> = if profile { self.meta.active_relics(&p).into_iter().map(|k| &self.meta.relics[k].id).collect() } else { vec![] };
        let equipped = |id: &String| active.contains(&id);
        let won = self.meta.relics.iter().filter(|r| !equipped(&r.id) && self.run_relics.contains(&r.id));
        self.meta.relics.iter().filter(|r| equipped(&r.id)).chain(won).collect()
    }

    /// Cartes d'un champion vaincu. 1.4.2 : defi du jour : aucune relique proposee (les memes chances pour tous) ; Master Quest :
    /// celles que le joueur n'a pas encore, sans celles que son heros porte deja.
    fn roll_reward(&mut self) -> Vec<Reward> {
        let taken: Vec<String> = self.run_relics.iter().chain(&self.rules().equipped).cloned().collect();
        reward::roll(&self.world, &self.meta, &self.profile, &taken, self.daily.is_none(), &mut self.run_rng)
    }

    /// « Tentez votre chance » pour cette partie, et son tirage.
    pub(super) fn chance(&self) -> Option<(&crate::meta::Seal, [(sim::defs::Stat, f32); 2])> {
        let p = self.rules();
        let s = self.meta.luck_on(&p)?;
        Some((s, crate::meta::chance_draw(s, p.chance_seed)?))
    }

    /// 1.5.3 : bonus du heros au depart, sans le tirage de « Tentez votre chance » (deja compte dans la partie prete).
    pub(super) fn bonus_without(&self, draw: &crate::chance_roll::Draw) -> sim::upgrades::Bonus {
        let mut m = self.world.mods.clone();
        for d in draw {
            if let Some(k) = m.stats.iter().rposition(|x| x == d) {
                m.stats.remove(k);
            }
        }
        sim::upgrades::Bonus::start(&self.world.char_stats, &m)
    }

    /// Icones des reliques actives (equipees et possedees) pour le HUD de la partie.
    pub(super) fn relic_icons(&self, atlas: &engine::assets::Atlas) -> Vec<engine::assets::AnimId> {
        if let Some(w) = &self.watch {
            return w.rep.relics.iter().filter_map(|id| self.meta.relics.iter().find(|r| r.id == *id)).filter_map(|r| atlas.find(&r.icon, "0")).collect();
        }
        self.active_relics().into_iter().filter_map(|r| atlas.find(&r.icon, "0")).collect()
    }

    /// Change de carte (sol et decor suivent).
    pub(super) fn set_map(&mut self, ctx: &Ctx, id: &str) {
        if !self.content.maps.contains_key(id) {
            log::warn!("carte inconnue : {id}");
            return;
        }
        self.opts.map = id.to_string();
        let ch = self.content.characters.get(&self.opts.character).cloned();
        if let (Some(ch), Some(map)) = (ch, self.content.maps.get(id)) {
            self.vis = Vis::new(&ctx.atlas, &self.content, &ch, map);
        }
    }

    /// Images du decor de la partie en cours (Boss Rush : il change a chaque etape).
    pub(super) fn step_vis(&mut self, ctx: &Ctx) {
        // rien a montrer : `ahead::land` le refait a l'arrivee
        if self.racing {
            return;
        }
        if let Some(ch) = self.content.characters.get(&self.opts.character) {
            self.vis = Vis::new(&ctx.atlas, &self.content, ch, &self.world.map);
        }
    }

    /// Un pas de partie solo. Faux : fin des commandes du replay en lecture.
    pub(super) fn step(&mut self, ctx: &mut Ctx) -> bool {
        if self.watch.as_ref().is_some_and(|w| w.rep.coop.is_some()) {
            return self.watch_coop_step(ctx);
        }
        // commande compacte, comme en coop : la meme au replay (deplacement et visee arrondis ;
        // pack(unpack(v)) n'est pas toujours v : le replay prend la valeur enregistree telle quelle)
        let packed = if self.watch.is_some() {
            self.watch_tick_acts();
            let Some(w) = self.watch.as_mut() else { return false };
            match w.next_input() {
                Some(v) => v,
                None => {
                    w.paused = true;
                    return false;
                }
            }
        } else {
            // essai des replays : bonus garde change (menu Pause) de temps en temps
            if self.chaos(1).is_some() && self.world.ticks % 1500 == 700 {
                let o = if self.fallback == Some(Offer::Heal) { Offer::Rupees } else { Offer::Heal };
                self.fallback = Some(o);
                self.rec_act(Act::Fallback { o });
            }
            // et les sauvegardes de la partie en cours du navigateur et d'Android (toutes les 10 s)
            if self.chaos(1).is_some() && self.world.ticks % 600 == 300 {
                self.save_run_checkpoint(ctx);
            }
            let input = self.read_input(ctx);
            crate::coop::pack(&input)
        };
        let input = crate::coop::unpack(packed);
        let t = self.world.ticks;
        if let Some(r) = &mut self.rec {
            if self.world.view_half != self.rec_view {
                self.rec_view = self.world.view_half;
                r.push_act(t, replay::view_act(self.rec_view));
            }
            r.push_input(packed);
        }
        // les appuis accumules pendant un menu ne doivent pas declencher de dash au retour
        self.suppress = false;
        self.world.tick(&input);
        let t = self.world.ticks;
        if t.is_multiple_of(replay::SUM_EVERY) && (self.rec.is_some() || self.watch.is_some()) {
            let sum = self.world.checksum();
            if let Some(r) = &mut self.rec {
                r.push_sum(t, sum);
            }
            if let Some(w) = &mut self.watch {
                w.check_sum(t, sum);
            }
        }
        self.on_events(ctx);
        self.bench_refill();
        if matches!(self.state, State::Playing) {
            self.check_pending(ctx);
        }
        // essai : partie enregistree jusqu'au pas demande, puis fermeture
        if let (Some((path, n)), Some(r)) = (&self.opts.replay_out, &self.rec) {
            if self.world.ticks >= *n {
                let path = path.clone();
                let text = r.to_text();
                let ok = std::fs::write(&path, &text).is_ok();
                log::info!("replay : enregistre {} pas, {} choix, {} octets ({ok}), empreinte {:x}, score {}", r.ticks(), r.acts.len(), text.len(), self.world.checksum(), self.world.player.kills);
                self.opts.replay_out = None;
                self.rec = None;
                ctx.quit();
            }
        }
        true
    }

    /// Essai --demo --replay-out : choix au hasard dans les menus (cartes, relance, passe, potions)
    /// pour que le replay rejoue tous les genres de choix. None hors de cet essai.
    pub(super) fn chaos(&self, n: usize) -> Option<usize> {
        let h = (self.world.ticks ^ ((self.world.mods.rerolls as u64) << 40) ^ self.opts.seed.rotate_left(20)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33;
        (self.opts.demo && self.opts.replay_out.is_some() && n > 0).then_some(h as usize % n)
    }

    /// Debut de l'ecran de victoire : negatif pendant la scene du tampon « Capture ».
    pub(super) fn victory_t0(&self) -> f32 {
        if self.caught.is_some() { -chars::CAPTURE_LEN } else { 0.0 }
    }

    /// Ecran titre d'ou la partie est venue : celui du jeu, ou celui du DLC (son bouton Play).
    pub(super) fn home(&self) -> State {
        if self.dlc { State::DlcTitle { t: crate::mctitle::DONE, sel: 0 } } else { State::Title { sel: 0 } }
    }

    /// Retour a l'ecran titre (partie abandonnee).
    pub(super) fn quit_to_title(&mut self, ctx: &mut Ctx) {
        let root = ctx.root.clone();
        let was_open = self.run_open;
        self.commit_run(&root, false);
        (self.daily, self.quest, self.glade) = (None, None, None);
        if was_open {
            self.collect_unlocks();
        }
        self.state = if self.pending_unlocks.is_empty() {
            self.home()
        } else {
            State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: menus::AfterUnlock::Title }
        };
        self.menu_t = 0.0;
        self.thunder = None;
        self.juice.clear();
        self.director.clear();
        ctx.audio.stop_music(0.3);
        if self.profile.shuffle {
            // une autre musique qu'avant la partie
            let last = self.shuffle.now.clone();
            self.draw_track(&last);
        }
        let id = if self.dlc { "mc_title".to_string() } else { self.menu_music() };
        self.play_music(ctx, &id, 0.8);
        ctx.audio.duck_music(1.0, 0.2);
    }

    /// Fin de partie : classement mondial de la map jouee (classement du jour pour un defi du jour).
    pub(super) fn run_board(&mut self, ctx: &mut Ctx) {
        let players = self.coop_names.len().max(1);
        let tab = if self.daily.is_some() {
            scores::DAILY
        } else if self.world.map.dlc > 0 {
            scores::DLC
        } else if self.world.map_id == crate::quest::FIRST {
            scores::TREE
        } else {
            scores::WORLD
        };
        let stage = self.score_ids.iter().position(|s| *s == self.world.map_id).unwrap_or(0);
        self.coop_close();
        self.quit_to_title(ctx);
        if matches!(self.state, State::Title { .. } | State::DlcTitle { .. }) {
            self.slots = profiles::all_slots(&ctx.root);
            self.state = State::Scores { tab, sel: hub::TABS_ROW, stage, players };
        }
    }

    pub(super) fn make_world(content: &Content, opts: &Options) -> World {
        let mut w = World::new(content.clone(), &opts.character, &opts.map, opts.seed);
        w.view_half = SIM_HALF;
        if opts.start_time > 0.0 {
            w.skip_to(opts.start_time);
        }
        for id in &opts.give {
            if let Some(k) = content.weapon_index(id) {
                match w.weapon_level(k) {
                    Some(_) => w.apply_offer(Offer::UpgradeWeapon(k)),
                    None => w.apply_offer(Offer::NewWeapon(k)),
                }
            } else if let Some(k) = content.passive_index(id) {
                match w.passive_level(k) {
                    Some(_) => w.apply_offer(Offer::UpgradePassive(k)),
                    None => w.apply_offer(Offer::NewPassive(k)),
                }
            } else if id == "chest" || id == "big_chest" {
                // coffre ouvert des le debut (essais des evolutions)
                w.pending_chests.push(id == "big_chest");
            } else if id == "thief" {
                // essais : le voleur (Boo) arrive tout de suite
                w.thief_t = 0.0;
            } else if id == "bobomb" {
                // essais : une Bob-omb tout pres (souffle de l'ecran)
                if let Some(k) = w.bomb_kind {
                    let at = w.player.pos + Vec2::new(70.0, 20.0);
                    w.spawn_enemy(k, at);
                }
            } else if matches!(id.as_str(), "arrows_drop" | "shield_drop" | "hammer_drop" | "star_drop" | "puff_drop") {
                // essais : cet objet a ramasser juste a cote
                let kind = match id.as_str() {
                    "arrows_drop" => PickupKind::Arrows,
                    "shield_drop" => PickupKind::Shield,
                    "star_drop" => PickupKind::Star,
                    "puff_drop" => PickupKind::Puff,
                    _ => PickupKind::Hammer,
                };
                w.pickups.spawn(kind, 0, w.player.pos + Vec2::new(0.0, -20.0), Vec2::ZERO, 0.0);
            } else if id == "cave" {
                // essais : la caverne du Mad Batter s'ouvrira (avec `--time 209`)
                w.mods.cave = true;
            } else if id == "knights" {
                // essais : les trois Chevaliers d'Hyrule, le champion et le Chain Chomp autour du joueur
                for (k, e) in ["hyrulean_knight_green", "hyrulean_knight_blue", "hyrulean_knight_red", "force_gem_knight", "chain_chomp"].iter().enumerate() {
                    if let Some(kind) = content.enemy_index(e) {
                        let at = w.player.pos + Vec2::from_angle(k as f32 * 1.26) * 95.0;
                        w.spawn_enemy(kind, at);
                    }
                }
            } else if id == "chomp" {
                // captures : un Chain Chomp qui ne meurt pas
                if let Some(kind) = w.chomp_kind {
                    let at = w.player.pos + Vec2::new(110.0, 0.0);
                    let i = w.spawn_enemy(kind, at);
                    w.horde.hp[i] = 1e6;
                }
            } else if id == "encounter" {
                // essais : un champion errant tout de suite
                w.encounter_t = 0.0;
            } else if id == "reward" {
                w.pending_rewards += 1;
            } else if id == "relics" {
                // captures : reliques du HUD (voir Game::new)
            } else if id == "star" {
                // essais : etoile active des le depart
                w.player.star = w.star_time();
            } else if id == "drops" {
                // essais : les objets rares du decor au sol
                for (k, kind) in [PickupKind::Magnet, PickupKind::Fairy, PickupKind::Medallion, PickupKind::Star, PickupKind::Hammer, PickupKind::Arrows, PickupKind::Shield, PickupKind::Puff].into_iter().enumerate() {
                    let at = w.player.pos + Vec2::new(-105.0 + k as f32 * 30.0, -40.0);
                    w.pickups.spawn(kind, 0, at, Vec2::ZERO, 0.0);
                }
            } else {
                log::warn!("--give : inconnu {id}");
            }
        }
        w.player.god = opts.god;
        if let Some(n) = opts.bench {
            w.spawning = false;
            w.player.god = true;
            let kinds: Vec<u16> = ["soldier_green", "soldier_blue", "rat", "rope", "keese"]
                .iter()
                .filter_map(|k| content.enemy_index(k))
                .collect();
            for i in 0..n {
                let k = kinds[i as usize % kinds.len()];
                let p = w.player.pos + w.rng.dir() * w.rng.range(40.0, SIM_HALF.length());
                w.spawn_enemy(k, p);
            }
        }
        w
    }

    pub(super) fn restart(&mut self, ctx: &mut Ctx) {
        let root = ctx.root.clone();
        self.commit_run(&root, false);
        // personnage joue : il n'est plus nouveau
        if self.profile.new_chars.remove(&self.opts.character) {
            self.profile.save(&root);
        }
        self.run_open = true;
        self.run_relics.clear();
        self.run_new_weapons.clear();
        self.witch_offer.clear();
        self.reward_fx = None;
        // marchand : d'autres armes a chaque partie ; defi du jour : le meme pour tous ; replay : le sien
        self.merchant_salt = match &self.watch {
            Some(w) => w.rep.merchant_salt,
            None if self.daily.is_some() || self.coop.is_some() => 0,
            None => {
                let t = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64 | 1);
                // partie normale : tout le hasard change aussi (sorciere, coffres, buissons, niveaux) ; seule une
                // graine donnee en ligne de commande reste fixe (essais)
                if !self.opts.seed_fixed {
                    self.opts.seed = t.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
                }
                t
            }
        };
        self.witch_visits = 0;
        log::info!("partie : graine {:x}, marchand {:x}", self.opts.seed, self.merchant_salt);
        self.fortune_played = [0; 2];
        // Avis de recherche : rubis en plus pour toute la partie (la diseuse multiplie ensuite)
        self.run_bank_mult = if self.plain() && self.profile.wanted.contains(&self.opts.character) { chars::WANTED_BANK } else { 1.0 };
        self.npc_met = None;
        self.drink = None;
        self.pending_unlocks.clear();
        self.run_kills.iter_mut().for_each(|k| *k = 0);
        self.run_bosses = 0;
        self.run_marks.clear();
        self.rush_end = None;
        self.run_elites = 0;
        self.run_chests = 0;
        self.thunder = None;
        ctx.audio.stop_ambience(0.5);
        self.world = Self::make_world(&self.content, &self.opts);
        // Boss Rush : retour au decor de la premiere etape (celui de l'etape quittee restait)
        if !self.world.map.rush.is_empty() {
            self.step_vis(ctx);
        }
        self.fallback = None;
        // nouvelle partie : directement au zoom choisi
        self.zoom = ZOOMS[self.settings.zoom as usize % ZOOMS.len()];
        self.world.shot_hit = self.shot_hit.clone();
        self.apply_mods();
        self.test_mods();
        self.juice.clear();
        self.hud = Hud::new();
        self.hud.relics = self.relic_icons(&ctx.atlas);
        self.director.clear();
        self.state = State::Playing;
        self.run_rng = Rng::new(self.opts.seed ^ 0x5eed_7a11);
        self.start_recording();
        if let Some(w) = &self.watch {
            self.world.view_half = Vec2::new(w.rep.view[0], w.rep.view[1]);
            self.fallback = w.rep.fallback;
            // rien de la partie regardee ne compte pour le spectateur
            self.run_open = false;
        }
        self.watch_coop_world(ctx);
        // 1.3.0 : le marchand d'armes attend pres du depart, une fois le 7e stage gagne (1.4.1) ; replay :
        // seulement si le joueur lui a parle
        let watched_merchant = self.watch.as_ref().map(|w| w.rep.acts.iter().any(|(_, a)| matches!(a, Act::Merchant { .. })));
        if self.coop.is_none() && self.plain() && self.world.map.start.is_empty() && !self.opts.demo && self.opts.bench.is_none() && watched_merchant.unwrap_or_else(|| self.merchant_open()) {
            self.world.add_npc(sim::npc::NpcKind::Merchant, self.world.player.pos + npcs::MERCHANT_AT);
        }
        // Sceau du hasard : le joueur voit d'abord ce qu'il a tire (tournages scriptes compris : leur profil n'a pas de sceau)
        if self.coop.is_none() && self.watch.is_none() && !self.opts.demo && !self.opts.uicheck && self.opts.bench.is_none() && self.chance().is_some() {
            // 1.3.0 : hors defi du jour, roulette : garder le tirage ou le relancer (prix remis a 5 000 a
            // chaque depart ; une relance relance la partie et garde la roulette en cours)
            self.state = match self.chance() {
                Some((_, d)) if self.daily.is_none() => {
                    let paid = self.profile.chance_spins;
                    self.chance_roll.get_or_insert_with(|| crate::chance_roll::Roll { paid, ..crate::chance_roll::Roll::new(d) });
                    State::Chance { t: 0.0, sel: crate::chance_roll::PLAY }
                }
                _ => State::ChanceReveal { t: 0.0 },
            };
        }
        // premiere partie seul : la fee explique les bases (une fois par profil)
        if !self.profile.fairy_intro && self.coop.is_none() && self.watch.is_none() && !self.opts.demo && !self.opts.scripted && !self.opts.uicheck && self.opts.bench.is_none() {
            self.profile.fairy_intro = true;
            self.profile.save_synced(&ctx.root);
            self.sfx(ctx, "fairy");
            self.state = State::Fairy { talk: fairy_tip::Talk::Intro, page: 0, t: 0.0, ask: None };
        }
        // 1.3.0 : le heros arrive dans le monde (pas a la relance de la roulette, qui garde la scene)
        if self.coop.is_none() && self.watch.is_none() && !self.opts.demo && !self.opts.uicheck && self.opts.bench.is_none() && self.chance_roll.as_ref().is_none_or(|r| r.spins == 0) {
            self.after_arrival = Some(std::mem::replace(&mut self.state, State::Arrival { t: 0.0 }));
        }
        self.cam = None;
        self.rupee_chain = 0;
        self.suppress = true;
        // 1.3.0 : relance de la roulette : la musique du stage continue
        if self.chance_roll.as_ref().is_none_or(|r| r.spins == 0) {
            ctx.audio.stop_music(0.2);
            self.start_music(ctx);
        }
    }

    /// Lit les commandes de jeu (pas de simulation).
    pub(super) fn read_input(&mut self, ctx: &Ctx) -> PlayerInput {
        if self.opts.bench.is_some() {
            self.bench_angle += DT * 0.5;
            return PlayerInput {
                move_dir: Vec2::from_angle(self.bench_angle) * 0.8,
                aim: None,
                attack: false,
                dash: self.world.ticks.is_multiple_of(150),
                toggle_auto: false,
            };
        }
        if self.opts.demo {
            return self.demo_input();
        }
        let i = &ctx.input;
        let b = &self.bindings;
        let mut mv = Vec2::ZERO;
        if i.action(b, "up") {
            mv.y -= 1.0;
        }
        if i.action(b, "down") {
            mv.y += 1.0;
        }
        if i.action(b, "left") {
            mv.x -= 1.0;
        }
        if i.action(b, "right") {
            mv.x += 1.0;
        }
        let t = self.touch.read(i, ctx.scale as f32);
        let mv = (mv.normalize_or_zero() + i.stick(false) + t.mv).clamp_length_max(1.0);
        // visee tactile (doigt a droite) : l'epee frappe dans sa direction
        let attack = i.action(b, "attack") || t.aim.is_some() || t.attack;
        let dash = !self.suppress && (i.action_pressed(b, "dash") || t.dash);
        let toggle_auto = !self.suppress && (i.action_pressed(b, "toggle_auto") || t.toggle);
        let aim = match i.last_device {
            Device::Mouse => {
                let cam = self.cam.unwrap_or(self.world.player.pos);
                let off = (Vec2::new(ctx.view.x, ctx.view.y) * ctx.scale as f32 * 0.5).round();
                let m = cam + (i.mouse_px - off) / (ctx.scale as f32 * self.view_zoom);
                Some(m - (self.world.player.pos - Vec2::new(0.0, 8.0)))
            }
            Device::Gamepad => {
                let r = i.stick(true);
                (r.length_squared() > 0.05).then_some(r)
            }
            Device::Touch => t.aim,
            Device::Keyboard => None,
        };
        PlayerInput { move_dir: mv, aim, attack, dash, toggle_auto }
    }

    /// Pilote du mode demo : garde ses distances, ramasse les rubis et les coffres, esquive au dash.
    /// Sert aux captures et a juger l'equilibrage sans joueur.
    pub(super) fn demo_input(&mut self) -> PlayerInput {
        let w = &self.world;
        if let Some(move_dir) = w.cave_guide() {
            return PlayerInput { move_dir, ..Default::default() };
        }
        let me = w.player.pos;
        let mut flee = Vec2::ZERO;
        let mut close = 0;
        let mut crowd = 0;
        let mut nearest: Option<(f32, Vec2)> = None;
        for &p in &w.horde.pos {
            let d = me - p;
            let l2 = d.length_squared();
            if l2 < 60.0 * 60.0 {
                let l = l2.sqrt().max(1.0);
                flee += d / l * (60.0 - l) / 60.0;
                crowd += 1;
                if l < 22.0 {
                    close += 1;
                }
            }
            if nearest.is_none_or(|n| l2 < n.0) {
                nearest = Some((l2, -d));
            }
        }
        // peu d'ennemis autour : va au contact (portee de l'epee), sinon recule
        if crowd <= 5 {
            if let Some((l2, d)) = nearest {
                let l = l2.sqrt();
                let want = if l > 24.0 { d / l } else { -d / l.max(1.0) * 0.5 + d.perp() / l.max(1.0) };
                flee = flee * 0.5 + want;
            }
        }
        for s in &w.shots {
            let d = me - s.pos;
            if d.length_squared() < 40.0 * 40.0 {
                flee += d.normalize_or_zero() * 1.5;
            }
        }
        // objet le plus proche (les coffres comptent double)
        let pk = &w.pickups;
        let mut target: Option<(f32, Vec2)> = None;
        for i in 0..pk.len() {
            let d = pk.pos[i] - me;
            let mut l = d.length();
            if pk.kind[i].is_chest() {
                l *= 0.5;
            }
            if l < 180.0 && target.is_none_or(|t| l < t.0) {
                target = Some((l, d));
            }
        }
        // essai des replays : va voir la sorciere et la diseuse
        if self.chaos(1).is_some() {
            if let Some(n) = w.npcs.first() {
                target = Some((0.0, n.pos - me));
            }
        }
        // mini-boss : tourne autour de lui au lieu de le laisser derriere
        if let Some(i) = w.guest_index() {
            let d = w.horde.pos[i] - me;
            let l = d.length().max(1.0);
            target = Some((0.0, d / l * (l - 75.0) / 30.0 + d.perp() / l * 0.6));
        }
        // filme : meme chose autour d'un boss, d'un peu plus loin
        if let Some(i) = (0..w.horde.len()).find(|&i| self.opts.cinematic && (Some(w.horde.uid[i]) == w.final_uid || Some(w.horde.uid[i]) == w.boss_uid)) {
            let d = w.horde.pos[i] - me;
            let l = d.length().max(1.0);
            target = Some((0.0, d / l * (l - 105.0) / 25.0 + d.perp() / l * 0.7));
        }
        // boss final vaincu : sort par le portail (essais jusqu'a l'ecran de victoire)
        if let Some(p) = w.portal {
            target = Some((0.0, p - me));
        }
        self.bench_angle += DT * 0.35;
        let wander = Vec2::from_angle(self.bench_angle) * 0.35;
        let seek = target.map(|t| t.1.normalize_or_zero() * 0.8).unwrap_or(wander);
        let mut mv = (flee * 1.6 + seek).clamp_length_max(1.0);
        if self.opts.cinematic {
            // filme : direction lissee (~0,4 s) et toujours en marche, pour un mouvement naturel a l'image
            let want = (mv + wander * 2.0).normalize_or(self.demo_mv);
            self.demo_mv = self.demo_mv.lerp(want, 1.0 - (-DT / 0.4).exp());
            mv = self.demo_mv.normalize_or_zero() * self.demo_mv.length().clamp(0.75, 1.0);
        }
        PlayerInput { move_dir: mv, aim: None, attack: false, dash: close >= 3 && w.player.dash_cd <= 0.0, toggle_auto: false }
    }

    /// Choix d'une montee de niveau : une fusion proposee passe en tete (preselectionnee) et le jingle
    /// des secrets d'A Link to the Past l'annonce.
    pub(super) fn levelup_offers(&mut self, ctx: &mut Ctx) -> Vec<Offer> {
        let mut offers = self.world.roll_offers();
        offers.sort_by_key(|o| !matches!(o, Offer::Evolve(_)));
        if matches!(offers.first(), Some(Offer::Evolve(_))) {
            self.sfx(ctx, "fusion_offer");
        }
        offers
    }

    /// Niveaux et coffres en attente : ouvre l'ecran correspondant.
    pub(super) fn check_pending(&mut self, ctx: &mut Ctx) -> bool {
        // test de charge et bande-annonce : choix automatiques, sans ecran (aucun menu au milieu d'un plan filme)
        if self.opts.bench.is_some() || self.opts.cinematic {
            if self.opts.gear.is_some() {
                // equipement fixe : rien ne s'y ajoute
                (self.world.pending_levels, self.world.pending_rewards) = (0, 0);
                self.world.pending_chests.clear();
            }
            while self.world.pending_levels > 0 {
                self.world.pending_levels -= 1;
                let o = self.world.roll_offers();
                self.world.apply_offer(o[0]);
            }
            while let Some(big) = self.world.pending_chests.pop() {
                self.world.open_chest(big);
            }
            if let Some(k) = self.npc_met.take() {
                self.world.remove_npc(k);
            }
            while self.world.pending_rewards > 0 {
                self.world.pending_rewards -= 1;
                let o = self.roll_reward();
                if let Some(id) = reward::apply(&mut self.world, &self.meta, o[0]) {
                    self.run_relics.push(id);
                    self.hud.relics = self.relic_icons(&ctx.atlas);
                }
            }
            return false;
        }
        // coop : un choix local attend encore son pas (quelques images) avant le suivant
        if self.coop_queued() {
            return false;
        }
        // tout est au maximum et le bonus de niveau est deja choisi : il s'applique sans ecran
        if let Some(f) = self.fallback {
            let mut given = false;
            let mut left = self.world.pending_levels;
            while left > 0 && self.world.roll_offers().iter().all(|o| matches!(o, Offer::Heal | Offer::Rupees)) {
                left -= 1;
                self.take_level(Some(f));
                given = true;
            }
            if given {
                self.sfx(ctx, if f == Offer::Heal { "fairy_pickup" } else { "pick" });
            }
        }
        if self.world.pending_levels > 0 {
            let offers = self.levelup_offers(ctx);
            self.state = State::LevelUp { offers, sel: 0, t: 0.0 };
            ctx.audio.duck_music(0.45, 0.2);
            return true;
        }
        // champion vaincu : le menu attend la fin du ralenti (pas en coop : le temps n'y ralentit pas)
        if self.world.pending_rewards > 0 && self.reward_fx.is_none_or(|f| self.world.ticks >= f.2) {
            let offers = self.roll_reward();
            self.state = State::Reward { offers, sel: 0, t: 0.0 };
            ctx.audio.duck_music(0.45, 0.2);
            return true;
        }
        if !self.world.pending_chests.is_empty() {
            // coop : le coffre reste en attente jusqu'a son ouverture, au meme pas dans tous les jeux
            let big = if self.coop_run() { self.world.pending_chests[0] } else { self.world.pending_chests.remove(0) };
            let options = self.world.evolution_choices();
            if options.len() > 1 {
                self.state = State::EvoChoice { options, big, sel: 0, t: 0.0 };
                ctx.audio.duck_music(0.35, 0.2);
                return true;
            }
            let reward = self.take_chest(big, None);
            // coop : la partie continue autour : pas de chute ni de coups, l'ouverture tout de suite
            let t = if self.coop_run() && big { crate::chest::OPEN[1] - 0.4 } else { 0.0 };
            self.state = State::Chest { reward, big, t };
            ctx.audio.duck_music(0.35, 0.2);
            return true;
        }
        if let Some(kind) = self.npc_met.take() {
            self.sfx(ctx, "pause");
            match kind {
                sim::npc::NpcKind::Fortune => {
                    let sel = self.fortune_first();
                    self.state = State::Fortune { phase: crate::fortune::Phase::Menu, sel, t: 0.0 };
                    self.play_music(ctx, "fortune_teller", 0.5);
                }
                sim::npc::NpcKind::Witch => {
                    self.state = State::Witch { sel: 0, t: 0.0 };
                    ctx.audio.duck_music(0.45, 0.2);
                }
                sim::npc::NpcKind::Morshu => {
                    self.state = State::Morshu { sel: 0, t: 0.0 };
                    ctx.audio.duck_music(0.45, 0.2);
                }
                sim::npc::NpcKind::Merchant => {
                    // il se presente, puis ses armes (replay : directement ses armes)
                    self.roll_merchant();
                    self.state = if self.watch.is_some() {
                        State::Merchant { sel: 0, t: 0.0, warn: 0.0 }
                    } else {
                        State::Fairy { talk: fairy_tip::Talk::Merchant, page: 0, t: 0.0, ask: None }
                    };
                    ctx.audio.duck_music(0.45, 0.2);
                }
            }
            return true;
        }
        false
    }

    pub(super) fn resume(&mut self, ctx: &mut Ctx) {
        if !self.check_pending(ctx) {
            self.state = State::Playing;
            ctx.audio.duck_music(1.0, 0.25);
            // 1.6.1 : ce que la fusion a rapporte, au-dessus du heros (plusieurs choix a la suite : a la fin)
            let gain = std::mem::take(&mut self.juice.fused);
            if gain > 0 && !self.seeking() {
                self.juice.say_hero(self.lang.get("ui.fusion_gain").replace("{n}", &gain.to_string()), rgb(168, 212, 148));
            }
        }
        self.suppress = true;
    }

    pub(super) fn bench_refill(&mut self) {
        let Some(n) = self.opts.bench else { return };
        let have = self.world.horde.len() as u32;
        if have < n {
            let kinds = ["soldier_green", "soldier_blue", "rat", "rope"];
            let k = self.content.enemy_index(kinds[self.rng.below(4) as usize]).unwrap_or(0);
            self.world.spawn_burst(k, (n - have).min(64), Pattern::Pack);
        }
    }

    /// Regles de la partie : celles du defi du jour, sinon le profil du joueur ; Boss Rush : les memes pour tous
    /// (difficulte Normal, aucun Sceau, pas de tirage), les temps se comparent.
    pub(super) fn rules(&self) -> std::borrow::Cow<'_, Profile> {
        use std::borrow::Cow;
        match &self.daily {
            Some(d) => Cow::Borrowed(&d.rules),
            None if self.quest.is_some() => Cow::Borrowed(self.quest.as_ref().unwrap_or(&self.profile)),
            None if self.opts.map == stages::RUSH => Cow::Owned(Profile { difficulty: 1, seals: Default::default(), ..self.profile.clone() }),
            None => Cow::Borrowed(&self.profile),
        }
    }

    /// Ecran des personnages, sur le personnage du profil s'il est disponible.
    pub(super) fn char_select(&mut self) -> State {
        // recherche ou choix d'avant (menu Personnalisation) oublies
        self.fit = None;
        self.char_query = Default::default();
        (self.char_lock, self.skin_browse, self.char_top) = (false, None, 0);
        let want = if self.profile.character.is_empty() { &self.opts.character } else { &self.profile.character };
        let open = self.content.characters.get(want).is_some_and(|d| chars::unlocked(&self.content, d, &self.profile));
        let want = want.clone();
        // liste du jour a jour d'abord : elle decalerait les rangs
        if chars::refresh_wanted(&self.content, &mut self.profile, crate::profile::today()) {
            chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        }
        // 1.5.5 : la Selection s'il y est, sinon son univers
        let pick = chars::page_of(&self.content, &self.profile, chars::PICK_PAGE).0.iter().position(|id| *id == want).map(|k| (chars::PICK_PAGE, k));
        let (page, sel) = pick.or_else(|| chars::locate(&self.content, &want)).filter(|_| open).unwrap_or((1, 0));
        State::CharSelect { page, sel }
    }

    /// Stage suivant (deja ouvert), s'il existe.
    pub(super) fn next_stage(&self) -> Option<String> {
        // coop : le stage suivant se choisit dans le salon
        if self.coop.is_some() {
            return None;
        }
        let ids = if self.world.map.dlc > 0 { stages::dlc_ids(&self.content) } else { self.stage_ids.clone() };
        let k = ids.iter().position(|s| *s == self.world.map_id).filter(|&k| k < stages::LAST)?;
        let id = ids.get(k + 1)?;
        stages::unlocked(&ids, &self.profile, k + 1).then(|| id.clone())
    }

    /// Stages de l'ecran de choix : ceux du voyage, ou ceux du DLC.
    pub(super) fn select_ids(&self) -> Vec<String> {
        if self.dlc { stages::dlc_ids(&self.content) } else { self.stage_ids.clone() }
    }
}
