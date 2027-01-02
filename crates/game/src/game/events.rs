//! Evenements de la simulation : sons, effets, annonces et musique.
use super::*;
use sim::guest::{Act, Who};

impl Game {
    pub(super) fn play_music(&mut self, ctx: &mut Ctx, id: &str, fade: f32) {
        if let Some(def) = self.audio_cfg.music_def(id) {
            let root = ctx.root.clone();
            if ctx.audio.music_id() != Some(id) {
                self.music_since = ctx.real_time;
            }
            ctx.audio.play_music(id, &def, &root, fade);
        } else {
            log::warn!("musique inconnue : {id}");
        }
    }

    pub(super) fn start_music(&mut self, ctx: &mut Ctx) {
        let id = self.world.map.music.clone();
        self.play_music(ctx, &id, 1.0);
        ctx.audio.duck_music(1.0, 0.2);
        self.boss_music = false;
        // navigateur : les musiques des boss sont telechargees et decodees des maintenant
        for id in [self.world.map.boss_music.clone(), self.world.map.final_music.clone(), self.world.map.turn_music.clone(), self.world.guest_def.music.clone()] {
            if let Some(def) = self.audio_cfg.music_def(&id) {
                ctx.audio.prefetch(&def);
            }
        }
    }

    /// Annonce d'un mini-boss, avec son nom.
    pub(super) fn guest_text(&self, key: &str) -> String {
        self.lang.get(key).replace("{n}", self.lang.get(&format!("enemy.{}", self.world.map.guest)))
    }

    pub(super) fn sfx(&mut self, ctx: &mut Ctx, event: &str) {
        self.sfx_p(ctx, event, 1.0, 1.0);
    }

    /// Son propre a un ennemi (« shot.agahnim »...), sinon le son commun de l'evenement.
    pub(super) fn sfx_enemy(&mut self, ctx: &mut Ctx, event: &str, kind: u16) {
        let prefix = if event == "enemy_shot" { "shot" } else { event };
        let key = format!("{prefix}.{}", self.content.enemy_ids[kind as usize]);
        if self.audio_cfg.events.contains_key(&key) {
            self.sfx(ctx, &key);
        } else {
            self.sfx(ctx, event);
        }
    }

    pub(super) fn sfx_p(&mut self, ctx: &mut Ctx, event: &str, gain: f32, pitch: f32) {
        if self.seeking() {
            return;
        }
        let Some(list) = self.audio_cfg.events.get(event) else { return };
        if list.is_empty() {
            return;
        }
        let name = &list[self.rng.below(list.len() as u32) as usize];
        ctx.audio.play(name, gain, pitch);
    }

    /// Son d'une scene (coffre, prestige, mort de Ganon...) : les plus lourds font aussi vibrer la manette.
    pub(super) fn sfx_scene(&mut self, ctx: &mut Ctx, event: &str, gain: f32, pitch: f32) {
        self.sfx_p(ctx, event, gain, pitch);
        if let Some((power, secs)) = scene_shake(event, gain) {
            self.rumble(ctx, power, secs);
        }
    }

    /// Fait vibrer la manette (option des Options), jamais en regardant un replay.
    pub(super) fn rumble(&self, ctx: &mut Ctx, power: f32, secs: f32) {
        if self.settings.rumble && self.watch.is_none() {
            ctx.input.vibrate(power, secs);
        }
    }

    pub(super) fn weapon_sfx(&mut self, ctx: &mut Ctx, weapon: u16) {
        if let Some(d) = self.content.weapons.get(weapon as usize) {
            let key = d.sfx.clone();
            if !key.is_empty() {
                self.sfx(ctx, &key);
            }
        }
    }

    pub(super) fn on_events(&mut self, ctx: &mut Ctx) {
        let mut evs = std::mem::take(&mut self.events);
        evs.clear();
        evs.append(&mut self.world.events);
        self.tick_area_hits = 0;
        // souffle de Bob-omb : les morts en masse restent sobres, le souffle fait le spectacle
        let clearing = evs.iter().any(|e| matches!(e, Event::ScreenClear { .. }));
        // manette : seulement les grands moments, et jamais en regardant un replay
        let (local, me) = (self.world.local, self.world.player.pos);
        for (power, secs) in evs.iter().filter_map(|e| shake_of(e, local, me)) {
            self.rumble(ctx, power, secs);
        }
        for ev in evs.iter().copied() {
            match ev {
                Event::Swing { weapon, .. } => {
                    self.weapon_sfx(ctx, weapon);
                    if self.content.weapons[weapon as usize].beam.is_some() {
                        self.sfx(ctx, "beam");
                    }
                }
                Event::Fire { weapon, .. } => self.weapon_sfx(ctx, weapon),
                Event::Dash { pos, dir } => {
                    self.sfx(ctx, "dash");
                    self.juice.anim(self.vis.dust, pos - dir * 4.0, 0.3);
                    self.juice.debris(pos, -dir, 5, [0.85, 0.8, 0.6, 1.0], 50.0, false);
                    self.juice.add_trauma(0.08, 0.3);
                }
                Event::EnemyHit { pos, kind, damage, crit, dir, weapon } => {
                    let boss = self.content.enemies[kind as usize].boss;
                    // brulure et flammes au sol : discret, sans etincelle ni son
                    if weapon == u16::MAX || dir == Vec2::ZERO {
                        self.juice.number(pos - Vec2::new(0.0, 14.0), damage, NumKind::Dot);
                        continue;
                    }
                    // nuage de poudre : touches continues, discretes (petits chiffres, sans son)
                    if self.content.weapons[weapon as usize].kind == WeaponKind::Aura && !crit {
                        self.juice.number(pos - Vec2::new(0.0, 14.0), damage, NumKind::Dot);
                        continue;
                    }
                    if matches!(
                        self.content.weapons[weapon as usize].kind,
                        WeaponKind::Lob | WeaponKind::Slam | WeaponKind::Pillars
                    ) {
                        self.tick_area_hits += 1;
                    }
                    let nk = if boss {
                        NumKind::Boss
                    } else if crit {
                        NumKind::Crit
                    } else {
                        NumKind::Normal
                    };
                    let top = if boss { 58.0 } else { 14.0 };
                    self.juice.number(pos - Vec2::new(0.0, top), damage, nk);
                    let rot = dir.y.atan2(dir.x) + FRAC_PI_4;
                    self.juice.anim_rot(self.vis.spark, pos - Vec2::new(0.0, 9.0) - dir * 3.0, 0.1, rot);
                    self.juice.debris(pos - Vec2::new(0.0, 6.0), dir, 1, [1.0, 1.0, 0.8, 1.0], 90.0, true);
                    if boss {
                        self.sfx(ctx, "boss_hit");
                    } else if crit {
                        self.sfx(ctx, "enemy_crit");
                        self.juice.add_trauma(0.1, 0.3);
                    } else {
                        self.sfx(ctx, "enemy_hit");
                    }
                }
                Event::EnemyKilled { pos, dir, elite, kind, seed } => {
                    if let Some(n) = self.run_kills.get_mut(kind as usize) {
                        *n += 1;
                    }
                    self.run_elites += elite as u32;
                    // le corps est projete en tournoyant (dans le sens du coup)
                    let k = kind as usize;
                    if !self.content.enemies[k].boss {
                        let (anim, flip) = match self.vis.cast_of(seed, self.content.enemies[k].shoots()) {
                            Some(c) if !self.world.is_visitor(kind) => c.pick(FACE_DOWN, true),
                            _ => self.vis.enemies[k].pick(FACE_DOWN, 0.0, false),
                        };
                        let f = *ctx.atlas.frame(anim, 0.0);
                        let d = if dir == Vec2::ZERO { self.rng.dir() } else { dir };
                        self.juice.corpse(f, pos, d, flip, self.vis.enemy_scale[k], if clearing { 1.6 } else { 1.0 });
                    }
                    // Pyramide de WTF ? : poussiere et nuage de toutes les couleurs
                    let gay = self.world.map.cast.then(|| crate::worldrec::rainbow(seed as f32 * 0.137));
                    self.juice.debris(pos - Vec2::new(0.0, 5.0), dir, 3, gay.unwrap_or(DUST), 110.0, false);
                    if !clearing {
                        self.juice.anim_ex(self.vis.poof, pos - Vec2::new(0.0, 7.0), 0.31, 0.0, 1.0, gay.unwrap_or(WHITE), false);
                        self.sfx(ctx, "enemy_die");
                        self.juice.add_trauma(0.02, 0.2);
                    }
                    if elite {
                        self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 40.0, 0.4, GOLD);
                        self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 14, GOLD, 120.0, true);
                        self.juice.add_trauma(0.25, 0.5);
                    }
                    if self.director.kill(self.world.time) {
                        self.mass_kill(ctx);
                    }
                }
                // coop : un allie touche, seulement les eclats
                Event::PlayerHurt { pos, slot, .. } if slot != self.world.local => {
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 6, rgb(230, 40, 40), 80.0, false);
                }
                Event::PlayerHurt { pos, .. } => {
                    self.sfx(ctx, "hurt");
                    self.juice.add_trauma(0.5, 0.75);
                    self.juice.hitstop(0.07);
                    self.juice.flash([0.9, 0.1, 0.1, 0.3], 0.25);
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 8, rgb(230, 40, 40), 100.0, false);
                    self.hud.heart_shake = 1.0;
                }
                // coop : a terre tant qu'un allie tient debout (un allie proche le releve)
                Event::PlayerDied { pos, slot } if self.world.coop() && (self.world.any_alive() || !self.run_open) => {
                    if self.run_open {
                        let me = slot == self.world.local;
                        let s = if me { self.lang.get("ui.coop.down").to_string() } else { self.lang.get("ui.coop.ally_down").replace("{s}", &self.hero_name(slot)) };
                        self.hud.banner(&s, rgb(255, 120, 110), 2.5);
                        self.sfx(ctx, if me { "die" } else { "hurt" });
                    }
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 40.0, 0.5, WHITE);
                }
                Event::PlayerDied { pos, .. } => {
                    let root = ctx.root.clone();
                    self.commit_run(&root, false);
                    self.collect_unlocks();
                    self.sfx(ctx, "die");
                    self.state = State::Dying(0.0);
                    ctx.audio.stop_music(2.0);
                    self.juice.flash([1.0, 1.0, 1.0, 0.6], 0.5);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 60.0, 0.6, WHITE);
                }
                Event::Pickup { pos, kind, value } => match kind {
                    PickupKind::Heart => {
                        self.sfx(ctx, "heart");
                        self.juice.ring(pos - Vec2::new(0.0, 6.0), 2.0, 16.0, 0.3, rgb(255, 120, 140));
                    }
                    PickupKind::Chest | PickupKind::BigChest => {}
                    PickupKind::Magnet => {
                        self.sfx(ctx, "net_pickup");
                        let s = self.lang.get("ui.pickup_net").to_string();
                        self.hud.banner(&s, rgb(150, 230, 150), 2.0);
                        self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 120.0, 0.5, rgb(150, 230, 150));
                    }
                    // petite fee du Grand Envol : un coeur, sans bandeau ni eclair
                    PickupKind::Fairy if value > 0 => {
                        self.sfx(ctx, "heart");
                        self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 22.0, 0.35, rgb(115, 190, 255));
                    }
                    PickupKind::Fairy => {
                        self.sfx(ctx, "fairy_pickup");
                        self.sfx(ctx, "fairy");
                        let s = self.lang.get("ui.pickup_fairy").to_string();
                        self.hud.banner(&s, rgb(255, 170, 230), 2.0);
                        self.juice.flash([1.0, 0.8, 0.95, 0.35], 0.4);
                        self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 50.0, 0.5, rgb(255, 170, 230));
                        self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 16, rgb(255, 200, 240), 90.0, true);
                    }
                    PickupKind::Medallion | PickupKind::Star | PickupKind::Hammer => {}
                    PickupKind::Arrows | PickupKind::Shield | PickupKind::Puff => {
                        let (snd, key, col) = match kind {
                            PickupKind::Arrows => ("arrows_pickup", "ui.pickup_arrows", crate::powers::ARROWS),
                            PickupKind::Shield => ("shield_pickup", "ui.pickup_shield", crate::powers::SHIELD),
                            _ => ("puff_pickup", "ui.pickup_puff", crate::spores::COLOR),
                        };
                        self.sfx(ctx, snd);
                        let s = self.lang.get(key).to_string();
                        self.hud.banner(&s, col, 2.2);
                        let at = pos - Vec2::new(0.0, 8.0);
                        if kind == PickupKind::Puff {
                            // le chapeau eclate : une couronne de bouffees jusqu'au bord du nuage, sans flash
                            self.sfx(ctx, "powder");
                            self.juice.ring(pos, 6.0, sim::spores::CLOUD, 0.3, col);
                            for k in 0..8 {
                                let q = pos + Vec2::from_angle(k as f32 * TAU / 8.0) * sim::spores::CLOUD * 0.6;
                                self.juice.anim_ex(self.vis.poof, q, 0.35, 0.0, 1.5, crate::spores::puff_color(k), false);
                            }
                            self.juice.debris(at, Vec2::ZERO, 16, crate::spores::DIZZY[1], 110.0, false);
                            continue;
                        }
                        self.juice.ring(at, 60.0, 6.0, 0.3, col);
                        self.juice.ring(at, 4.0, 80.0, 0.5, col);
                        self.juice.debris(at, Vec2::ZERO, 18, col, 140.0, true);
                        self.juice.flash([col[0], col[1], col[2], 0.3], 0.3);
                    }
                    _ => {
                        // les rubis ramasses en chaine montent la gamme
                        self.rupee_chain = (self.rupee_chain + 1).min(16);
                        self.rupee_chain_t = 0.7;
                        let pitch = 1.0 + 0.045 * (self.rupee_chain - 1) as f32;
                        self.sfx_p(ctx, "rupee", 1.0, pitch);
                        let c = match kind {
                            PickupKind::RupeeBlue => rgb(120, 160, 255),
                            PickupKind::RupeeRed => rgb(255, 110, 110),
                            _ => rgb(140, 255, 140),
                        };
                        self.juice.debris(pos - Vec2::new(0.0, 6.0), Vec2::ZERO, if value >= 5 { 6 } else { 2 }, c, 60.0, true);
                    }
                },
                // coop : le niveau d'un allie, seulement l'onde
                Event::LevelUp { pos, slot, .. } if slot != self.world.local => {
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, self.content.rules.levelup_wave_radius, 0.45, WHITE);
                }
                Event::LevelUp { pos, .. } => {
                    self.sfx(ctx, "level_up");
                    self.sfx(ctx, "level_wave");
                    let r = self.content.rules.levelup_wave_radius;
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, r, 0.45, WHITE);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, r * 0.6, 0.35, GOLD);
                    self.juice.flash([1.0, 1.0, 0.85, 0.2], 0.18);
                    self.juice.add_trauma(0.3, 0.5);
                }
                Event::AutoToggled { .. } => {
                    self.sfx(ctx, "toggle_auto");
                    self.hud.mode_banner = 1.5;
                }
                Event::Explosion { pos, radius, .. } => {
                    let sc = (radius / 20.0).clamp(1.0, 4.0).round();
                    self.juice.anim_ex(self.vis.explosion, pos - Vec2::new(0.0, 4.0), 0.36, 0.0, sc, WHITE, false);
                    self.juice.ring(pos - Vec2::new(0.0, 4.0), 4.0, radius, 0.3, FIRE);
                    self.juice.debris(pos - Vec2::new(0.0, 4.0), Vec2::ZERO, 8, FIRE, 130.0, true);
                    self.juice.add_trauma(0.12 + radius * 0.002, 0.5);
                    self.sfx(ctx, "explosion");
                }
                // graine de lance-pierre : discret, il y en a beaucoup
                Event::Pop { pos, radius, weapon } if matches!(self.content.weapons[weapon as usize].status, Some(sim::defs::StatusDef::Freeze { .. })) => {
                    // explosion de glace : eclats de cristal en couronne, onde bleue
                    let at = pos - Vec2::new(0.0, 6.0);
                    self.juice.anim_ex(self.vis.ice_shatter, at, 0.3, 0.0, 1.0, WHITE, false);
                    for k in 0..6 {
                        let d = Vec2::from_angle(k as f32 / 6.0 * std::f32::consts::TAU + 0.2);
                        self.juice.anim_ex(self.vis.ice_shatter, at + d * radius * 0.7, 0.26, 0.0, 1.0, WHITE, false);
                    }
                    self.juice.ring(at, 4.0, radius, 0.3, ICE);
                    self.juice.debris(at, Vec2::ZERO, 8, ICE, 120.0, true);
                    self.juice.add_trauma(0.05, 0.3);
                    self.sfx(ctx, "frozen");
                }
                Event::Pop { pos, radius, .. } => {
                    // l'image a la taille de l'eclat (20 px de rayon a l'echelle 1)
                    self.juice.anim_ex(self.vis.explosion, pos - Vec2::new(0.0, 6.0), 0.24, 0.0, (radius / 20.0).clamp(0.4, 1.5), WHITE, false);
                    self.juice.ring(pos - Vec2::new(0.0, 6.0), 4.0f32.min(radius * 0.5), radius, 0.24, FIRE);
                    self.juice.debris(pos - Vec2::new(0.0, 6.0), Vec2::ZERO, 3, FIRE, 70.0, true);
                }
                Event::Slam { pos, radius, weapon } => {
                    let def = &self.content.weapons[weapon as usize];
                    let fire = matches!(def.status, Some(sim::defs::StatusDef::Burn { .. }));
                    if def.kind == WeaponKind::Jump {
                        self.sfx(ctx, "land");
                    }
                    let n = (radius / 8.0) as u32;
                    if fire {
                        self.juice.ring(pos - Vec2::new(0.0, 2.0), 6.0, radius, 0.4, FIRE);
                        for k in 0..n {
                            let a = k as f32 / n as f32 * TAU;
                            let p = pos + Vec2::from_angle(a) * radius * 0.75;
                            self.juice.anim_zone(self.vis.flame, p, pos, 0.4, true);
                        }
                        self.juice.debris(pos, Vec2::ZERO, 12, FIRE, 160.0, true);
                        self.sfx(ctx, "explosion");
                    } else {
                        self.juice.ring(pos - Vec2::new(0.0, 2.0), 6.0, radius, 0.35, rgb(240, 220, 160));
                        for k in 0..n {
                            let a = k as f32 / n as f32 * TAU;
                            let p = pos + Vec2::from_angle(a) * radius * 0.7;
                            self.juice.anim_zone(self.vis.dust, p, pos, 0.25, false);
                        }
                        self.juice.debris(pos, Vec2::ZERO, 10, DUST, 140.0, false);
                    }
                    self.juice.add_trauma(if radius > 90.0 { 0.55 } else { 0.25 }, 0.7);
                    if radius > 90.0 {
                        self.juice.flash([1.0, 0.95, 0.8, 0.22], 0.2);
                    }
                }
                Event::Pillar { pos, radius, .. } => {
                    let sc = (radius / 10.0).clamp(1.0, 3.0).round();
                    self.juice.anim_ex(self.vis.flame, pos, 0.4, 0.0, sc, WHITE, true);
                    self.juice.ring(pos - Vec2::new(0.0, 4.0), 3.0, radius, 0.25, FIRE);
                    self.juice.add_trauma(0.06, 0.4);
                    self.sfx(ctx, "explosion");
                }
                Event::Windup { pos, kind } => {
                    if self.content.enemies[kind as usize].boss {
                        self.juice.anim_ex(self.vis.spark, pos - Vec2::new(0.0, 66.0), 0.2, 0.0, 2.0, WHITE, true);
                    }
                    self.sfx_enemy(ctx, "windup", kind);
                }
                Event::EnemyShot { kind, .. } => self.sfx_enemy(ctx, "enemy_shot", kind),
                Event::ShotBlast { pos, radius } => {
                    let sc = (radius / 18.0).clamp(1.0, 3.0).round();
                    self.juice.anim_ex(self.vis.explosion, pos - Vec2::new(0.0, 4.0), 0.36, 0.0, sc, WHITE, false);
                    self.juice.ring(pos - Vec2::new(0.0, 4.0), 4.0, radius, 0.3, rgb(255, 90, 60));
                    self.juice.add_trauma(0.2, 0.5);
                    self.sfx(ctx, "shot_blast");
                }
                Event::Revived { pos, slot, fairy } => {
                    self.sfx(ctx, "fairy");
                    self.sfx(ctx, "fairy_pickup");
                    let s = match self.world.coop() {
                        true if slot == self.world.local => self.lang.get("ui.coop.revived_me").to_string(),
                        true => self.lang.get("ui.coop.revived").replace("{s}", &self.hero_name(slot)),
                        false => self.lang.get("ui.fairy_revive").to_string(),
                    };
                    // ecran plein : la partie s'arrete 2 s (sauf en coop, ou le temps est commun)
                    self.revive_fx = Some((0.0, fairy, s));
                    // premiere chute d'un nouveau joueur : c'est la fee des debutants, elle s'explique ensuite
                    self.helper_talk = fairy && self.world.player.falls == 1 && self.watch.is_none() && !self.opts.demo && self.helper_fairy();
                    self.juice.hitstop(REVIVE_FX);
                    self.juice.flash([1.0, 0.8, 0.95, 0.6], 0.6);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 90.0, 0.6, rgb(255, 170, 230));
                }
                Event::BossSlam { pos, radius } => {
                    self.juice.ring(pos - Vec2::new(0.0, 2.0), 6.0, radius, 0.4, rgb(230, 200, 150));
                    self.juice.ring(pos - Vec2::new(0.0, 2.0), 2.0, radius * 0.6, 0.3, rgb(255, 255, 220));
                    self.juice.add_trauma(0.45, 0.6);
                    self.sfx(ctx, "boss_slam");
                }
                // 1.4.1 : Lanmola plonge dans le sable ou en jaillit
                Event::Burrow { pos, down, kind } => {
                    let sand = rgb(220, 190, 120);
                    let r = self.content.enemies[kind as usize].radius;
                    self.juice.scatter(self.vis.dust, pos, r * 0.6, 14, 110.0 + r * 2.0, rgb(245, 220, 165));
                    self.juice.ring(pos - Vec2::new(0.0, 2.0), 4.0, if down { 22.0 } else { 34.0 }, 0.4, sand);
                    self.juice.debris(pos - Vec2::new(0.0, 4.0), Vec2::new(0.0, -1.0), if down { 10 } else { 22 }, sand, if down { 70.0 } else { 130.0 }, false);
                    self.juice.add_trauma(if down { 0.2 } else { 0.45 }, 0.4);
                    self.sfx(ctx, if down { "quake_1" } else { "bombable_wall" });
                }
                Event::Teleport { from, to, kind } => {
                    // 1.6.0 : la poussiere s'eparpille de tous cotes la ou il part et la ou il arrive
                    let r = self.content.enemies[kind as usize].radius;
                    for at in [from, to] {
                        self.juice.scatter(self.vis.dust, at, r * 0.6, 16, 130.0 + r * 2.0, crate::bossvis::MAGIC);
                        self.juice.debris(at - Vec2::new(0.0, 6.0), Vec2::ZERO, 18, rgb(215, 160, 255), 150.0, false);
                    }
                    self.juice.ring(from - Vec2::new(0.0, 12.0), 20.0, 2.0, 0.35, rgb(200, 140, 255));
                    self.juice.ring(to - Vec2::new(0.0, 12.0), 2.0, 26.0, 0.4, rgb(200, 140, 255));
                    self.sfx(ctx, "teleport");
                }
                Event::EliteSpawned { pos } => {
                    self.sfx(ctx, "elite");
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 30.0, 0.5, GOLD);
                }
                Event::BossSpawned { pos, last, .. } => {
                    self.sfx(ctx, "boss_spawn");
                    let s = self.lang.get(if last { "ui.final_boss_banner" } else { "ui.boss" }).to_string();
                    self.hud.banner(&s, rgb(255, 110, 110), 2.8);
                    self.juice.add_trauma(0.6, 0.8);
                    self.juice.flash([0.4, 0.0, 0.0, 0.3], 0.5);
                    self.juice.ring(pos - Vec2::new(0.0, 16.0), 6.0, 80.0, 0.6, rgb(255, 80, 80));
                    let m = &self.world.map;
                    let id = if last && !m.final_music.is_empty() { m.final_music.clone() } else { m.boss_music.clone() };
                    if !id.is_empty() {
                        self.play_music(ctx, &id, 1.0);
                        self.boss_music = true;
                    }
                }
                Event::BossSplit { pos, .. } => {
                    // 1.4.1 : la tete s'envole, la coque vole en eclats
                    self.sfx(ctx, "pot_break");
                    self.sfx(ctx, "boss_hit");
                    self.juice.flash([1.0, 1.0, 1.0, 0.5], 0.3);
                    self.juice.ring(pos - Vec2::new(0.0, 20.0), 4.0, 90.0, 0.45, WHITE);
                    self.juice.debris(pos - Vec2::new(0.0, 20.0), Vec2::ZERO, 30, rgb(190, 230, 255), 160.0, true);
                    self.juice.add_trauma(0.5, 0.6);
                }
                Event::BossTurned { pos, kind } => {
                    // sa premiere forme ne mourra pas : vaincue maintenant (bestiaire)
                    let into = &self.content.enemy_ids[kind as usize];
                    if let Some(k) = self.content.enemies.iter().position(|e| e.turns.as_ref().is_some_and(|t| t.1 == *into)) {
                        self.run_kills[k] += 1;
                    }
                    self.sfx(ctx, "boss_spawn");
                    self.juice.flash([0.5, 0.2, 0.7, 0.6], 0.6);
                    for r in [70.0, 130.0] {
                        self.juice.ring(pos - Vec2::new(0.0, 30.0), 6.0, r, 0.6, rgb(180, 110, 255));
                    }
                    self.juice.debris(pos - Vec2::new(0.0, 30.0), Vec2::ZERO, 40, rgb(90, 60, 160), 180.0, true);
                    self.juice.add_trauma(0.8, 1.0);
                    let id = self.world.map.turn_music.clone();
                    if self.boss_music && !id.is_empty() {
                        self.play_music(ctx, &id, 1.0);
                    }
                }
                Event::BossDied { pos, last, kind } => {
                    self.run_bosses += 1;
                    if !self.world.map.rush.is_empty() && self.run_marks.len() <= self.world.step {
                        self.run_marks.push(self.world.time);
                    }
                    // premiere victoire sur Ganon (seul) : mort epique, puis generique au portail
                    let ganon = self.content.enemy_ids.get(kind as usize).is_some_and(|id| id == "ganon");
                    let wtf = self.world.map.cast && self.watch.is_none();
                    // 1.6.0 : dernier boss du dernier stage du DLC : la meme chose, avec sa scene et son generique
                    let vaati = self.world.map.dlc > 0 && self.content.maps.values().all(|m| m.dlc <= self.world.map.dlc);
                    let seen = if vaati { self.profile.ending_minish } else { self.profile.ending };
                    if last && (ganon || vaati) && (wtf || !seen) && self.coop.is_none() && self.quest.is_none() {
                        self.ending_run = !seen;
                        log::info!("fin du jeu : dernier boss vaincu une premiere fois ({:.1} s de jeu reel)", ctx.real_time);
                        self.state = State::GanonDeath { t: 0.0, pos };
                    }
                    self.unlock_weapons_from(ctx, kind);
                    if last {
                        ctx.audio.stop_music(1.5);
                        self.boss_music = false;
                    }
                    self.director.request(Moment::Boss);
                    self.sfx(ctx, "boss_die");
                    self.juice.flash([1.0, 1.0, 1.0, 0.7], 0.6);
                    for (k, r) in [60.0, 110.0, 170.0].iter().enumerate() {
                        self.juice.ring(pos - Vec2::new(0.0, 16.0), 4.0 + k as f32 * 10.0, *r, 0.5 + k as f32 * 0.15, if k == 1 { GOLD } else { WHITE });
                    }
                    self.juice.debris(pos - Vec2::new(0.0, 16.0), Vec2::ZERO, 40, GOLD, 180.0, true);
                    self.juice.add_trauma(0.8, 1.0);
                    let s = self.lang.get("ui.boss_down").to_string();
                    self.hud.banner(&s, GOLD, 3.0);
                    if self.boss_music {
                        let id = self.world.map.music.clone();
                        self.play_music(ctx, &id, 2.0);
                        self.boss_music = false;
                    }
                }
                Event::PortalOpened { pos } => {
                    self.sfx(ctx, "portal_open");
                    let s = self.lang.get("ui.portal").to_string();
                    self.hud.banner(&s, rgb(150, 240, 150), 3.5);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 70.0, 0.8, rgb(180, 255, 180));
                    self.world.vacuum();
                }
                Event::Victory { pos } => {
                    self.sfx(ctx, "victory");
                    self.juice.flash([1.0, 1.0, 1.0, 0.8], 0.8);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 6.0, 120.0, 0.8, GOLD);
                    let root = ctx.root.clone();
                    self.commit_run(&root, true);
                    self.collect_unlocks();
                    ctx.audio.stop_music(0.3);
                    if self.quest.is_some() {
                        self.quest_taken(ctx);
                        continue;
                    }
                    // replay : droit a l'ecran de fin
                    if std::mem::take(&mut self.ending_run) && self.watch.is_none() {
                        let minish = self.world.map.dlc > 0;
                        *(if minish { &mut self.profile.ending_minish } else { &mut self.profile.ending }) = true;
                        self.profile.save(&root);
                        self.credits = None;
                        log::info!("fin du jeu : generique ({:.1} s de jeu reel)", ctx.real_time);
                        self.play_music(ctx, if minish { "mc_credits" } else { "staff_roll" }, 0.0);
                        self.state = State::Credits { t: 0.0, scroll: 0.0, wait: 0.0 };
                        continue;
                    }
                    self.play_music(ctx, "great_victory", 0.0);
                    self.state = if self.pending_unlocks.is_empty() {
                        State::Victory { t: self.victory_t0(), sel: 0 }
                    } else {
                        State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: menus::AfterUnlock::Victory }
                    };
                }
                Event::ChestDropped { pos, big } => {
                    self.sfx(ctx, "chest_drop");
                    if self.world.evolution_ready().is_some() {
                        for k in 0..3 {
                            self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0 + k as f32 * 6.0, 40.0 + k as f32 * 18.0, 0.6 + k as f32 * 0.15, rgb(255, 130, 240));
                        }
                    }
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, if big { 50.0 } else { 30.0 }, 0.5, GOLD);
                }
                Event::Frozen { pos } => {
                    self.juice.anim_ex(self.vis.ice_shatter, pos - Vec2::new(0.0, 8.0), 0.18, 0.0, 1.0, ICE, true);
                    self.sfx(ctx, "frozen");
                }
                Event::ShotParried { pos } => {
                    // tir ennemi detruit en vol : etincelle, petit eclat et "tink"
                    self.juice.anim_ex(self.vis.spark, pos, 0.22, 0.0, 1.0, WHITE, true);
                    self.juice.ring(pos, 2.0, 12.0, 0.22, rgb(255, 240, 180));
                    self.juice.debris(pos, Vec2::ZERO, 5, rgb(255, 230, 160), 80.0, true);
                    self.sfx(ctx, "shot_parry");
                }
                Event::EncounterSpawned { .. } => {
                    self.sfx(ctx, "encounter");
                    let s = self.lang.get("ui.encounter_spawned").to_string();
                    self.hud.banner(&s, CHAMPION, 3.5);
                }
                Event::EncounterFled { pos } => {
                    self.sfx(ctx, "encounter_fled");
                    let s = self.lang.get("ui.encounter_fled").to_string();
                    self.hud.banner(&s, rgb(190, 180, 210), 2.4);
                    self.juice.ring(pos - Vec2::new(0.0, 10.0), 26.0, 2.0, 0.45, CHAMPION);
                }
                // 1.6.1 : la jauge de combo passe un palier ; dans un replay d'avant, elle n'existait pas
                Event::Combo { slot, tier } if slot == self.world.local => {
                    if self.hud.combo.reach(tier) {
                        let me = self.world.player.pos;
                        let foot = me - Vec2::new(0.0, 6.0);
                        if tier > 1 {
                            self.sfx_p(ctx, "combo_full", 1.4, 1.0);
                            self.juice.add_trauma(0.25, 0.5);
                            self.juice.ring(foot, 6.0, 70.0, 0.45, crate::combo::GOLD[1]);
                            self.juice.ring_late(foot, 4.0, 48.0, 0.4, crate::combo::GOLD[1], 0.09);
                            self.juice.debris(foot, Vec2::ZERO, 26, crate::combo::GOLD[1], 150.0, false);
                        } else {
                            self.sfx_p(ctx, "combo_half", 1.6, 1.0);
                            self.juice.ring(foot, 4.0, 34.0, 0.35, crate::combo::GREEN[1]);
                            self.juice.debris(foot, Vec2::ZERO, 8, crate::combo::GREEN[1], 90.0, false);
                        }
                    }
                }
                Event::ComboLost { slot } if slot == self.world.local => self.hud.combo.lose(),
                Event::Combo { .. } | Event::ComboLost { .. } => {}
                Event::EncounterWon { pos } => {
                    self.sfx(ctx, "encounter_won");
                    // menu au pas ou il s'ouvrait a l'enregistrement (replay) ; coop : aussitot (pas de ralenti)
                    let wait = match &self.watch {
                        Some(w) => w.rep.reward_wait,
                        None if self.coop_run() => 0,
                        None => REWARD_TICKS,
                    };
                    self.reward_fx = Some((pos, 0.0, self.world.ticks + wait));
                    self.sfx_p(ctx, "reward_rise", 0.45, 1.0);
                    self.director.request(Moment::Reward);
                    let s = self.lang.get("ui.encounter_won").to_string();
                    self.juice.say(pos - Vec2::new(0.0, 34.0), s, CHAMPION);
                    self.juice.ring(pos - Vec2::new(0.0, 10.0), 4.0, 70.0, 0.55, CHAMPION);
                    self.juice.ring(pos - Vec2::new(0.0, 10.0), 2.0, 40.0, 0.4, WHITE);
                    self.juice.flash([0.9, 0.7, 1.0, 0.25], 0.3);
                    self.juice.add_trauma(0.35, 0.5);
                }
                Event::BombSpawned { .. } => {
                    self.sfx(ctx, "bomb_spawn");
                    let s = self.lang.get("ui.bomb_spawned").to_string();
                    self.hud.banner(&s, rgb(255, 150, 80), 2.2);
                }
                Event::ScreenClear { pos, count } => {
                    self.sfx(ctx, "screen_clear");
                    self.sfx(ctx, "screen_rumble");
                    self.sfx(ctx, "explosion");
                    self.juice.flash([1.0, 0.97, 0.85, 0.85], 0.5);
                    self.juice.hitstop(0.12);
                    self.juice.add_trauma(0.95, 1.0);
                    let c = pos - Vec2::new(0.0, 8.0);
                    for (k, r) in [40.0, 130.0, 260.0, 420.0].iter().enumerate() {
                        self.juice.ring(c, 4.0 + k as f32 * 10.0, *r, 0.45 + k as f32 * 0.12, if k % 2 == 0 { FIRE } else { WHITE });
                    }
                    self.juice.anim_ex(self.vis.explosion, c, 0.36, 0.0, 4.0, WHITE, false);
                    // explosions en cascade sur tout l'ecran
                    let half = self.world.view_half * 0.85;
                    let center = self.world.player.pos;
                    for _ in 0..16 {
                        let q = center + Vec2::new(self.rng.range(-half.x, half.x), self.rng.range(-half.y, half.y));
                        let sc = if self.rng.chance(0.4) { 2.0 } else { 1.0 };
                        self.juice.anim_ex(self.vis.explosion, q, 0.36, 0.0, sc, WHITE, false);
                    }
                    self.juice.debris(c, Vec2::ZERO, 40, FIRE, 220.0, true);
                    self.director.request(Moment::Boss);
                    if count > 0 {
                        let s = self.lang.get("ui.screen_clear").replace("{n}", &count.to_string());
                        self.hud.banner(&s, rgb(255, 150, 80), 3.0);
                    }
                }
                Event::PropBroken { pos, kind } => {
                    let pd = &self.world.map.props[kind as usize];
                    let tint = pd.tint.map(|(r, g, b, a)| [1.0 + (r - 1.0) * a, 1.0 + (g - 1.0) * a, 1.0 + (b - 1.0) * a, 1.0]).unwrap_or(WHITE);
                    let pot = pd.break_fx.contains("pot");
                    if let Some(a) = self.vis.prop_break.get(kind as usize).copied().flatten() {
                        self.juice.anim_ex(a, pos - Vec2::new(0.0, 10.0), 0.44, 0.0, 1.0, tint, false);
                    }
                    let leaf = if pot { [0.9, 0.85, 0.75, 1.0] } else { [0.3 * tint[0], 0.65 * tint[1], 0.25 * tint[2], 1.0] };
                    if self.world.map.cast {
                        for k in 0..5 {
                            self.juice.debris(pos - Vec2::new(0.0, 6.0), Vec2::ZERO, 1, crate::worldrec::rainbow(k as f32 * 0.2 + pos.x * 0.01), 70.0, false);
                        }
                    } else {
                        self.juice.debris(pos - Vec2::new(0.0, 6.0), Vec2::ZERO, 5, leaf, 70.0, false);
                    }
                    self.sfx(ctx, if pot { "pot_break" } else { "bush_break" });
                    self.juice.add_trauma(0.03, 0.2);
                }
                Event::Burst { pos, .. } => {
                    self.sfx(ctx, "somaria_burst");
                    self.juice.ring(pos, 3.0, 34.0, 0.3, FIRE);
                    self.juice.anim_ex(self.vis.explosion, pos, 0.3, 0.0, 1.0, WHITE, false);
                    self.juice.add_trauma(0.06, 0.4);
                }
                Event::ThiefSpawned { .. } => {
                    self.sfx(ctx, "thief_spawn");
                    let s = stages::cast_text(&self.lang, &self.vis.roles, "ui.thief_spawned");
                    self.hud.banner(&s, THIEF, 3.0);
                }
                Event::ThiefFled { pos } => {
                    self.sfx(ctx, "encounter_fled");
                    let s = stages::cast_text(&self.lang, &self.vis.roles, "ui.thief_fled");
                    self.hud.banner(&s, rgb(190, 210, 190), 2.2);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 22.0, 2.0, 0.4, THIEF);
                }
                Event::ThiefLooted { pos, count } => {
                    self.sfx(ctx, "thief_loot");
                    let s = self.lang.get("ui.thief_looted").replace("{n}", &count.to_string());
                    self.juice.say(pos - Vec2::new(0.0, 28.0), s, THIEF);
                    self.juice.flash([0.7, 1.0, 0.8, 0.25], 0.3);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 90.0, 0.5, THIEF);
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 18, rgb(140, 255, 140), 120.0, true);
                    self.juice.add_trauma(0.3, 0.5);
                }
                Event::NpcArrived { kind, pos } => {
                    self.sfx(ctx, "npc_arrive");
                    let (key, col) = match kind {
                        sim::npc::NpcKind::Fortune => ("ui.fortune.arrived", crate::fortune::PURPLE),
                        // le marchand se presente lui-meme quand on le touche : pas d'annonce
                        sim::npc::NpcKind::Merchant => ("", GOLD),
                        sim::npc::NpcKind::Morshu => ("ui.morshu.arrived", npcs::MORSHU),
                        sim::npc::NpcKind::Witch => {
                            // potions tirees a l'arrivee : les memes jusqu'a son depart
                            // 1.4.2 : difficulte de la partie (defi du jour : celle du jour ; replay : la sienne), pas celle du profil
                            let k = self.watch.as_ref().and_then(|w| w.rep.difficulty).unwrap_or(self.rules().difficulty);
                            let d = self.meta.difficulties.get(k).map_or(1.0, |d| d.rupees);
                            self.witch_visits += 1;
                            let mut rng = Rng::new(self.opts.seed ^ 0x7c3e_5a11 ^ self.witch_visits.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                            self.witch_offer = crate::witch::roll(&mut rng, self.world.map.power, d, self.world.time);
                            ("ui.witch.arrived", npcs::WITCH)
                        }
                    };
                    if !key.is_empty() {
                        let s = self.lang.get(key).to_string();
                        self.hud.banner(&s, col, 3.0);
                    }
                    // apparition : eclair violet, anneaux et etincelles
                    self.juice.flash([0.8, 0.5, 1.0, 0.35], 0.4);
                    for (k, r) in [40.0, 80.0].iter().enumerate() {
                        self.juice.ring(pos - Vec2::new(0.0, 12.0), 4.0, *r, 0.5 + k as f32 * 0.2, col);
                    }
                    self.juice.debris(pos - Vec2::new(0.0, 12.0), Vec2::ZERO, 24, col, 110.0, true);
                }
                Event::NpcMet { kind } => self.npc_met = Some(kind),
                Event::NpcLeft { kind, pos } => {
                    self.sfx(ctx, "npc_leave");
                    self.juice.debris(pos - Vec2::new(0.0, 12.0), Vec2::ZERO, 16, rgb(200, 180, 255), 90.0, true);
                    // partie sans achat : la sorciere s'en va
                    if kind == sim::npc::NpcKind::Merchant && !matches!(self.state, State::Swap { .. }) {
                        let s = self.lang.get("ui.merchant.left").to_string();
                        self.hud.banner(&s, GOLD, 2.0);
                    }
                    if kind == sim::npc::NpcKind::Witch && !self.witch_offer.is_empty() {
                        self.witch_offer.clear();
                        let s = self.lang.get("ui.witch.left").to_string();
                        self.hud.banner(&s, npcs::WITCH, 2.0);
                    }
                }
                Event::Star { pos, slot } => {
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 70.0, 0.5, GOLD);
                    if slot == self.world.local {
                        // dix secondes (Morshu) : le long jingle, arrete avec l'etoile
                        ctx.audio.play_jingle(if self.world.map.cast || self.world.player.boost == Some(PickupKind::Star) { "star_long" } else { "star" });
                        if self.world.map.cast {
                            self.hud.rainbow_banner(self.lang.get("ui.pickup_gay_star"), 3.0);
                            for k in 0..6 {
                                let c = crate::worldrec::rainbow(k as f32 / 6.0);
                                self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0 + k as f32 * 4.0, 60.0 + k as f32 * 22.0, 0.45 + k as f32 * 0.08, c);
                                self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 4, c, 130.0, true);
                            }
                        } else {
                            let s = self.lang.get("ui.pickup_star").to_string();
                            self.hud.banner(&s, GOLD, 2.2);
                        }
                        self.juice.flash([1.0, 0.95, 0.6, 0.4], 0.35);
                    }
                }
                // caverne du Mad Batter
                Event::Warped { step } => {
                    // Boss Rush : un autre stage : sol, decor, meteo et musique
                    self.step_vis(ctx);
                    self.start_music(ctx);
                    self.sfx(ctx, "arrive_burst");
                    self.juice.flash([1.0, 1.0, 1.0, 1.0], 0.9);
                    let pos = self.world.player.pos - Vec2::new(0.0, 8.0);
                    for (k, r) in [50.0, 110.0, 190.0].iter().enumerate() {
                        self.juice.ring(pos, 4.0 + k as f32 * 8.0, *r, 0.5 + k as f32 * 0.15, if k == 1 { rgb(140, 200, 255) } else { WHITE });
                    }
                    let rush = &self.world.map.rush;
                    let place = rush.get(step).map_or(String::new(), |s| stages::stage_name(&self.lang, &s.map));
                    self.hud.banner(&format!("{place}  {}/{}", step + 1, rush.len()), rgb(140, 200, 255), 2.8);
                }
                Event::CaveOpened { pos } => {
                    self.sfx(ctx, "cave_open");
                    let hue = crate::cave::tint(self.world.map.den());
                    self.hud.banner(&crate::cave::line(&self.lang, self.world.map.den(), "opened"), hue, 3.0);
                    self.juice.ring(pos, 4.0, 60.0, 0.6, hue);
                    self.juice.debris(pos, Vec2::ZERO, 16, DUST, 110.0, false);
                }
                Event::CaveClosed { pos } => {
                    self.sfx(ctx, "cave_chomp");
                    let s = crate::cave::line(&self.lang, self.world.map.den(), "chomp");
                    self.hud.banner(&s, crate::cave::CHOMP, 3.0);
                    self.juice.anim_ex(self.vis.fx_appear, pos - Vec2::new(0.0, 8.0), 0.29, 0.0, 1.0, WHITE, false);
                    self.juice.ring(pos, 4.0, 50.0, 0.5, crate::cave::CHOMP);
                    self.juice.debris(pos, Vec2::ZERO, 18, DUST, 130.0, false);
                    self.juice.add_trauma(0.3, 0.5);
                }
                Event::CaveStep { step, .. } => {
                    use sim::cave::CaveStep as C;
                    self.hud.banner = None;
                    let s = match step {
                        C::Fall | C::Land => "cave_fall",
                        C::Scare => "cave_scare",
                        C::Light => "cave_light",
                        C::Gift => "cave_gift",
                        C::Rise => "cave_rise",
                        C::Open | C::Room => continue,
                    };
                    self.sfx(ctx, s);
                }
                Event::CaveLanded { pos, radius } => {
                    for s in ["cave_land", "explosion", "screen_rumble"] {
                        self.sfx(ctx, s);
                    }
                    self.land_squash = LAND_SQUASH;
                    // l'onde de choc : quatre anneaux qui se suivent, et le sol qui saute de plus en plus loin
                    for (k, c) in [WHITE, GOLD, crate::cave::tint(self.world.map.den()), rgb(240, 220, 160)].into_iter().enumerate() {
                        self.juice.ring_late(pos, 8.0, radius * (1.0 - 0.12 * k as f32), 0.55, c, k as f32 * 0.07);
                    }
                    self.juice.anim_ex(self.vis.explosion, pos - Vec2::new(0.0, 6.0), 0.4, 0.0, 4.0, WHITE, false);
                    for (ring, n) in [6u32, 10, 14, 18].into_iter().enumerate() {
                        let far = radius * [0.16, 0.36, 0.6, 0.86][ring];
                        for k in 0..n {
                            let p = pos + Vec2::from_angle((k as f32 + 0.5 * (ring % 2) as f32) / n as f32 * TAU) * far;
                            let (a, scale) = if k % 2 == 0 { (self.vis.explosion, 1.6) } else { (self.vis.dust, 1.8) };
                            if self.juice.anim_ex(a, p, 0.36, 0.0, scale, WHITE, false) {
                                self.juice.delay_last(0.05 + ring as f32 * 0.07);
                            }
                        }
                    }
                    self.juice.debris(pos, Vec2::ZERO, 30, DUST, 240.0, false);
                    self.juice.debris(pos - Vec2::new(0.0, 6.0), Vec2::ZERO, 26, GOLD, 300.0, true);
                    self.juice.flash([1.0, 0.95, 0.75, 0.55], 0.35);
                    self.juice.hitstop(0.07);
                    self.juice.add_trauma(0.9, 0.95);
                }
                Event::ChompBlast { pos, radius, gift } => {
                    // vaincu : le bonus de la caverne, comme si on y etait entre
                    if let Some((s, v)) = gift {
                        self.sfx(ctx, "cave_gift");
                        let bonus = crate::meta::stat_fx(&self.lang, s, v);
                        let line = self.lang.get("ui.cave.beaten").replace("{bonus}", &bonus);
                        self.juice.say(pos - Vec2::new(0.0, 34.0), line, GOLD);
                    }
                    self.sfx(ctx, "explosion");
                    self.sfx(ctx, "screen_rumble");
                    for k in 0..7 {
                        let d = if k == 0 { Vec2::ZERO } else { Vec2::from_angle(k as f32 / 6.0 * TAU) * radius * 0.6 };
                        self.juice.anim_ex(self.vis.explosion, pos + d - Vec2::new(0.0, 8.0), 0.4, 0.0, if k == 0 { 4.0 } else { 2.0 }, WHITE, false);
                    }
                    self.juice.ring(pos, 8.0, radius, 0.45, FIRE);
                    self.juice.ring(pos, 4.0, radius * 0.6, 0.35, crate::cave::CHOMP);
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 24, FIRE, 190.0, true);
                    self.juice.flash([1.0, 0.8, 0.5, 0.25], 0.3);
                    self.juice.add_trauma(0.6, 0.8);
                }
                // Hyu : arrivee, objet laisse, depart, etoile
                Event::HyuSpawned { .. } => {
                    self.sfx(ctx, "hyu_spawn");
                    let key = if self.world.hyu_left().is_some() { "ui.hyu.arrived" } else { "ui.hyu.arrived_rush" };
                    let s = stages::cast_text(&self.lang, &self.vis.roles, key);
                    self.hud.banner(&s, HYU, 3.0);
                }
                Event::HyuGift { pos } => {
                    self.sfx(ctx, "hyu_gift");
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 30.0, 0.35, HYU);
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 10, HYU, 90.0, true);
                }
                Event::HyuLeft { pos } => {
                    self.sfx(ctx, "encounter_fled");
                    let s = stages::cast_text(&self.lang, &self.vis.roles, "ui.hyu.left");
                    self.hud.banner(&s, HYU, 2.2);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 22.0, 2.0, 0.4, HYU);
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 14, HYU, 80.0, true);
                }
                Event::HyuDefeated { pos, red } => {
                    self.sfx(ctx, "hyu_down");
                    let s = self.lang.get("ui.hyu.down").replace("{n}", &crate::scores::fmt_score(red as u64));
                    self.juice.say(pos - Vec2::new(0.0, 28.0), s, rgb(255, 150, 150));
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 90.0, 0.5, HYU);
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 22, HYU, 150.0, true);
                    self.juice.flash([1.0, 0.9, 0.5, 0.25], 0.3);
                    self.juice.add_trauma(0.3, 0.5);
                }
                // 1.5.2 : mini-boss de passage
                Event::GuestSpawned { pos } => {
                    let who = self.world.guest_def.who;
                    let color = crate::guests::color(who, ctx.real_time as f32);
                    self.sfx(ctx, if who == Who::Kammy { "kammy_spawn" } else { "guest_rise" });
                    let s = self.guest_text("ui.guest.arrived");
                    self.hud.banner(&s, color, 3.4);
                    self.juice.flash([color[0] * 0.5, color[1] * 0.3, color[2] * 0.7, 0.35], 0.6);
                    if who != Who::Kammy {
                        self.juice.ring(pos, 4.0, if who == Who::Guardian { 90.0 } else { 46.0 }, 0.6, color);
                    }
                    if let Some(def) = self.audio_cfg.music_def(&self.world.guest_def.music) {
                        let root = ctx.root.clone();
                        ctx.audio.play_over(&self.world.guest_def.music, &def, &root, crate::kammy::FADE);
                    }
                }
                Event::GuestStrike { act, .. } => {
                    self.sfx(
                        ctx,
                        match act {
                            Act::Lunge => "guest_lunge",
                            Act::Spin => "guest_spin",
                            Act::Fire => "guest_fire",
                            Act::Thrust | Act::Gale => "guest_thrust",
                            Act::Drill => "guest_drill",
                            _ => "guest_slash",
                        },
                    );
                    if matches!(act, Act::Spin | Act::Drill) {
                        self.juice.add_trauma(0.2, 0.4);
                    }
                }
                Event::BeamFired { pos, dir } => {
                    self.sfx(ctx, "guest_beam");
                    self.juice.add_trauma(0.35, 0.5);
                    self.juice.debris(pos - Vec2::new(0.0, sim::guardian::EYE) + dir * 14.0, dir, 12, rgb(120, 215, 255), 190.0, true);
                }
                Event::BlazeBurst { pos } => {
                    self.sfx(ctx, "guest_burst");
                    self.juice.add_trauma(0.25, 0.45);
                    self.juice.ring(pos, 6.0, sim::duel::BLAST + 6.0, 0.35, crate::guests::color(Who::Zelda, 0.0));
                }
                Event::KammyCast { pos } => {
                    self.sfx(ctx, "kammy_cast");
                    self.juice.ring(pos - Vec2::new(0.0, 24.0), 4.0, 26.0, 0.25, crate::kammy::COLOR);
                }
                Event::HexOpened { pos, radius } => {
                    self.sfx(ctx, "kammy_hex");
                    self.juice.ring(pos, 4.0, radius + 6.0, 0.3, crate::kammy::COLOR);
                    for (k, c) in crate::kammy::MAGIC.into_iter().enumerate() {
                        self.juice.debris(pos, Vec2::from_angle(k as f32 * TAU / 4.0), 3, c, 70.0, true);
                    }
                }
                Event::GuestTurned { pos } => {
                    let who = self.world.guest_def.who;
                    let color = crate::guests::color(who, ctx.real_time as f32);
                    self.sfx(ctx, if who == Who::Kammy { "kammy_fall" } else { "guest_turn" });
                    self.sfx(ctx, "boss_hit");
                    self.juice.hitstop(0.12);
                    self.juice.add_trauma(0.45, 0.6);
                    self.juice.flash([1.0, 0.85, 1.0, 0.45], 0.3);
                    self.juice.ring(pos - Vec2::new(0.0, 24.0), 4.0, 70.0, 0.4, WHITE);
                    // Kammy : au sol au bout de sa chute
                    self.juice.ring_late(pos, 4.0, 44.0, 0.35, color, sim::kammy::DROP);
                }
                Event::BossDazed { pos, .. } => {
                    // a la moitie de sa vie, il reste sonne : c'est le moment de frapper
                    self.sfx(ctx, "guest_turn");
                    self.sfx(ctx, "boss_hit");
                    self.juice.hitstop(0.12);
                    self.juice.add_trauma(0.5, 0.7);
                    self.juice.flash([1.0, 0.95, 0.6, 0.4], 0.3);
                    self.juice.ring(pos - Vec2::new(0.0, 12.0), 4.0, 80.0, 0.45, GOLD);
                    self.juice.debris(pos - Vec2::new(0.0, 12.0), Vec2::ZERO, 20, GOLD, 170.0, true);
                }
                Event::GuestLeft { .. } => {
                    let who = self.world.guest_def.who;
                    self.sfx(ctx, if who == Who::Kammy { "encounter_fled" } else { "guest_sink" });
                    let s = self.guest_text("ui.guest.left");
                    self.hud.banner(&s, crate::guests::color(who, ctx.real_time as f32), 2.2);
                    ctx.audio.stop_over(crate::kammy::FADE);
                }
                Event::GuestDefeated { pos, refund } => {
                    let who = self.world.guest_def.who;
                    let color = crate::guests::color(who, ctx.real_time as f32);
                    self.sfx(ctx, "boss_die");
                    ctx.audio.stop_over(crate::kammy::FADE);
                    if refund > 0 {
                        let back = self.lang.get("ui.guest.refund").replace("{n}", &crate::scores::fmt_score(refund as u64));
                        self.juice.say(pos - Vec2::new(0.0, 30.0), back, rgb(120, 240, 130));
                    }
                    let points = crate::profile::guest_points(&self.world.map_id, true).unwrap_or(0);
                    self.juice.say(pos - Vec2::new(0.0, 44.0), self.lang.get("ui.guest.down").replace("{p}", &crate::scores::fmt_score(points)), GOLD);
                    // plus qu'un champion, moins qu'un boss : arret sur image, ralenti, explosions en chaine, derniere onde
                    self.juice.hitstop(0.14);
                    self.director.request(Moment::Guest);
                    self.juice.flash([1.0, 1.0, 1.0, 0.35], 0.3);
                    let wide = if who == Who::Guardian { 1.6 } else { 1.0 };
                    let heart = pos - Vec2::new(0.0, 14.0 * wide);
                    for (k, r) in [46.0, 90.0].into_iter().enumerate() {
                        self.juice.ring(heart, 4.0 + k as f32 * 8.0, r * wide, 0.5 + k as f32 * 0.15, if k == 0 { WHITE } else { color });
                    }
                    for k in 0..6 {
                        let late = k as f32 * 0.07;
                        let d = Vec2::from_angle(k as f32 * 2.4 + 0.6) * if k == 0 { 0.0 } else { 20.0 * wide };
                        self.juice.anim_ex(self.vis.explosion, heart + d, 0.4, 0.0, 1.0, if k % 2 == 0 { WHITE } else { color }, false);
                        self.juice.delay_last(late);
                        self.juice.ring_late(heart + d, 2.0, 26.0 * wide, 0.3, color, late);
                    }
                    for (k, r) in [150.0, 210.0].into_iter().enumerate() {
                        self.juice.ring_late(heart, 10.0, r * wide, 0.6, if k == 0 { WHITE } else { color }, 0.45 + k as f32 * 0.1);
                    }
                    self.sfx(ctx, "guest_burst");
                    self.sfx(ctx, "screen_rumble");
                    let shards = match who {
                        Who::Kammy => crate::kammy::MAGIC,
                        Who::GayLink => [0.0, 0.25, 0.5, 0.75].map(crate::worldrec::rainbow),
                        _ => [color, WHITE, crate::guests::veil(who, 0.0).1[1], color],
                    };
                    for c in shards {
                        self.juice.debris(heart, Vec2::ZERO, 14, c, 210.0 * wide, true);
                    }
                    self.juice.add_trauma(0.7, 0.85);
                }
                Event::Stung { pos, slot, .. } => {
                    if slot == self.world.local {
                        self.sfx(ctx, "kammy_sting");
                        self.juice.flash([0.7, 0.1, 0.7, 0.16], 0.18);
                        self.hud.heart_shake = 0.6;
                    }
                    self.juice.debris(pos - Vec2::new(0.0, 6.0), Vec2::ZERO, 5, crate::kammy::COLOR, 80.0, true);
                }
                Event::Blocked { pos } => {
                    self.sfx(ctx, "blocked");
                    let c = crate::powers::SHIELD;
                    self.juice.ring(pos - Vec2::new(0.0, 9.0), 14.0, 34.0, 0.25, c);
                    self.juice.debris(pos - Vec2::new(0.0, 9.0), Vec2::ZERO, 8, c, 130.0, true);
                    self.juice.add_trauma(0.12, 0.3);
                }
                Event::Missed { pos, .. } => {
                    let s = self.lang.get("ui.missed").to_string();
                    // au-dessus des barres de temps des objets (`powers::draw`)
                    self.juice.word(pos - Vec2::new(0.0, 50.0), s, crate::spores::DIZZY[0]);
                }
                Event::HammerBlow { pos } => {
                    self.sfx(ctx, "hammer");
                    self.sfx(ctx, "screen_rumble");
                    let s = self.lang.get("ui.pickup_hammer").to_string();
                    self.hud.banner(&s, GOLD, 2.2);
                    // le maillet, enorme, s'abat devant le heros (`powers::draw_hammer`) ; l'onde traverse tout l'ecran
                    let side = if self.world.player.facing.x < 0.0 { -1.0 } else { 1.0 };
                    self.hammer_fx = Some((pos + Vec2::new(62.0 * side, 6.0), side, 0.0));
                    for (k, r) in [380.0, 260.0, 140.0].iter().enumerate() {
                        self.juice.ring(pos, 6.0, *r, 0.5 - k as f32 * 0.08, rgb(240, 220, 160));
                    }
                    for k in 0..24 {
                        let p = pos + Vec2::from_angle(k as f32 / 24.0 * TAU) * if k % 2 == 0 { 150.0 } else { 75.0 };
                        self.juice.anim_zone(self.vis.dust, p, pos, 0.35, false);
                    }
                    self.juice.debris(pos, Vec2::ZERO, 20, DUST, 180.0, false);
                    self.juice.flash([1.0, 0.95, 0.7, 0.4], 0.3);
                    self.juice.add_trauma(0.7, 0.8);
                }
                Event::Medallion { pos } => {
                    self.sfx(ctx, "ice_rod");
                    let s = self.lang.get("ui.pickup_medallion").to_string();
                    self.hud.banner(&s, ICE, 2.2);
                    self.juice.flash([0.7, 0.85, 1.0, 0.5], 0.45);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 8.0, 380.0, 0.6, ICE);
                    self.juice.add_trauma(0.35, 0.6);
                }
            }
        }
        // un gros impact (explosion, seisme...) qui touche beaucoup d'ennemis : ralenti tres court
        if self.tick_area_hits >= 18 && self.director.request(Moment::Impact) {
            self.juice.flash([1.0, 1.0, 0.9, 0.12], 0.12);
        }
        self.events = evs;
    }

    /// Grosse vague vaincue : effets (toujours) et ralenti (si le directeur l'accorde).
    pub(super) fn mass_kill(&mut self, ctx: &mut Ctx) {
        if self.mass_fx_cd > 0.0 {
            return;
        }
        self.mass_fx_cd = 2.5;
        let pos = self.world.player.pos - Vec2::new(0.0, 8.0);
        let slowed = self.director.request(Moment::MassKill);
        self.sfx(ctx, "mass_kill");
        self.juice.ring(pos, 10.0, 200.0, 0.5, with_alpha(GOLD, 0.8));
        self.juice.add_trauma(0.2, 0.5);
        if slowed {
            self.juice.flash([1.0, 1.0, 0.85, 0.16], 0.25);
            self.juice.ring(pos, 4.0, 120.0, 0.4, WHITE);
        }
    }
}

/// Vibration de la manette pour un evenement : (force de 0 a 1, secondes). `local` : place du joueur de cet ecran,
/// `me` : ou il est (un choc lointain ne se sent pas).
fn shake_of(e: &Event, local: u8, me: Vec2) -> Option<(f32, f32)> {
    let near = |pos: Vec2, r: f32| pos.distance_squared(me) < r * r;
    match *e {
        Event::PlayerHurt { slot, .. } if slot == local => Some((0.55, 0.18)),
        Event::Stung { slot, .. } if slot == local => Some((0.3, 0.12)),
        Event::PlayerDied { slot, .. } if slot == local => Some((1.0, 0.5)),
        Event::BossSpawned { .. } => Some((0.5, 0.35)),
        Event::BossDied { .. } => Some((1.0, 0.6)),
        Event::ScreenClear { .. } => Some((0.9, 0.4)),
        // caverne du Mad Batter : la chute, la peur, l'envol, et le heros qui s'ecrase au sol
        Event::CaveStep { step, .. } => match step {
            sim::cave::CaveStep::Fall => Some((0.35, 0.3)),
            sim::cave::CaveStep::Scare => Some((0.4, 0.4)),
            sim::cave::CaveStep::Rise => Some((0.3, 1.0)),
            _ => None,
        },
        Event::CaveLanded { .. } => Some((1.0, 0.8)),
        Event::CaveClosed { .. } => Some((0.35, 0.3)),
        Event::ChompBlast { .. } => Some((0.8, 0.4)),
        // objets et moments du joueur
        Event::HammerBlow { .. } => Some((1.0, 0.5)),
        Event::Medallion { .. } => Some((0.5, 0.35)),
        Event::Star { slot, .. } if slot == local => Some((0.5, 0.3)),
        Event::Revived { slot, .. } if slot == local => Some((0.6, 0.4)),
        Event::Combo { slot, tier: 2 } if slot == local => Some((0.35, 0.15)),
        Event::Blocked { pos } if near(pos, 16.0) => Some((0.3, 0.12)),
        Event::Warped { .. } => Some((0.6, 0.4)),
        Event::Victory { .. } => Some((0.4, 0.4)),
        // boss, mini-boss, champions
        Event::BossSlam { pos, .. } if near(pos, 260.0) => Some((0.5, 0.25)),
        Event::Burrow { pos, down: false, .. } if near(pos, 260.0) => Some((0.4, 0.25)),
        Event::BossSplit { .. } | Event::BossTurned { .. } | Event::BossDazed { .. } | Event::GuestTurned { .. } => Some((0.6, 0.3)),
        Event::GuestSpawned { .. } => Some((0.4, 0.3)),
        Event::BeamFired { pos, .. } if near(pos, 260.0) => Some((0.4, 0.25)),
        Event::GuestDefeated { .. } => Some((0.9, 0.5)),
        Event::EncounterWon { .. } | Event::HyuDefeated { .. } => Some((0.5, 0.3)),
        Event::ShotBlast { pos, radius } if near(pos, radius + 50.0) => Some((0.3, 0.12)),
        _ => None,
    }
}

/// La meme chose pour un son de scene, au volume `gain` ; un son discret (fusee au loin) ne fait rien vibrer.
fn scene_shake(event: &str, gain: f32) -> Option<(f32, f32)> {
    let (power, secs) = match event {
        "boss_die" | "screen_clear" => (1.0, 0.6),
        "evo_merge" | "hammer" => (0.9, 0.5),
        "roll_thunder" | "quake" | "bombos" | "storm_thunder" => (0.8, 0.45),
        "explosion" | "bomb" => (0.6, 0.2),
        "land" | "ether" | "roll_fanfare" | "offering_reward" => (0.5, 0.3),
        "roll_rumble" => (0.4, 0.6),
        "roll_charge" | "arrive_burst" => (0.4, 0.3),
        _ => return None,
    };
    (gain >= 0.5).then_some((power * gain, secs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavy_moments_shake_the_pad() {
        let me = Vec2::new(100.0, 100.0);
        let far = me + Vec2::new(900.0, 0.0);
        let shake = |e: Event| shake_of(&e, 0, me);
        // l'ecrasement au sort de la caverne : le plus fort et le plus long
        let land = shake(Event::CaveLanded { pos: me, radius: 200.0 }).unwrap();
        assert!(land.0 >= 1.0 && land.1 > shake(Event::BossDied { pos: me, kind: 0, last: true }).unwrap().1);
        // un choc lointain, ou la chute d'un allie, ne se sent pas
        assert!(shake(Event::BossSlam { pos: me, radius: 60.0 }).is_some() && shake(Event::BossSlam { pos: far, radius: 60.0 }).is_none());
        assert!(shake(Event::PlayerDied { pos: far, slot: 1 }).is_none());
        assert!(scene_shake("explosion", 0.9).is_some() && scene_shake("explosion", 0.3).is_none());
    }

    /// Un son renomme ne doit pas couper sa vibration sans qu'on le voie.
    #[test]
    fn scene_sounds_exist() {
        let src = include_str!("events.rs");
        let body = &src[src.find("fn scene_shake").unwrap()..src.find("mod tests").unwrap()];
        let cfg = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/audio.ron")).unwrap();
        let names: Vec<&str> = body.split('"').skip(1).step_by(2).collect();
        assert!(names.len() > 12);
        assert!(names.iter().all(|n| cfg.contains(&format!("\"{n}\""))), "{names:?}");
    }
}
