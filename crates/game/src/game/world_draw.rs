//! Dessin du monde : decor, ennemis, armes, zones et effets.
use super::*;

/// 1.5.1 : combien un grand decor pose en `at` cache ce qui se trouve derriere lui : 0 rien, 1 en plein derriere.
/// Progressif sur quelques pixels : pas de clignotement quand la foule passe.
fn cover(at: Vec2, size: Vec2, behind: &[Vec2]) -> f32 {
    if size.y <= 20.0 {
        return 0.0;
    }
    let mut k = 0.0f32;
    for q in behind {
        let up = at.y - q.y;
        let side = size.x * 0.45 + 4.0 - (q.x - at.x).abs();
        k = k.max((up - 2.0).min(size.y - 6.0 - up).min(side));
        if k >= 5.0 {
            return 1.0;
        }
    }
    k / 5.0
}

/// Dessin et couleur d'un objet rare du decor (`PickupKind::is_special`), au sol et sur sa fleche.
pub(super) fn special_look(vis: &Vis, k: PickupKind) -> (engine::assets::AnimId, [f32; 3]) {
    let (i, col) = match k {
        PickupKind::Magnet => (0, [0.55, 1.0, 0.45]),
        PickupKind::Fairy => (1, [1.0, 0.55, 0.9]),
        PickupKind::Star => (3, [1.0, 0.85, 0.3]),
        PickupKind::Hammer => (4, [1.0, 0.7, 0.3]),
        PickupKind::Arrows => (5, [1.0, 0.95, 0.6]),
        PickupKind::Shield => (6, [1.0, 0.45, 0.35]),
        PickupKind::Puff => (7, [crate::spores::COLOR[0], crate::spores::COLOR[1], crate::spores::COLOR[2]]),
        _ => (2, [0.5, 0.85, 1.0]),
    };
    (vis.specials[i], col)
}

impl Game {
    /// Meteo, teinte de la carte et porte de sortie (apres le monde, avant l'interface).
    pub(super) fn draw_stage_fx(&self, ctx: &Ctx, alpha: f32, list: &mut DrawList, cam: Vec2) {
        let w = &self.world;
        let white = self.vis.white;
        if let Some(at) = w.portal {
            weather::draw_portal(list, ctx, &self.weather_vis, &white, at, w.portal_t, ctx.real_time as f32);
        }
        let pp = w.player.prev.lerp(w.player.pos, alpha) - Vec2::new(0.0, 8.0);
        let ui = self.to_ui(pp, cam, ctx.view);
        if self.guest_veil > 0.0 {
            // un decor deja sombre n'a pas besoin de tout le voile
            let dark = w.map.tint.map_or(0.0, |t| t.3) + match w.map.weather {
                sim::defs::Weather::Dark => 0.55,
                sim::defs::Weather::Rain | sim::defs::Weather::Fog => 0.25,
                _ => 0.0,
            };
            let at = w.guest_seen(alpha).map(|p| self.to_ui(p - Vec2::new(0.0, 18.0), cam, ctx.view));
            crate::kammy::draw_veil(list, &white, crate::guests::veil(w.guest_def.who, ctx.real_time as f32), ctx.view, at, self.guest_veil, dark, crate::settings::reduced(ctx.perf), ctx.real_time as f32);
        }
        weather::draw(list, ctx, &self.weather_vis, &white, w.map.weather, w.map.tint, cam, ui, w.time, crate::settings::reduced(ctx.perf));
        self.draw_drink(ctx, list, ui);
    }

    /// Coup d'epee : lame et trainee ; `cv` : visuels du heros, `hand` : sa main.
    pub(super) fn draw_swing(&self, list: &mut DrawList, atlas: &engine::assets::Atlas, cv: &crate::visuals::CharVis, sw: &sim::world::Swing, hand: Vec2, alpha: f32) {
        let white = self.vis.white;
        let master = self.content.weapons[sw.weapon as usize].evolved;
        let t_r = (sw.t - DT * (1.0 - alpha)).max(0.0);
        let blade = atlas.frame(if master { cv.weapon_master } else { cv.weapon }, 0.0);
        let glow = if master { [0.6, 0.85, 1.0] } else { [1.0, 1.0, 0.9] };
        list.set(Space::World, Blend::Add);
        // croissant de lumiere le long de l'arc deja parcouru
        let a0 = sw.angle_at(0.0);
        let a1 = sw.angle_at(t_r);
        let steps = 18;
        for s in 0..=steps {
            let u = s as f32 / steps as f32;
            let a = a0 + (a1 - a0) * u;
            let fade = u * u;
            for (rr, sz, al) in [(sw.radius * 0.95, 2.0, 0.55), (sw.radius * 0.75, 1.0, 0.35)] {
                let q = hand + Vec2::from_angle(a) * rr;
                list.rect(&white, q.round(), Vec2::splat(sz), [glow[0], glow[1], glow[2], al * fade]);
            }
        }
        for k in 1..=4 {
            let a = sw.angle_at((t_r - k as f32 * 0.014).max(0.0));
            let prm = Params::default().rot(a).color([0.8, 0.9, 1.0, 0.5 - k as f32 * 0.1]);
            list.frame(blade, hand + Vec2::from_angle(a) * 4.0, &prm);
        }
        list.set(Space::World, Blend::Alpha);
        let a = sw.angle_at(t_r);
        let len_scale = sw.radius / 30.0;
        let prm = Params::default().rot(a).scale(Vec2::new(len_scale.max(1.0), 1.0));
        list.frame(blade, hand + Vec2::from_angle(a) * 4.0, &prm);
    }

    /// Objets en orbite autour d'un joueur (Canne de Byrna, fees) : ceux du haut de l'orbite sont au second plan (`under` :
    /// dessines sous les personnages), les autres par-dessus.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_orbit(&self, list: &mut DrawList, atlas: &engine::assets::Atlas, wt: f32, alpha: f32, ws: &sim::upgrades::WeaponSlot, (pp, size): (Vec2, f32), under: bool) {
        let def = &self.content.weapons[ws.id as usize];
        if def.kind != WeaponKind::Orbit || ws.active <= 0.0 {
            return;
        }
        let Some(anim) = self.vis.weapons[ws.id as usize].sprite else { return };
        let phase = ws.phase - ws.stats.speed * DT * (1.0 - alpha);
        let a = (ws.active / 0.3).min(1.0);
        let center = pp - Vec2::new(0.0, 6.0);
        list.set(Space::World, Blend::Alpha);
        for (k, q) in ws.orbit_points(center, phase).into_iter().enumerate() {
            if (q.y < center.y) != under {
                continue;
            }
            let f = atlas.frame(anim, wt + k as f32 * 0.13);
            list.frame(f, q, &Params::default().scale(Vec2::splat(sim::upgrades::ORB_SCALE * size * (1.0 + ws.boost.area))).color([1.0, 1.0, 1.0, a]));
        }
    }

    /// Boomerang lance devant : arc de points autour du corps, vers la direction du prochain lancer (largeur
    /// de l'eventail), qui s'allume en jaune pendant la recharge ; tout jaune quand il est pret. Discret.
    pub(super) fn draw_throw_hint(&self, list: &mut DrawList, white: &assetkit::meta::Frame, w: &World, pp: Vec2) {
        let p = &w.player;
        let Some(ws) = w.weapons.iter().find(|ws| self.content.weapons[ws.id as usize].forward) else { return };
        if !p.alive {
            return;
        }
        let def = &self.content.weapons[ws.id as usize];
        // meme direction que la simulation (`fire_boomerangs`)
        let ahead = if p.vel.length_squared() > 1.0 { p.vel.normalize() } else { p.facing };
        let own = ws.stats.amount.saturating_sub(p.stats.amount).max(1);
        let span = (def.arc * (own - 1) as f32).max(36.0).to_radians();
        let ready = 1.0 - (ws.cd / ws.stats.cooldown.max(0.01)).clamp(0.0, 1.0);
        let (a0, n) = (ahead.y.atan2(ahead.x), 7);
        let lit = (ready * n as f32).floor() as usize;
        let full = ready >= 1.0;
        // centre au milieu du corps : vers le bas, les points tombent entre les pieds et la barre de vie
        let center = pp - Vec2::new(0.0, 11.0);
        let at = |a: f32, r: f32| center + Vec2::new(a.cos() * r, a.sin() * r * 13.0 / 14.0);
        // recharge en jaune (or du jeu), reste en bleu pale
        let (gold, pale) = ([0.98, 0.84, 0.25], [0.8, 0.92, 1.0]);
        let dot = |list: &mut DrawList, q: Vec2, [r, g, b]: [f32; 3], al: f32| list.rect(white, q.round(), Vec2::ONE, [r, g, b, al]);
        for k in 0..n {
            let a = a0 + (k as f32 / (n - 1) as f32 - 0.5) * span;
            let (c, al) = if full { (gold, 1.0) } else if k < lit { (gold, 0.85) } else { (pale, 0.28) };
            dot(list, at(a, 14.0), c, al);
        }
        // petite pointe au centre, tournee vers l'exterieur : la direction se lit d'un coup d'oeil
        let (c, al) = if full { (gold, 1.0) } else { (pale, 0.5) };
        dot(list, at(a0, 18.0), c, al);
        dot(list, at(a0 - 0.2, 16.5), c, al);
        dot(list, at(a0 + 0.2, 16.5), c, al);
    }

    /// Nuage autour d'un joueur (arme Aura) : poudre magique, fanal, jarre.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_aura(&self, list: &mut DrawList, atlas: &engine::assets::Atlas, white: &assetkit::meta::Frame, rt: f32, ws: &sim::upgrades::WeaponSlot, pp: Vec2, under: bool) {
        let def = &self.content.weapons[ws.id as usize];
        // moitie arriere du nuage (haut de l'ellipse) sous les personnages, moitie avant par-dessus
        if def.kind != WeaponKind::Aura {
            return;
        }
        let shown = |a: f32| (a.sin() < 0.0) == under;
        let Some(anim) = self.vis.weapons[ws.id as usize].sprite else { return };
        let r = ws.stats.area;
        let n = ((r * 0.7) as usize).clamp(12, 48);
        // fanal, jarre : moitie moins de grains (gros sprites de flamme) ; mode performances : encore moitie moins
        let n = if def.tint.is_some() { n / 2 } else { n };
        let n = if crate::settings::reduced(self.settings.perf) { n / 2 } else { n };
        let tint = match def.tint {
            Some(t) => [t.0, t.1, t.2],
            None if def.evolved => [1.0, 0.7, 1.0],
            None => [1.0, 1.0, 1.0],
        };
        list.set(Space::World, Blend::Add);
        // bord du nuage : anneau pointille qui tourne lentement (portee lisible)
        let ring = ((r * 0.45) as usize).clamp(20, 72);
        let edge = match def.tint {
            Some(t) => [t.0, t.1, t.2],
            None if def.evolved => [1.0, 0.45, 0.25],
            None => [0.75, 0.6, 1.0],
        };
        for s in 0..ring {
            let a = s as f32 / ring as f32 * TAU + rt * 0.4;
            if !shown(a) {
                continue;
            }
            // le disque des degats (sim : fire_aura) est au sol, aux pieds ; le nuage, a hauteur des corps
            let q = pp - Vec2::new(0.0, 4.0) + Vec2::new(a.cos(), a.sin()) * r;
            let al = 0.45 + 0.25 * (rt * 2.0 + s as f32 * 0.7).sin();
            list.rect(white, q.round(), Vec2::splat(2.0), [edge[0], edge[1], edge[2], al]);
        }
        for k in 0..n {
            let kf = k as f32;
            // fanal, jarre (teinte propre) : grains sur le pourtour, pour ne pas cacher le joueur
            let ring_only = def.tint.is_some();
            let rr = if ring_only { r * (0.4 + 0.6 * (kf * 0.618).fract()) } else { r * (0.3 + 0.7 * (kf * 0.618).fract()) };
            let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
            let a = kf * 2.399 + rt * (0.7 + 0.5 * (kf * 0.37).fract()) * dir;
            if !shown(a) {
                continue;
            }
            let q = pp - Vec2::new(0.0, 4.0) + Vec2::new(a.cos(), a.sin()) * rr;
            let f = atlas.frame(anim, rt + kf * 0.17);
            let al = 0.7 + 0.3 * (rt * 3.0 + kf).sin().abs();
            // un grain sur trois en x2 : le nuage se lit mieux dans la foule
            let sc = if k % 3 == 0 && !ring_only { 2.0 } else { 1.0 };
            list.frame(f, q.round(), &Params { scale: Vec2::splat(sc), ..Params::default() }.color([tint[0], tint[1], tint[2], al]));
        }
        list.set(Space::World, Blend::Alpha);
    }

    /// Cocotte : suit chaque joueur qui la possede, a quelques pas derriere lui (decor seulement, aucun effet
    /// sur la partie ; ses bonus sont ceux de l'objet).
    pub(super) fn update_cucco(&mut self, dt: f32) {
        let w = &self.world;
        let id = w.content.passive_ids.iter().position(|p| p == "cucco");
        let heroes = std::iter::once((&w.player, &w.passives[..])).chain(w.others.iter().map(|h| (&h.player, &h.passives[..])));
        let want: Vec<Option<Vec2>> =
            heroes.map(|(p, ps)| (p.alive && id.is_some_and(|id| ps.iter().any(|s| s.id as usize == id))).then_some(p.pos)).collect();
        self.cucco.resize(want.len(), None);
        for (c, target) in self.cucco.iter_mut().zip(want) {
            let Some(pp) = target else {
                *c = None;
                continue;
            };
            let k = c.get_or_insert(Cucco { pos: pp + Vec2::new(-14.0, 2.0), flip: false, moving: false, flying: false, t: 0.0 });
            let d = pp + Vec2::new(0.0, 2.0) - k.pos;
            let len = d.length();
            if len > 220.0 {
                // teleportation, nouvelle carte : elle reapparait a cote
                k.pos = pp + Vec2::new(-14.0, 2.0);
                continue;
            }
            k.moving = len > 18.0;
            k.flying = len > 56.0 || (k.flying && len > 24.0);
            if k.moving {
                let sp = 50.0 + (len - 18.0) * 3.0;
                k.pos += d / len * (sp * dt).min(len - 18.0);
                k.flip = d.x < 0.0;
                k.t += dt;
            }
        }
    }

    pub(super) fn draw_world(&mut self, ctx: &Ctx, alpha: f32, list: &mut DrawList, cam: Vec2) {
        let atlas = &ctx.atlas;
        let w = &self.world;
        let half = ctx.view * 0.5;
        let lo = cam - half - Vec2::splat(48.0);
        let hi = cam + half + Vec2::splat(64.0);
        let in_view = |p: Vec2| p.x >= lo.x && p.y >= lo.y && p.x <= hi.x && p.y <= hi.y;
        let wt = w.time - DT * (1.0 - alpha);
        let rt = ctx.real_time as f32;

        // sol
        list.set(Space::World, Blend::Alpha);
        let tiles = &self.vis.ground;
        if !tiles.is_empty() {
            let t0 = ((cam - half) / 16.0).floor();
            let t1 = ((cam + half) / 16.0).ceil();
            for ty in t0.y as i32..t1.y as i32 {
                for tx in t0.x as i32..t1.x as i32 {
                    let f = &tiles[stages::ground_index(tx, ty, tiles.len())];
                    list.frame(f, Vec2::new(tx as f32 * 16.0, ty as f32 * 16.0), &Params::default());
                }
            }
        }

        // zones au sol : flammes, annonces des colonnes de feu
        let white = self.vis.white;
        #[cfg(feature = "banc")]
        self.draw_bench_under(list, &white, w.player.pos);
        for z in &w.zones {
            if !in_view(z.pos) {
                continue;
            }
            if !z.fired {
                // cercle d'annonce qui se resserre
                let u = (z.age / z.delay.max(0.01)).clamp(0.0, 1.0);
                let r = z.radius * (1.4 - 0.4 * u);
                let segs = 16;
                for k in 0..segs {
                    let a = k as f32 / segs as f32 * TAU + rt * 2.0;
                    let p = z.pos + Vec2::from_angle(a) * r;
                    list.rect(&white, p.round(), Vec2::splat(2.0), [1.0, 0.5, 0.2, 0.4 + 0.5 * u]);
                }
                continue;
            }
            let left = z.delay + z.life - z.age;
            // facon retro : la flamme clignote avant de s'eteindre
            if left >= 0.35 && expiring(left, 1.0) {
                continue;
            }
            let fade = (left / 0.35).clamp(0.0, 1.0);
            let sc = (z.radius / 12.0).clamp(1.0, 2.0).round();
            let anim = if left < 0.35 { self.vis.flame_fade } else { self.vis.flame };
            let t = if left < 0.35 { 0.35 - left } else { wt + z.pos.x * 0.01 };
            let f = atlas.frame(anim, t);
            let prm = Params::default().color([1.0, 1.0, 1.0, 0.6 + 0.4 * fade]);
            list.frame(f, z.pos + Vec2::new(0.0, 2.0), &prm.scale(Vec2::splat(sc)));
            // la brulure couvre 0,8 x le rayon (sim : update_zones) : petites flammes autour pour en montrer le bord
            let burn = z.radius * 0.8;
            if burn > 10.0 && !crate::settings::reduced(self.settings.perf) {
                let a0 = z.pos.x * 0.37;
                for k in 0..4 {
                    let q = z.pos + Vec2::from_angle(a0 + k as f32 * TAU / 4.0) * burn * 0.65 + Vec2::new(0.0, 2.0);
                    list.frame(atlas.frame(anim, t + k as f32 * 0.13), q.round(), &prm);
                }
            }
        }

        crate::spores::draw(list, &white, &w.spores, (lo, hi), rt, crate::settings::reduced(self.settings.perf));
        // 1.5.2 : cercles de magie de Kammy
        let zone = self.content.rules.kammy.zone;
        for x in w.hexes.iter().filter(|x| in_view(x.pos)) {
            crate::kammy::draw_hex(list, &white, x, zone.0, zone.1, rt);
        }
        // coups annonces des autres mini-boss, feux de Shadow Zelda
        for b in &w.blazes {
            crate::guests::draw_blaze_mark(list, &white, b, rt);
        }
        if let (Some(k), Some(i)) = (w.guest, w.horde.uid.iter().position(|&u| w.guest.is_some_and(|k| k.uid == u))) {
            let h = &w.horde;
            crate::guests::draw_warning(list, &white, &k, h.prev[i].lerp(h.pos[i], alpha), h.state[i], h.timer[i], rt);
        }

        // ombres
        let shadow = atlas.frame(self.vis.shadow, 0.0);
        let sh = Params::default().color([1.0, 1.0, 1.0, 0.55]);
        let h = &w.horde;
        for i in 0..h.len() {
            let p = h.prev[i].lerp(h.pos[i], alpha);
            // 1.6.0 : il va se teleporter : sa place d'arrivee se voit au sol, et la poussiere vole deja autour de lui
            if let Some((at, u)) = w.landing(i) {
                let r = h.radius[i];
                crate::bossvis::landing(list, atlas, self.vis.dust, at, r, u, rt);
                crate::bossvis::puffs(list, atlas, self.vis.dust, p, r * 1.35, rt, crate::bossvis::MAGIC);
            }
            if !in_view(p) {
                continue;
            }
            if h.z[i] < 0.0 {
                continue;
            }
            let big = self.vis.shadow_size[h.kind[i] as usize];
            let es = self.vis.enemy_scale[h.kind[i] as usize];
            let prm = if big >= 2 { sh.scale(Vec2::new(2.0, 1.0) * es) } else { sh.scale(Vec2::splat(es)) };
            list.frame(shadow, p, &prm);
        }
        let pp = w.player.prev.lerp(w.player.pos, alpha);
        // caverne du Mad Batter : le heros tombe dans l'entree, ou retombe du ciel
        let fall = w.cave.as_ref().filter(|_| w.in_cave());
        let own = self.content.characters.get(&self.opts.character).is_some_and(|d| d.own_shadow);
        let aloft = w.player.jump > 0.0 || fall.is_some() || matches!(self.state, State::Arrival { .. });
        if fall.is_none_or(|c| c.step == sim::cave::CaveStep::Land) && (!own || aloft) {
            list.frame(shadow, pp, &sh);
        }
        for p in &w.projectiles {
            if p.kind == ProjKind::Lob && p.z > 0.5 {
                let gp = p.prev.lerp(p.pos, alpha) + Vec2::new(0.0, 4.0);
                list.frame(shadow, gp, &sh.scale(Vec2::new(0.75, 1.0)));
            }
            if p.kind == ProjKind::Bird {
                list.frame(shadow, p.prev.lerp(p.pos, alpha) + Vec2::new(0.0, 6.0), &sh.scale(Vec2::new(0.75, 1.0)));
            }
        }
        for s in &w.shots {
            if s.lob {
                list.frame(shadow, s.prev.lerp(s.pos, alpha), &sh.scale(Vec2::new(0.75, 1.0)));
            }
        }

        // objets au sol
        // 1.5.1 : tout ce qu'un grand decor peut cacher (ennemis, coffres, objets, PNJ, joueurs) : il devient transparent
        self.behind.clear();
        let pk = &w.pickups;
        for i in 0..pk.len() {
            let p = pk.prev[i].lerp(pk.pos[i], alpha);
            if !in_view(p) {
                continue;
            }
            self.behind.push(p);
            let k = pk.kind[i];
            let (anim, t) = match k {
                PickupKind::Heart => (self.vis.heart_small, 0.0),
                PickupKind::Chest | PickupKind::BigChest => (self.vis.chest_look(k == PickupKind::BigChest, self.world.map.dlc > 0)[0], 0.0),
                PickupKind::Fairy if pk.value[i] > 0 => (self.vis.fairy_small, wt),
                k if k.is_special() => (special_look(&self.vis, k).0, wt),
                k => (self.vis.rupees[k as usize], wt + i as f32 * 0.37),
            };
            if pk.z[i] > 0.5 {
                list.frame(shadow, p, &sh.scale(Vec2::new(0.5, 1.0)));
            }
            let f = atlas.frame(anim, t);
            let mut pos = p - Vec2::new(0.0, pk.z[i].round());
            if k.is_special() {
                // objet rare (1.1.0 : plus gros, a sa couleur) : halo au sol, onde, colonne de lumiere,
                // etincelles qui montent ; il flotte et brille. Filet : vert, fee : rose, medaillon : glace, etoile : or.
                let col = if pk.value[i] > 0 { [0.45, 0.75, 1.0] } else { special_look(&self.vis, k).1 };
                let ground = pos;
                pos.y -= (4.0 + 2.0 * (rt * 4.0 + i as f32).sin()).round();
                let pulse = 0.5 + 0.5 * (rt * 5.0 + i as f32).sin();
                // petite fee du Grand Envol (un coeur) : plus petite que la fee du decor ; 1.5.3 : ni onde ni colonne de lumiere,
                // et elle a d'autres couleurs et un coeur au bout de sa baguette, pour ne pas la prendre pour celle qui rend toute la vie
                let small = pk.value[i] > 0;
                let sc = if small { 1.0 } else { 1.5 };
                // la fee (sprite de l'Anneau de fees) est centree, les autres objets sont poses par le bas
                if k == PickupKind::Fairy {
                    pos.y -= (f.h as f32 * 0.5 * sc).round();
                }
                list.set(Space::World, Blend::Add);
                // halo ovale au sol, trois couches
                for (r, a) in [(16.0, 0.22), (11.0, 0.3), (6.0, 0.4)] {
                    let r = r * sc / 1.5 * (0.9 + 0.1 * pulse);
                    let n = (r * 0.5).ceil() as i32;
                    for dy in -n..=n {
                        let hw = (r * (1.0 - (dy as f32 / (r * 0.5)).powi(2)).max(0.0).sqrt()).round();
                        if hw > 0.0 {
                            list.rect(&white, Vec2::new((ground.x - hw).round(), ground.y.round() + dy as f32), Vec2::new(hw * 2.0, 1.0), [col[0], col[1], col[2], a]);
                        }
                    }
                }
                // onde qui s'elargit toutes les 1,2 s
                let wave = ((rt + i as f32 * 0.3) / 1.2).fract();
                let wr = 6.0 + 16.0 * wave;
                for j in 0..if small { 0 } else { 28 } {
                    let ang = j as f32 * TAU / 28.0;
                    let q = ground + Vec2::new(ang.cos() * wr, ang.sin() * wr * 0.45);
                    list.rect(&white, q.round(), Vec2::splat(2.0), [col[0], col[1], col[2], 0.9 * (1.0 - wave)]);
                }
                // colonne de lumiere au-dessus de l'objet
                // la colonne part du haut du dessin au milieu de l'objet (fee centree ; fleche de glace : 4 px vides)
                let top = match k {
                    PickupKind::Fairy => pos.y - f.h as f32 * sc * 0.5,
                    PickupKind::Medallion => pos.y - (f.h as f32 - 4.0) * sc,
                    _ => pos.y - f.h as f32 * sc,
                };
                for s in 0..if small { 0 } else { 10 } {
                    let y = top - s as f32 * 4.0;
                    list.rect(&white, Vec2::new((pos.x - 3.0).round(), y.round()), Vec2::new(6.0, 4.0), [col[0], col[1], col[2], (0.4 - s as f32 * 0.035) * (0.6 + 0.4 * pulse)]);
                }
                list.set(Space::World, Blend::Alpha);
                let base = Params::default().scale(Vec2::splat(sc));
                list.frame(f, pos, &base);
                list.set(Space::World, Blend::Add);
                list.frame(f, pos, &base.color([col[0], col[1], col[2], 0.25 + 0.35 * pulse]));
                if small {
                    // juste au bout de sa baguette (point 0, 7 du dessin de 16 x 16, le meme aux deux battements d'ailes)
                    list.set(Space::World, Blend::Alpha);
                    let h = atlas.frame(self.vis.heart_small, 0.0);
                    let at = pos.round() + Vec2::new(-15.0 + h.px as f32, -7.0 + h.py as f32);
                    list.frame(h, at, &Params::default());
                    list.set(Space::World, Blend::Add);
                }
                // etincelles : montent en tournant et s'eteignent
                for s in 0..5 {
                    let life = (rt * 0.8 + s as f32 / 5.0 + i as f32 * 0.13).fract();
                    let a = s as f32 * TAU / 5.0 + rt * 2.0;
                    let q = ground + Vec2::new(a.cos() * 12.0 * sc / 1.5, -life * 30.0 + a.sin() * 3.0);
                    list.rect(&white, q.round(), Vec2::splat(if life < 0.5 { 2.0 } else { 1.0 }), [1.0, 1.0, 0.85, 0.9 * (1.0 - life)]);
                }
                list.set(Space::World, Blend::Alpha);
                continue;
            }
            list.frame(f, pos, &Params::default());
            if k.is_chest() {
                // le coffre scintille pour attirer l'oeil
                let glow = 0.25 + 0.25 * (rt * 5.0).sin();
                list.set(Space::World, Blend::Add);
                list.frame(f, pos, &Params::default().color([1.0, 0.85, 0.3, glow]));
                list.set(Space::World, Blend::Alpha);
            }
        }

        if let Some(c) = &w.cave {
            crate::cave::draw_hole(list, ctx, &self.vis, c, w.cave_left());
        }
        self.draw_npcs(ctx, list, lo, hi);

        // personnages tries par profondeur (y)
        self.sort.clear();
        // 1.6.0 : boss et ce qui l'accompagne (mains de Mazaal, petit Gyorg, pinces de Vaati)
        // boss au dessin clair (DLC, arbre Mojo) : frappes sans arret, ils restent lisibles
        let pale = w.map.den() != sim::defs::Den::Batter;
        let large = |k: usize| self.content.enemies[k].boss || (w.map.dlc > 0 && self.content.enemies[k].radius >= 14.0);
        for i in 0..h.len() {
            let p = h.prev[i].lerp(h.pos[i], alpha);
            // 1.6.0 : un grand boss depasse de loin ses pieds (cou de Gleerok, anneaux du Moldworm) : toujours dessine
            if !in_view(p) && !large(h.kind[i] as usize) {
                continue;
            }
            self.sort.push((((p.y + 65536.0) * 16.0) as u32, i as u32));
            if h.z[i] >= 0.0 {
                self.behind.push(p);
            }
        }
        self.behind.push(pp);
        self.behind.extend(w.npcs.iter().map(|n| n.pos));
        self.sort.push((((pp.y + 65536.0) * 16.0) as u32, u32::MAX));
        // coop : allies (indices juste sous u32::MAX)
        for (k, h) in w.others.iter().enumerate() {
            let at = h.player.prev.lerp(h.player.pos, alpha);
            self.behind.push(at);
            let y = at.y;
            self.sort.push((((y + 65536.0) * 16.0) as u32, u32::MAX - 1 - k as u32));
        }
        // decor (les grands elements depassent : marge plus large en haut)
        self.prop_buf.clear();
        {
            let buf = &mut self.prop_buf;
            let broken = &w.broken;
            sim::props::for_each(&w.map.props, w.prop_seed, lo - Vec2::new(32.0, 0.0), hi + Vec2::new(32.0, 96.0), |p| {
                let cell = ((p.pos.x / sim::props::CELL).floor() as i32, (p.pos.y / sim::props::CELL).floor() as i32);
                if broken.is_empty() || !broken.contains(&cell) {
                    buf.push(p);
                }
            });
        }
        for (k, p) in self.prop_buf.iter().enumerate() {
            self.sort.push((((p.pos.y + 65536.0) * 16.0) as u32, PROP_BIT | k as u32));
        }
        self.sort.sort_unstable_by_key(|e| e.0);

        // images remanentes du dash (sous les personnages)
        self.juice.draw_under(list, atlas, &white);
        // cocotte : trottine derriere le joueur, vole quand elle est distancee
        for c in self.cucco.iter().flatten() {
            list.frame(shadow, c.pos, &sh.scale(Vec2::new(0.6, 1.0)));
            let anim = self.vis.cucco[c.flying as usize];
            let lift = if c.flying { 6.0 } else { 0.0 };
            let f = atlas.frame(anim, if c.moving { c.t } else { 0.0 });
            list.frame(f, c.pos - Vec2::new(0.0, lift), &Params::default().flip(c.flip));
        }
        // sorts de zone : moitie arriere sous les personnages, autour de chaque joueur (allies compris)
        for (weapons, pl) in std::iter::once((&w.weapons[..], &w.player)).chain(w.others.iter().map(|h| (&h.weapons[..], &h.player))) {
            let at = pl.prev.lerp(pl.pos, alpha);
            for ws in weapons {
                self.draw_aura(list, atlas, &white, rt, ws, at, true);
                self.draw_orbit(list, atlas, wt, alpha, ws, (at, pl.stats.area), true);
            }
        }
        list.set(Space::World, Blend::Alpha);
        self.draw_throw_hint(list, &white, w, pp);
        let player = &w.player;
        let (panim, pflip) = self.vis.player.pick(player.face, player.moving);
        let pframe = *atlas.frame(panim, if player.moving { player.walk_t } else { 0.0 });
        // 1.6.0 : ce que couvrent les boss (centre au sol, demi-largeur, hauteur) : un heros derriere eux se redessine par-dessus, en transparence
        let mut veils: Vec<(Vec2, f32, f32)> = Vec::new();
        let mut hero = None;
        for &(_, id) in &self.sort {
            if id < u32::MAX && id >= u32::MAX - crate::coop::MAX as u32 {
                self.draw_ally(list, atlas, (u32::MAX - 1 - id) as usize, alpha);
                continue;
            }
            if id != u32::MAX && id & PROP_BIT != 0 {
                let p = &self.prop_buf[(id & !PROP_BIT) as usize];
                // feuillages arc-en-ciel de la Pyramide de WTF ? : les couleurs defilent
                let f = atlas.frame(self.vis.props[p.kind as usize], if w.map.cast { rt } else { 0.0 });
                let mut prm = Params::default();
                if let Some((r, g, b, a)) = w.map.props[p.kind as usize].tint {
                    prm = prm.flash([r, g, b], a);
                }
                // cache quelque chose : on le voit a travers
                let hides = cover(p.pos, Vec2::new(f.w as f32, f.h as f32), &self.behind);
                if hides > 0.0 {
                    prm = prm.color([1.0, 1.0, 1.0, 1.0 - 0.5 * hides]);
                }
                list.frame(f, p.pos, &prm);
                continue;
            }
            if let (u32::MAX, Some(c)) = (id, fall) {
                if let Some((at, sc, rot, lift)) = crate::cave::hero_fx(c, pp) {
                    list.frame(&pframe, at - Vec2::new(0.0, lift.round()), &Params { rot, ..Params::default().scale(sc).flip(pflip) });
                }
                continue;
            }
            if id == u32::MAX {
                // Link : clignote pendant l'invulnerabilite apres un coup
                let blink = player.hurt_t < self.content.rules.hurt_iframes && ((player.hurt_t * 24.0) as i32) % 2 == 1;
                // 1.3.0 : arrivee : invisible, puis descend dans un eclat blanc
                let (fa, lift, glow) = if let State::Arrival { t } = self.state { crate::arrival::player_fx(t) } else if matches!(self.state, State::QuestTaken { .. }) { (0.0, 0.0, 0.0) } else { (1.0, 0.0, 0.0) };
                if (!blink || !player.alive) && fa > 0.0 {
                    let mut prm = Params::default().flip(pflip);
                    if glow > 0.0 {
                        prm = prm.flash([1.0, 1.0, 1.0], glow).color([1.0, 1.0, 1.0, fa]);
                    }
                    if player.hurt_t < 0.12 {
                        prm = prm.flash([1.0, 1.0, 1.0], 1.0);
                    } else if player.star > 0.0 {
                        // etoile : clignote aux couleurs de l'arc-en-ciel, plus lentement a la fin
                        const RAINBOW: [[f32; 3]; 6] =
                            [[1.0, 0.2, 0.2], [1.0, 0.6, 0.1], [1.0, 1.0, 0.2], [0.2, 1.0, 0.3], [0.2, 0.6, 1.0], [0.8, 0.3, 1.0]];
                        let hz = if player.star < 1.5 { 7.0 } else { 15.0 };
                        prm = prm.flash(RAINBOW[(rt * hz) as usize % RAINBOW.len()], 0.6);
                    } else if player.rapid > 0.0 {
                        prm = prm.flash([1.0, 0.85, 0.35], 0.18 + 0.14 * (rt * 14.0).sin());
                    }
                    if !player.alive {
                        prm = prm.color([1.0, 0.75, 0.75, 1.0]);
                    }
                    // Plume de Roc : le sprite monte et redescend, l'ombre reste au sol
                    let jump_h = if player.jump > 0.0 && player.jump_dur > 0.0 {
                        ((1.0 - player.jump / player.jump_dur) * std::f32::consts::PI).sin() * 20.0
                    } else {
                        0.0
                    };
                    // atterrissage apres la caverne : ecrase, puis il se redresse
                    if self.land_squash > 0.0 {
                        let u = self.land_squash / LAND_SQUASH;
                        prm.scale *= Vec2::new(1.0 + 0.45 * u, 1.0 - 0.4 * u);
                    }
                    let at = pp - Vec2::new(0.0, jump_h.round() + lift);
                    // 1.5.0 : l'aura arrive avec le heros, et s'eteint avec lui
                    let gay_star = w.map.cast && player.star > 0.0;
                    let aura = if gay_star { crate::aura::find("rainbow") } else { crate::custom::aura(&self.profile, &self.opts.character) }.filter(|_| player.alive && fa >= 1.0);
                    let halo = |list: &mut DrawList, front| {
                        if let Some(a) = aura {
                            let dash = player.dashing().then_some(player.dash_dir);
                            crate::aura::draw_hero(list, Space::World, &white, &pframe, at, pflip, a, rt, dash, 1.0, front);
                        }
                    };
                    halo(list, false);
                    crate::powers::draw(list, atlas, &self.vis, (player, w.star_time()), at, rt, false);
                    list.frame(&pframe, at, &prm);
                    hero = Some((at, prm));
                    crate::powers::draw(list, atlas, &self.vis, (player, w.star_time()), at, rt, true);
                    halo(list, true);
                }
                continue;
            }
            let i = id as usize;
            let mut p = h.prev[i].lerp(h.pos[i], alpha);
            let k = h.kind[i] as usize;
            // 1.4.1 : boss enfoui : seul le sable qu'il souleve en filant sous terre se voit
            if h.z[i] < 0.0 {
                let dust = &self.vis.dust;
                // 1.5.2 : arrete, il va jaillir : le sable gicle en anneau a la place exacte ou il sort
                if h.state[i] == ST_ACT && h.timer[i] <= 0.25 {
                    let r = h.radius[i] * 2.0;
                    for j in 0..20 {
                        let q = p + Vec2::from_angle(j as f32 * TAU / 20.0 + rt * 4.0) * r;
                        list.rect(&white, q.round(), Vec2::splat(2.0), if (rt * 16.0) as i32 % 2 == 0 { rgb(255, 235, 170) } else { rgb(200, 150, 80) });
                    }
                }
                // 1.6.0 : une bosse de terre large comme lui, on ne le perd jamais de vue
                let r = h.radius[i] * 1.5;
                for row in 0..9 {
                    let y = (row as f32 - 4.0) / 4.5;
                    let half = (r * (1.0 - y * y).sqrt() + (rt * 14.0 + row as f32 * 2.1).sin() * 2.0).round();
                    let at = p + Vec2::new(-half, (y * r * 0.5).round());
                    list.rect(&white, at.round(), Vec2::new(half * 2.0, (r * 0.12).ceil() + 1.0), [0.16, 0.09, 0.04, 0.5]);
                }
                for j in 0..12 {
                    let u = (rt * 2.2 + j as f32 * 0.37).fract();
                    let q = p + Vec2::from_angle(j as f32 * TAU / 12.0) * Vec2::new(r, r * 0.55) - Vec2::new(0.0, u * 9.0);
                    list.frame(atlas.frame(*dust, u * 0.5), q.round(), &Params::default().scale(Vec2::splat(2.0)).color([0.95, 0.85, 0.6, 1.0 - u * 0.6]));
                }
                for j in 0..4 {
                    let u = (rt * 3.0 + j as f32 * 0.25).fract();
                    let q = p + Vec2::new(((j as f32 * 2.4 + rt * 7.0).sin() * 9.0).round(), (j as f32 - 1.5) * 3.0);
                    list.frame(atlas.frame(*dust, u * 0.5), q, &Params::default().scale(Vec2::splat(1.5)).color([0.95, 0.85, 0.6, 1.0 - u * 0.6]));
                }
                continue;
            }
            // Chain Chomp : sa chaine le suit (avant le tremblement de l'annonce)
            let leash = (self.vis.chained && Some(k as u16) == w.chomp_kind).then(|| self.leash.pull(p, h.born[i], self.vis.enemy_scale[k]).to_vec());
            let feet = p;
            let windup = h.state[i] == ST_WINDUP;
            let (anim, flip) = self.vis.enemies[k].pick(h.face[i], h.z[i], windup || w.wide_open(i));
            // renverse, sonne, coeur decouvert
            let def = &self.content.enemies[k];
            let dizzy = def.boss && (h.state[i] == sim::horde::ST_REST || (h.stun[i] > 0.0 && def.daze > 0.0 && w.dazed.contains(&h.uid[i])));
            let (anim, flip) = self.vis.rest[k].filter(|_| dizzy).map_or((anim, flip), |a| (a, false));
            // 1.4.1 : boss separe (Blind sans sa tete)
            let anim = if w.has_split(i) { self.vis.split[k].unwrap_or(anim) } else { anim };
            let phase = (h.seed[i] & 1023) as f32 * 0.001;
            // 1.5.0 : le coup d'epee pendant la charge (chevaliers) ; joue une fois depuis son debut
            let strike = self.vis.strike[k].filter(|_| h.state[i] == ST_ACT && !h.held(i));
            let anim = strike.map_or(anim, |s| s[match h.face[i] {
                FACE_DOWN => 0,
                FACE_UP => 2,
                _ => 1,
            }]);
            // Pyramid of WTF? : un personnage jouable a la place du monstre
            let role = if self.vis.cast.is_empty() || self.content.enemies[k].boss || w.is_visitor(k as u16) || w.is_champion(i) {
                None
            } else {
                self.vis.cast_of(h.seed[i], self.content.enemies[k].shoots())
            };
            let (anim, flip, strike) = match role {
                Some(c) => {
                    let (a, f) = c.pick(h.face[i], true);
                    (a, f, None)
                }
                None => (anim, flip, strike),
            };
            // fige pendant le gel et l'etourdissement
            let t = match (&self.content.enemies[k].behavior, strike) {
                (Behavior::Charger { time, .. }, Some(_)) => time - h.timer[i],
                _ if h.held(i) && !dizzy => phase,
                _ => wt + phase,
            };
            let f = atlas.frame(anim, t);
            let es = self.vis.enemy_scale[k];
            if large(k) || w.is_visitor(k as u16) {
                // boss montes en morceaux (anneaux, queue, bras) : ils debordent de leur image
                let more = if self.vis.bosses.iter().any(|b| b.kind == k) || self.vis.arm.is_some_and(|a| a.0 == k) || self.vis.trinexx.as_ref().is_some_and(|x| x.0 == k) { 90.0 } else { 0.0 };
                veils.push((p, f.w as f32 * es * 0.5 + more, f.h as f32 * es + h.z[i] + more));
            }
            let mut prm = Params::default().flip(flip);
            let fade = ((w.ticks.saturating_sub(h.born[i])) as f32 / ENEMY_FADE).min(1.0);
            if fade < 1.0 {
                prm = prm.color([1.0, 1.0, 1.0, fade]);
            }
            let hurt = h.hurt[i];
            if windup {
                // annonce d'attaque : tremble et clignote
                p.x += ((rt * 50.0 + phase * 10.0).sin()).round();
                if (rt * 12.0).fract() < 0.5 {
                    // Kammy, deja cernee de clair, disparaitrait dans le blanc
                    // 1.6.0 : un boss qui va se teleporter vire au violet ; ceux du DLC palissent moins, leur dessin reste lisible
                    prm = if Some(h.kind[i]) == w.guest_kind {
                        prm.flash([1.0, 0.6, 0.95], 0.3)
                    } else if w.landing(i).is_some() {
                        prm.flash([0.8, 0.4, 1.0], 0.45)
                    } else {
                        prm.flash([1.0, 1.0, 1.0], if pale && large(k) { 0.35 } else { 0.55 })
                    };
                }
            }
            if self.content.enemies[h.kind[i] as usize].boss && h.cc_lock[i] > 0.0 && !h.held(i) {
                // 1.4.1 : boss immunise au controle : un reflet argente passe sur lui chaque seconde
                let u = (rt * 1.1 + phase).fract();
                if u < 0.3 {
                    prm = prm.flash([0.85, 0.93, 1.0], 0.6 * (u / 0.3 * std::f32::consts::PI).sin());
                }
            }
            if h.freeze[i] > 0.0 {
                prm = prm.flash([0.55, 0.8, 1.0], 0.55);
            } else if h.burn[i] > 0.0 && (rt * 10.0 + phase * 7.0).fract() < 0.4 {
                prm = prm.flash([1.0, 0.5, 0.15], 0.35);
            } else if h.spore[i].0 > 0.0 {
                prm = prm.flash([crate::spores::COLOR[0], crate::spores::COLOR[1], crate::spores::COLOR[2]], 0.35);
            }
            if hurt < 0.1 {
                // mini-boss et boss au dessin clair, frappes sans arret : eclair leger, leur dessin reste lisible
                let most = if Some(h.kind[i]) == w.guest_kind || (pale && large(k)) { 0.45 } else { 1.0 };
                prm = prm.flash([1.0, 1.0, 1.0], most * (1.0 - hurt / 0.1 * 0.5));
            }
            if hurt < 0.15 {
                let u = 1.0 - hurt / 0.15;
                prm.scale = Vec2::new(prm.scale.x * (1.0 + 0.25 * u), 1.0 - 0.2 * u);
            }
            prm.scale *= es;
            if let Some(ky) = w.guest_of(i) {
                // 1.6.0 : leur dessin choisit lui-meme son sens ; deja retourne ici, il l'etait deux fois et ne regardait que d'un cote
                prm.scale.x = prm.scale.x.abs();
                if ky.who == sim::guest::Who::Kammy {
                    crate::kammy::draw(list, atlas, &white, &self.vis.kammy, &ky, (self.kammy_gaze.face, h.state[i], h.timer[i]), p, h.z[i], rt, prm);
                } else {
                    let m = crate::guests::Moment { face: h.face[i], state: h.state[i], timer: h.timer[i], moving: h.vel[i].length_squared() > 1.0 };
                    crate::guests::draw(list, atlas, &white, &self.vis.guests, &ky, &m, p, rt, prm);
                }
                continue;
            }
            let pos = p - Vec2::new(0.0, h.z[i].round());
            // rencontres (Bob-omb, Pikit voleur) : grand anneau au sol, colonne de lumiere, halo et contour
            let special = if Some(k as u16) == w.bomb_kind {
                Some([1.0, 0.45, 0.15])
            } else if Some(k as u16) == w.thief_kind {
                Some([THIEF[0], THIEF[1], THIEF[2]])
            } else if Some(k as u16) == w.chomp_kind {
                Some([crate::cave::CHOMP[0], crate::cave::CHOMP[1], crate::cave::CHOMP[2]])
            } else if Some(k as u16) == w.hyu_kind {
                Some([HYU[0], HYU[1], HYU[2]])
            } else {
                None
            };
            if let Some(l) = &leash {
                crate::cave::draw_leash(list, atlas.frame(self.vis.chain_link, 0.0), l, (feet, h.face[i]), false, es, &prm);
            }
            if let Some(c) = special {
                let beat = 0.5 + 0.5 * (rt * 5.0 + phase).sin();
                let r = (9.0 + 2.0 * beat) * es;
                list.set(Space::World, Blend::Add);
                for s in 0..28 {
                    let a = s as f32 / 28.0 * TAU + rt;
                    let q = p + Vec2::new(a.cos() * r, a.sin() * r * 0.45);
                    list.rect(&white, q.round(), Vec2::splat(2.0), [c[0], c[1], c[2], 0.55 + 0.4 * beat]);
                }
                let col_h = 26.0 * es;
                for s in 0..6 {
                    let wd = (6.0 - s as f32) * es;
                    list.rect(&white, (p - Vec2::new(wd * 0.5, col_h)).round(), Vec2::new(wd, col_h), [c[0], c[1], c[2], 0.035 + 0.03 * beat]);
                }
                let halo = Params { scale: prm.scale * 1.3, ..prm }.flash(c, 1.0).color([1.0, 1.0, 1.0, 0.2 + 0.25 * beat]);
                list.frame(f, pos + Vec2::new(0.0, 2.0), &halo);
                list.set(Space::World, Blend::Alpha);
                let edge = Params { flash: [c[0], c[1], c[2], 1.0], ..prm };
                for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                    list.frame(f, pos + d * es, &edge);
                }
            }
            if Some(k as u16) == w.bomb_kind {
                list.set(Space::World, Blend::Add);
                // etincelles qui tournent
                for s in 0..4 {
                    let a = rt * 5.0 + s as f32 * TAU / 4.0;
                    let q = pos - Vec2::new(0.0, 12.0) + Vec2::new(a.cos() * 12.0, a.sin() * 6.0);
                    list.rect(&white, q.round(), Vec2::splat(2.0), [1.0, 0.9, 0.4, 0.9]);
                }
                list.set(Space::World, Blend::Alpha);
                // clignote en rouge comme une bombe sur le point d'exploser
                if (rt * 1.7 + phase).fract() < 0.12 {
                    if let Some(red) = self.vis.bomb_red {
                        list.frame(atlas.frame(red, 0.0), pos, &prm);
                        continue;
                    }
                }
            }
            if Some(k as u16) == w.hyu_kind {
                // etincelles de sa lanterne, qu'il seme derriere lui
                let back = if h.face[i] == FACE_LEFT { 1.0 } else { -1.0 };
                for s in 0..4 {
                    let u = (rt * 1.1 + s as f32 * 0.25).fract();
                    let q = p + Vec2::new(back * (6.0 + 22.0 * u), -5.0 - 8.0 * ((s as f32 * 1.9 + (rt * 1.1).floor()).sin().abs()) + 4.0 * u);
                    list.frame(atlas.frame(self.vis.hyu_spark, u * 0.33), q.round(), &Params::default().scale(Vec2::splat(es)));
                }
            }
            let champion = w.is_champion(i);
            if champion {
                // champion errant : anneau violet au sol et halo
                let beat = 0.5 + 0.5 * (rt * 4.0).sin();
                let r = 15.0 + 2.0 * beat;
                for s in 0..20 {
                    let a = s as f32 / 20.0 * TAU - rt * 1.5;
                    let q = p + Vec2::new(a.cos() * r, a.sin() * r * 0.45);
                    list.rect(&white, q.round(), Vec2::splat(2.0), with_alpha(CHAMPION, 0.45 + 0.4 * beat));
                }
                list.set(Space::World, Blend::Add);
                let halo = Params { scale: prm.scale * 1.25, ..prm }.flash([0.75, 0.35, 1.0], 1.0).color([1.0, 1.0, 1.0, 0.18 + 0.2 * beat]);
                list.frame(f, pos + Vec2::new(0.0, 2.0), &halo);
                list.set(Space::World, Blend::Alpha);
            }
            if h.elite[i] {
                // contour dore (violet pour un champion) : silhouette decalee d'un pixel dans les 4 directions
                let gold = Params { flash: if champion { [0.85, 0.5, 1.0, 1.0] } else { [1.0, 0.82, 0.25, 1.0] }, ..prm };
                for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                    list.frame(f, pos + d * es, &gold);
                }
            }
            if let Some((tk, tx)) = &self.vis.trinexx {
                if *tk == k {
                    let prm = Params { scale: Vec2::splat(es), ..prm.flip(false) };
                    crate::trinexx::draw(tx, &mut self.trinexx, list, atlas, &self.content.enemies[k], h.step[i], h.state[i], pos, pp, rt, &prm);
                    continue;
                }
            }
            if let Some(bv) = self.vis.bosses.iter().find(|b| b.kind == k) {
                crate::bossvis::draw(bv, &mut self.boss_parts, list, atlas, f, i, p, h.z[i].round(), h.state[i], pp, rt, &prm, w.has_split(i));
                if dizzy {
                    // sonne a mi-vie : on le voit de loin
                    crate::guests::daze(list, &white, pos - Vec2::new(0.0, f.h as f32 * es * 0.5 + 18.0), 26.0, 2.0, rt);
                }
                continue;
            }
            if let (Some((_, big, small)), Some((o, rank))) = (self.vis.arm.filter(|a| a.0 == k), w.owner(i)) {
                let body = h.prev[o].lerp(h.pos[o], alpha);
                let side = if rank == 0 { -1.0 } else { 1.0 };
                crate::bossvis::arm(list, atlas, (big, small), body + Vec2::new(side * 38.0, -58.0), pos - Vec2::new(0.0, 58.0), side, rt, &prm.flip(false));
            }
            list.frame(f, pos, &prm);
            if let (Some(r), Some(a)) = (w.shocking(i), self.vis.shock[k]) {
                crate::bossvis::shock(list, atlas, &white, a, p, r, rt);
            }
            if let Some(r) = w.inhaling(i) {
                crate::bossvis::inhale(list, &white, pos - Vec2::new(0.0, f.h as f32 * es * 0.4), r, rt);
            }
            if dizzy {
                crate::guests::daze(list, &white, pos - Vec2::new(0.0, f.h as f32 * es + 6.0), 26.0, 2.0, rt);
            }
            if let Some(l) = &leash {
                crate::cave::draw_leash(list, atlas.frame(self.vis.chain_link, 0.0), l, (feet, h.face[i]), true, es, &prm);
            }
            if champion {
                // marque au-dessus de la tete : petit losange qui flotte
                let top = pos - Vec2::new(0.0, f.h as f32 * es + 6.0 + 2.0 * (rt * 3.0).sin());
                for (dy, wd) in [(-3.0, 1.0), (-2.0, 3.0), (-1.0, 5.0), (0.0, 3.0), (1.0, 1.0)] {
                    list.rect(&white, (top + Vec2::new(-wd * 0.5, dy)).round(), Vec2::new(wd, 1.0), CHAMPION);
                }
            }
            if !dizzy && (h.stun[i] > 0.0 || h.spore[i].0 > 0.0) {
                // petites etoiles qui tournent au-dessus de la tete (spores : plus lentes, violette et verte)
                let (speed, cols) = if h.stun[i] > 0.0 { (8.0, [[1.0, 1.0, 0.5, 1.0]; 2]) } else { (4.0, crate::spores::DIZZY) };
                let top = pos - Vec2::new(0.0, f.h as f32 * es + 2.0);
                for (s, col) in cols.into_iter().enumerate() {
                    let a = rt * speed + s as f32 * std::f32::consts::PI;
                    let q = top + Vec2::new(a.cos() * 5.0, a.sin() * 1.5);
                    list.rect(&white, q.round(), Vec2::ONE, col);
                }
            }
        }

        let hidden = |at: Vec2| veils.iter().any(|&(b, half, tall)| b.y >= at.y && b.y - tall < at.y && (b.x - at.x).abs() < half + 6.0);
        if let Some((at, prm)) = hero.filter(|_| hidden(pp)) {
            list.frame(&pframe, at, &prm.color([1.0, 1.0, 1.0, VEILED * prm.color[3]]));
        }
        for h in w.others.iter().filter(|h| h.player.alive) {
            let (p, at) = (&h.player, h.player.prev.lerp(h.player.pos, alpha));
            if let Some(cv) = self.others_vis.get(p.slot as usize).filter(|_| hidden(at)) {
                let (anim, flip) = cv.pick(p.face, p.moving);
                list.frame(atlas.frame(anim, if p.moving { p.walk_t } else { 0.0 }), at, &Params::default().flip(flip).color([1.0, 1.0, 1.0, VEILED]));
            }
        }

        // epee : lame + trainee
        if let Some(sw) = player.swing {
            self.draw_swing(list, atlas, &self.vis.player, &sw, pp - Vec2::new(0.0, 9.0), alpha);
        }

        // chaines du grappin (sous la tete), depuis la main de chaque joueur (allies compris)
        let hands: Vec<Vec2> = std::iter::once(pp).chain(w.others.iter().map(|h| h.player.prev.lerp(h.player.pos, alpha))).map(|q| q - Vec2::new(0.0, 8.0)).collect();
        let mut first = 0;
        let owned = self.proj_ends.iter().enumerate().flat_map(|(who, &end)| {
            let r = first.min(w.projectiles.len())..end.min(w.projectiles.len());
            first = end;
            w.projectiles[r].iter().map(move |p| (who, p))
        });
        for (who, p) in owned {
            if p.beam || !self.vis.weapons[p.weapon as usize].chain {
                continue;
            }
            let hand = hands[who.min(hands.len() - 1)];
            let pos = p.prev.lerp(p.pos, alpha);
            let d = pos - hand;
            let n = (d.length() / 5.0) as usize;
            for s in 1..n {
                let q = hand + d * (s as f32 / n as f32);
                list.rect(&white, (q - Vec2::ONE).round(), Vec2::splat(2.0), [0.35, 0.35, 0.42, 1.0]);
                list.rect(&white, (q - Vec2::ONE).round(), Vec2::ONE, [0.85, 0.85, 0.95, 1.0]);
            }
        }
        // projectiles du joueur
        for p in &w.projectiles {
            let pos = p.prev.lerp(p.pos, alpha);
            if !in_view(pos) {
                continue;
            }
            // facon retro : un projectile qui va disparaitre clignote (pas le boomerang qui revient,
            // ni les bombes et blocs qui ont leur propre clignotement)
            if matches!(p.kind, ProjKind::Straight | ProjKind::Homing | ProjKind::Tornado) && expiring(p.life - p.age, (p.life * 0.3).min(0.5)) {
                continue;
            }
            let wv = &self.vis.weapons[p.weapon as usize];
            let (anim, orient) = match (p.beam, wv.beam, wv.sprite) {
                (true, Some(b), _) => b,
                (false, _, Some(s)) => (s, wv.orient),
                _ => continue,
            };
            let mut prm = Params::default();
            if let Orient::Angle(up) = orient {
                prm = prm.rot(p.rot + if up { FRAC_PI_2 } else { 0.0 });
            }
            if let Some(tint) = wv.tint {
                prm = prm.flash(tint, 0.45);
            }
            if wv.scale != 1.0 && !p.beam {
                prm = prm.scale(Vec2::splat(wv.scale));
            }
            let f = atlas.frame(anim, wt + p.age);
            match p.kind {
                ProjKind::Lob => {
                    // bombe posee : la meche clignote de plus en plus vite
                    if p.age >= p.flight {
                        let u = ((p.age - p.flight) / p.life.max(0.01)).min(1.0);
                        if (p.age * (6.0 + u * 22.0)).fract() < 0.5 {
                            prm = prm.flash([1.0, 0.3, 0.2], 0.6);
                        }
                    }
                    list.frame(f, pos + Vec2::new(0.0, 4.0) - Vec2::new(0.0, p.z.round()), &prm);
                }
                ProjKind::Block => {
                    // le bloc apparait d'un coup puis clignote avant d'eclater
                    let pop = 1.0 + 0.6 * (1.0 - (p.age / 0.12).min(1.0));
                    prm = prm.scale(Vec2::splat(pop));
                    let u = p.age / p.life.max(0.01);
                    if u > 0.55 && (p.age * (10.0 + u * 20.0)).fract() < 0.5 {
                        prm = prm.flash([1.0, 0.9, 0.6], 0.7);
                    }
                    list.frame(f, pos, &prm);
                }
                ProjKind::Homing => {
                    list.frame(f, pos, &prm.flip(p.vel.x < 0.0));
                }
                ProjKind::Bird => {
                    // l'oiseau vole au-dessus de la ligne qu'il frappe (son ombre la suit au sol), sans pivoter
                    let mut prm = Params::default().flip(p.vel.x < 0.0);
                    if let Some(tint) = wv.tint {
                        prm = prm.flash(tint, 0.45);
                    }
                    list.frame(f, pos - Vec2::new(0.0, 10.0), &prm);
                }
                ProjKind::Tornado => {
                    // tornade : grains en spirale, plus larges en haut (cone), qui tournent
                    let def = &self.content.weapons[p.weapon as usize];
                    let t = def.tint.unwrap_or((0.85, 0.95, 1.0));
                    let r = p.radius.max(6.0);
                    let layers = 12;
                    list.set(Space::World, Blend::Add);
                    for k in 0..layers {
                        let kf = k as f32 / (layers - 1) as f32;
                        let h = kf * r * 2.2;
                        let w = r * (0.25 + 0.75 * kf);
                        for s in 0..3 {
                            let a = p.rot * (1.0 + kf) + k as f32 * 0.9 + s as f32 * TAU / 3.0;
                            let q = pos + Vec2::new(0.0, 6.0) + Vec2::new(a.cos() * w, -h + a.sin() * w * 0.3);
                            let al = 0.55 + 0.4 * a.sin().abs();
                            list.rect(&white, q.round(), Vec2::splat(3.0), [t.0, t.1, t.2, al]);
                        }
                        if k % 3 == 1 {
                            let a = p.rot * 1.3 + k as f32;
                            let q = pos + Vec2::new(0.0, 6.0) + Vec2::new(a.cos() * w * 0.6, -h);
                            list.frame(f, q.round(), &Params::default().color([t.0, t.1, t.2, 0.8]));
                        }
                    }
                    list.set(Space::World, Blend::Alpha);
                }
                _ => {
                    list.frame(f, pos, &prm);
                    if p.beam {
                        let g = wv.beam_glow;
                        list.set(Space::World, Blend::Add);
                        list.frame(f, pos, &prm.color([g[0], g[1], g[2], 0.6]));
                        list.set(Space::World, Blend::Alpha);
                    }
                }
            }
        }

        // objets en orbite (Canne de Byrna, fees) et poudre magique, autour de chaque joueur (allies compris)
        let carriers: Vec<(&[sim::upgrades::WeaponSlot], Vec2, f32)> = std::iter::once((&w.weapons[..], pp, w.player.stats.area))
            .chain(w.others.iter().map(|h| (&h.weapons[..], h.player.prev.lerp(h.player.pos, alpha), h.player.stats.area)))
            .collect();
        for &(weapons, pp, size) in &carriers {
            for ws in weapons {
                self.draw_orbit(list, atlas, wt, alpha, ws, (pp, size), false);
            }

            // poudre magique : nuage scintillant autour de Link (fanal et jarre : moitie avant)
            for ws in weapons {
                self.draw_aura(list, atlas, &white, rt, ws, pp, false);
            }
        }
        #[cfg(feature = "banc")]
        self.draw_bench_over(ctx, list, &white, w.player.pos);

        // feux de Shadow Zelda, lasers du Gardien
        for b in &w.blazes {
            crate::guests::draw_blaze(list, atlas, &white, &self.vis.guests, b, rt);
        }
        for b in &w.beams {
            crate::guests::draw_beam(list, &white, b, rt);
        }

        // tirs ennemis
        for s in &w.shots {
            let pos = s.prev.lerp(s.pos, alpha);
            if !in_view(pos) {
                continue;
            }
            // 1.4.1 : eclair : cercle qui se resserre sur l'impact, puis la foudre tombe
            if s.bolt {
                let u = (s.age / s.flight.max(0.01)).min(1.0);
                let r = s.radius * (1.6 - 0.6 * u);
                let c = [1.0, 0.95, 0.4, 0.35 + 0.5 * u];
                for j in 0..20 {
                    let a = j as f32 / 20.0 * std::f32::consts::TAU + rt;
                    list.rect(&white, (pos + Vec2::new(a.cos() * r, a.sin() * r * 0.55)).round(), Vec2::ONE, c);
                }
                if s.flight - s.age < 0.12 {
                    bolt(list, &white, pos, s.start.x as i32 ^ s.start.y as i32);
                }
                continue;
            }
            if s.magic {
                if !expiring(s.life - s.age, 0.3) {
                    crate::kammy::draw_shot(list, atlas, &white, &self.vis.kammy, pos, s.vel, s.age, self.settings.shots);
                }
                continue;
            }
            if s.wind {
                if !expiring(s.life - s.age, 0.25) {
                    crate::guests::draw_wind(list, atlas, &white, &self.vis.guests, pos, s.vel, s.age);
                }
                continue;
            }
            let Some(&(anim, orient)) = self.vis.shots.get(s.sprite as usize) else { continue };
            let mut prm = Params::default();
            if let Orient::Angle(up) = orient {
                prm = prm.rot(s.vel.y.atan2(s.vel.x) + if up { FRAC_PI_2 } else { 0.0 });
            }
            let f = atlas.frame(anim, wt + s.age);
            if !s.lob && expiring(s.life - s.age, (s.life * 0.3).min(0.5)) {
                continue;
            }
            if s.lob {
                // bombe du boss : clignote au sol avant d'exploser
                if s.age >= s.flight && (s.age * 14.0).fract() < 0.5 {
                    prm = prm.flash([1.0, 0.3, 0.2], 0.7);
                }
                crate::visuals::draw_shot(list, f, pos - Vec2::new(0.0, s.z.round()), &prm, self.settings.shots);
            } else {
                // 1.5.1 : couleurs d'origine et contour fixe, visible sur tous les decors et dans la foule
                crate::visuals::draw_shot(list, f, pos, &prm, self.settings.shots);
            }
        }

        // 1.4.1 : fleau du Chevalier : chaine de la main a la boule
        if let Some(ball_anim) = w.shot_sprites.iter().position(|s| s == "shot_iron_ball").and_then(|k| self.vis.shots.get(k)).map(|v| v.0) {
            for i in 0..h.len() {
                let Some(ball) = w.flail_ball(i) else { continue };
                let hand = h.prev[i].lerp(h.pos[i], alpha) - Vec2::new(0.0, 14.0);
                let ball = ball + (h.pos[i] - h.prev[i]) * (alpha - 1.0);
                for j in 1..8 {
                    let q = hand.lerp(ball, j as f32 / 8.0);
                    list.rect(&white, q.round() - Vec2::ONE, Vec2::splat(2.0), [0.55, 0.55, 0.6, 1.0]);
                }
                list.frame(atlas.frame(ball_anim, 0.0), ball.round(), &Params::default().scale(Vec2::splat(1.5)));
            }
        }

        if let Some(h) = self.hammer_fx {
            crate::powers::draw_hammer(list, atlas, &self.vis, h);
        }
        // barres de vie sous les mini-boss : elites, champions errants, rencontres (voleur, Bob-omb) et
        // boss de mi-parcours
        list.set(Space::World, Blend::Alpha);
        for i in 0..h.len() {
            let k = h.kind[i] as usize;
            let boss = self.content.enemies[k].boss;
            let mid_boss = boss && w.final_uid != Some(h.uid[i]);
            let thief = Some(h.kind[i]) == w.thief_kind;
            let bomb = Some(h.kind[i]) == w.bomb_kind;
            let chomp = Some(h.kind[i]) == w.chomp_kind;
            if !(h.elite[i] || mid_boss || w.is_visitor(h.kind[i])) || h.hp[i] <= 0.0 {
                continue;
            }
            let p = h.prev[i].lerp(h.pos[i], alpha);
            if !in_view(p) {
                continue;
            }
            let frac = (h.hp[i] / h.max_hp[i].max(1.0)).clamp(0.0, 1.0);
            let es = self.vis.enemy_scale[k];
            let bw = if boss || Some(h.kind[i]) == w.guest_kind { 44.0 } else { (18.0 * es).max(20.0) };
            // le Gardien : sous son corps, entre ses pattes
            let low = if w.guest_of(i).is_some_and(|k| k.who == sim::guest::Who::Guardian) { 20.0 } else { 4.0 + 2.0 * es };
            let at = Vec2::new((p.x - bw * 0.5).round(), (p.y + low).round());
            let edge = if w.is_champion(i) {
                CHAMPION
            } else if thief {
                THIEF
            } else if bomb {
                rgb(255, 150, 80)
            } else if chomp {
                crate::cave::CHOMP
            } else if Some(h.kind[i]) == w.hyu_kind {
                HYU
            } else if Some(h.kind[i]) == w.guest_kind {
                crate::guests::color(w.guest_def.who, rt)
            } else if boss {
                rgb(255, 110, 110)
            } else {
                GOLD
            };
            list.rect(&white, at - Vec2::ONE, Vec2::new(bw + 2.0, 5.0), with_alpha(edge, 0.85));
            list.rect(&white, at, Vec2::new(bw, 3.0), [0.12, 0.02, 0.04, 1.0]);
            list.rect(&white, at, Vec2::new((bw * frac).round().max(1.0), 3.0), rgb(230, 40, 50));
            list.rect(&white, at, Vec2::new((bw * frac).round().max(1.0), 1.0), rgb(255, 140, 140));
        }

        // jauges sous Link
        // arrivee : la barre de vie vient avec le heros
        if fall.is_none() && !matches!(self.state, State::Arrival { t } if crate::arrival::player_fx(t).0 <= 0.0) {
            self.hud.draw_under_player(list, w, &self.vis, pp);
        }

        // petits nuages de poussiere en marchant
        if player.moving && !player.dashing() && player.alive {
            self.dust_t -= self.frame_dt;
            if self.dust_t <= 0.0 {
                self.dust_t = 0.3;
                self.juice.anim_ex(self.vis.dust, pp + Vec2::new(0.0, 1.0), 0.22, 0.0, 1.0, [1.0, 1.0, 1.0, 0.45], false);
            }
        }
        // deux fleches : traine doree
        if player.rapid > 0.0 && player.moving && !player.dashing() {
            self.ghost_t -= self.frame_dt;
            if self.ghost_t <= 0.0 {
                self.ghost_t = 0.06;
                self.juice.ghost(pframe, pp, pflip, 0.25, crate::powers::ARROWS);
            }
        }
        // « Gay Star ! » : traine de silhouettes de toutes les couleurs et etincelles
        if w.map.cast && player.star > 0.0 && !player.dashing() {
            self.ghost_t -= self.frame_dt;
            if self.ghost_t <= 0.0 {
                self.ghost_t = 0.05;
                let c = crate::worldrec::rainbow(rt * 1.3);
                self.juice.ghost(pframe, pp, pflip, 0.35, c);
                self.juice.debris(pp - Vec2::new(0.0, 10.0), Vec2::ZERO, 1, crate::worldrec::rainbow(rt * 3.1), 70.0, true);
            }
        }
        // nouvelles images remanentes pendant le dash
        if player.dashing() {
            self.ghost_t -= self.frame_dt;
            if self.ghost_t <= 0.0 {
                self.ghost_t = 0.025;
                // aura : trainee plus longue a sa couleur, et des etincelles laissees sur le chemin
                let gay_star = w.map.cast && player.star > 0.0;
                match if gay_star { crate::aura::find("rainbow") } else { crate::custom::aura(&self.profile, &self.opts.character) } {
                    Some(a) => {
                        self.juice.ghost(pframe, pp, pflip, 0.45, crate::aura::tone(a, 0.4, rt * 2.5));
                        self.juice.debris(pp - Vec2::new(0.0, 8.0), Vec2::ZERO, 2, crate::aura::tone(a, 0.5, rt * 2.5 + 0.3), 45.0, false);
                    }
                    None => self.juice.ghost(pframe, pp, pflip, 0.22, [0.45, 0.75, 1.0, 1.0]),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenery_shows_what_it_hides() {
        let (tree, size) = (Vec2::new(100.0, 100.0), Vec2::new(32.0, 40.0));
        assert_eq!(cover(tree, size, &[]), 0.0);
        assert_eq!(cover(tree, size, &[Vec2::new(100.0, 85.0)]), 1.0, "en plein derriere");
        assert_eq!(cover(tree, size, &[Vec2::new(100.0, 105.0)]), 0.0, "devant");
        assert_eq!(cover(tree, size, &[Vec2::new(130.0, 85.0)]), 0.0, "a cote");
        assert_eq!(cover(tree, size, &[Vec2::new(100.0, 40.0)]), 0.0, "au-dessus");
        let edge = cover(tree, size, &[Vec2::new(100.0, 95.0)]);
        assert!(edge > 0.0 && edge < 1.0, "progressif : {edge}");
        assert_eq!(cover(tree, Vec2::new(16.0, 16.0), &[Vec2::new(100.0, 92.0)]), 0.0, "petit decor");
    }
}
