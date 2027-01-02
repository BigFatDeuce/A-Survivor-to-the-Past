//! PNJ de passage (0.6.3) : menus de la diseuse de bonne aventure et de la sorciere, dessin des PNJ
//! dans le monde (bulle « ! »), fleches hors champ et animation de la potion bue.
use super::*;
use crate::fortune::{self, Phase};
use crate::witch;
use sim::npc::NpcKind;
use sim::pickups::PickupKind;

/// Couleur de la sorciere (annonces, fleche).
pub(super) const WITCH: Color = rgb(170, 240, 120);
/// Couleur de Morshu : son haut orange.
pub(super) const MORSHU: Color = rgb(255, 165, 70);
/// Couleur de chaque potion (rouge, verte, bleue).
const POTION_COLORS: [Color; 3] = [rgb(255, 96, 96), rgb(120, 240, 120), rgb(110, 170, 255)];
/// Duree de l'animation de la potion bue.
const DRINK_TIME: f32 = 1.4;
/// 1.3.0 : place du marchand par rapport au depart : a l'ecran, a quelques pas du heros.
pub(super) const MERCHANT_AT: Vec2 = Vec2::new(56.0, -22.0);
/// 1.4.1 : le marchand n'attend au depart qu'une fois le 7e stage (Bois Perdus) gagne, puis sur tous les
/// stages : avant, un nouveau joueur n'a jamais assez de rubis rouges pour lui. La fee l'annonce alors.
pub(super) const MERCHANT_STAGE: usize = 6;

impl Game {
    /// Rubis que la partie mettra en banque si elle est gagnee (quitte ou double compris).
    pub(super) fn run_bank_if_won(&self) -> u64 {
        (bank_amount(&self.world.player, true, self.meta.bank_mult(&self.rules())) as f32 * self.run_bank_mult).round() as u64
    }

    /// Parties qui restent a ce jeu de la diseuse (0 : coffres, 1 : quitte ou double).
    pub(super) fn fortune_left(&self, game: usize) -> u32 {
        self.meta.fortune_plays(&self.rules()).saturating_sub(self.fortune_played[game])
    }

    /// Ce jeu peut encore se jouer : il reste une partie et, pour les coffres, de quoi payer la plus petite mise.
    pub(super) fn fortune_open(&self, game: usize) -> bool {
        self.fortune_left(game) > 0 && (game != 0 || self.profile.rupees >= fortune::STAKES[0])
    }

    /// Carte choisie en arrivant au menu de la diseuse : le premier jeu ouvert, sinon Partir.
    pub(super) fn fortune_first(&self) -> usize {
        (0..2).find(|&k| self.fortune_open(k)).unwrap_or(2)
    }

    /// Diseuse de bonne aventure : `None` quand la partie reprend (l'etat est deja pose).
    pub(super) fn update_fortune(&mut self, ctx: &mut Ctx, nav: &NavIn, phase: Phase, mut sel: usize, t: f32, dt: f32) -> Option<State> {
        let view = ctx.view;
        let demo = self.opts.demo && t > 1.2;
        let ready = t >= menus::LEVELUP_LOCK;
        Some(match phase {
            Phase::Menu => {
                let (mut pick, moved) = fortune::input_row(nav, view, 3, &mut sel, t);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                if (nav.back && ready) || demo {
                    pick = Some(2);
                }
                // replay : la diseuse ne change rien a la partie (banque seulement) : depart aussitot
                if self.watch.is_some() {
                    pick = (t > WATCH_MENU || self.seeking()).then(|| {
                        self.watch_act(|a| matches!(a, Act::Fortune));
                        2
                    });
                }
                match pick {
                    Some(k) if k < 2 && !self.fortune_open(k) => {
                        self.sfx(ctx, "error");
                        State::Fortune { phase, sel, t }
                    }
                    Some(0) => {
                        self.sfx(ctx, "confirm");
                        State::Fortune { phase: Phase::Stake, sel: 0, t: 0.0 }
                    }
                    Some(1) => {
                        self.fortune_played[1] += 1;
                        // au hasard partout, defi du jour compris (il se rejoue : la diseuse ne doit pas etre previsible)
                        let win = self.rng.chance(fortune::DOUBLE_WIN);
                        self.run_bank_mult *= if win { 2.0 } else { 0.5 };
                        // enregistre tout de suite : quitter ne rattrape pas une perte
                        self.checkpoint_at = 0.0;
                        self.sfx(ctx, "confirm");
                        State::Fortune { phase: Phase::Double { win }, sel: 0, t: 0.0 }
                    }
                    Some(_) => {
                        self.rec_act(Act::Fortune);
                        self.world.remove_npc(NpcKind::Fortune);
                        let id = self.world.map.music.clone();
                        self.play_music(ctx, &id, 1.0);
                        self.resume(ctx);
                        return None;
                    }
                    None => State::Fortune { phase, sel, t },
                }
            }
            Phase::Stake => {
                let n = fortune::STAKES.len() + 1;
                let (mut pick, moved) = fortune::input_row(nav, view, n, &mut sel, t);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                if nav.back && ready {
                    pick = Some(n - 1);
                }
                match pick {
                    Some(k) if k < fortune::STAKES.len() => {
                        let stake = fortune::STAKES[k];
                        if self.profile.rupees < stake {
                            self.sfx(ctx, "error");
                            State::Fortune { phase, sel, t }
                        } else {
                            // la mise quitte la banque tout de suite (enregistree : pas de triche en quittant)
                            self.profile.rupees -= stake;
                            self.fortune_played[0] += 1;
                            let root = ctx.root.clone();
                            self.profile.save(&root);
                            self.checkpoint_at = 0.0;
                            self.sfx(ctx, "confirm");
                            State::Fortune { phase: Phase::Chests { stake }, sel: 1, t: 0.0 }
                        }
                    }
                    Some(_) => {
                        self.sfx(ctx, "menu_close");
                        State::Fortune { phase: Phase::Menu, sel: 0, t: 0.0 }
                    }
                    None => State::Fortune { phase, sel, t },
                }
            }
            Phase::Chests { stake } => {
                let (pick, moved) = fortune::input_chests(nav, view, &mut sel, t);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick {
                    Some(k) => {
                        let mut mults = fortune::CHEST_MULTS;
                        for i in (1..mults.len()).rev() {
                            mults.swap(i, self.rng.below(i as u32 + 1) as usize);
                        }
                        let m = mults[k];
                        self.profile.rupees += stake * m as u64;
                        let root = ctx.root.clone();
                        self.profile.save(&root);
                        self.checkpoint_at = 0.0;
                        // les sons et l'eclat viennent a l'ouverture, apres le suspense (Opened)
                        State::Fortune { phase: Phase::Opened { stake, mults, pick: k }, sel: k, t: 0.0 }
                    }
                    None => State::Fortune { phase, sel, t },
                }
            }
            Phase::Opened { .. } | Phase::Double { .. } => {
                let wait = if matches!(phase, Phase::Double { .. }) { fortune::DOUBLE_GAZE } else { fortune::CHEST_SUSPENSE };
                let won = matches!(phase, Phase::Double { win: true }) || matches!(phase, Phase::Opened { mults, pick, .. } if mults[pick] > 1);
                let lock = fortune::result_lock(won) + wait;
                // roulement de tambour pendant le suspense, puis le resultat
                if fortune::drumroll(t, dt, wait) {
                    self.sfx(ctx, "cursor");
                }
                if t >= wait && t - dt < wait {
                    let win = match phase {
                        Phase::Double { win } => win,
                        Phase::Opened { mults, pick, .. } => {
                            self.sfx(ctx, "chest_open");
                            mults[pick] > 1
                        }
                        _ => false,
                    };
                    let even = matches!(phase, Phase::Opened { mults, pick, .. } if mults[pick] == 1);
                    if win {
                        self.sfx(ctx, "chest_fanfare");
                        self.juice.flash([1.0, 0.9, 0.5, 0.5], 0.5);
                    } else if !even {
                        self.sfx(ctx, if matches!(phase, Phase::Double { .. }) { "pot_break" } else { "error" });
                        // 1.3.1 : chute descendante, plus triste
                        self.sfx_p(ctx, "fortune_lose", 0.5, 0.9);
                        self.juice.flash([1.0, 0.3, 0.3, 0.35], 0.3);
                    }
                }
                // gain : un rubis tinte a chaque pas du compteur, de plus en plus aigu, puis le carillon du secret sur le compte rond
                if won {
                    let u = t - wait - fortune::COUNT_AT;
                    if (0.0..fortune::COUNT).contains(&u) && (u / fortune::TICK).floor() != ((u - dt) / fortune::TICK).floor() {
                        self.sfx_p(ctx, "rupee", 0.35, 0.9 + 0.7 * u / fortune::COUNT);
                    }
                    if u >= fortune::COUNT && u - dt < fortune::COUNT {
                        self.sfx_p(ctx, "fortune_secret", 0.45, 1.0);
                        self.juice.flash([1.0, 0.95, 0.7, 0.4], 0.35);
                    }
                }
                if t >= lock && (nav.confirm || nav.click || nav.back || self.opts.demo) {
                    self.sfx(ctx, "confirm");
                    let sel = self.fortune_first();
                    State::Fortune { phase: Phase::Menu, sel, t: 0.0 }
                } else {
                    State::Fortune { phase, sel, t }
                }
            }
        })
    }

    /// Sorciere : achat d'une potion (rubis de la partie) ou rien. `None` quand la partie reprend.
    pub(super) fn update_witch(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, t: f32) -> Option<State> {
        let n = self.witch_offer.len() + 1;
        let (mut pick, moved) = menus::input_levelup(nav, ctx.view, n, &mut sel, t);
        if moved {
            self.sfx(ctx, "cursor");
        }
        if nav.back && t >= menus::LEVELUP_LOCK {
            pick = Some(n - 1);
        }
        if self.opts.demo && t > 1.2 {
            let rupees = self.world.player.rupees;
            pick = Some(self.witch_offer.iter().position(|p| p.price <= rupees).unwrap_or(n - 1));
            // essai des replays : une potion abordable au hasard, ou rien
            if let Some(k) = self.chaos(n) {
                pick = Some(if self.witch_offer.get(k).is_some_and(|p| p.price <= rupees) { k } else { n - 1 });
            }
        }
        // replay : la potion bue (tiree avec le profil du joueur : mise a sa place si absente), ou rien
        if self.watch.is_some() {
            pick = None;
            if t > WATCH_MENU || self.seeking() {
                pick = Some(match self.watch_act(|a| matches!(a, Act::Witch { .. })) {
                    Some(Act::Witch { p: Some(p) }) => self.witch_offer.iter().position(|x| *x == p).unwrap_or_else(|| {
                        self.witch_offer.insert(0, p);
                        self.forged("potion", true);
                        0
                    }),
                    _ => n - 1,
                });
            }
        }
        let n = self.witch_offer.len() + 1;
        match pick {
            Some(k) if k + 1 < n => {
                let p = self.witch_offer[k].clone();
                if self.world.player.rupees < p.price {
                    self.sfx(ctx, "error");
                    return Some(State::Witch { sel, t });
                }
                self.rec_act(Act::Witch { p: Some(p.clone()) });
                self.world.player.rupees -= p.price;
                self.world.player.potion += p.price;
                self.world.add_run_stats(&witch::effects(&p));
                self.witch_offer.clear();
                self.world.remove_npc(NpcKind::Witch);
                self.drink = Some((p.color, ctx.real_time));
                self.sfx(ctx, "potion_drink");
                let col = POTION_COLORS[p.color];
                self.juice.flash(with_alpha(col, 0.3), 0.35);
                let at = self.world.player.pos - Vec2::new(0.0, 12.0);
                self.juice.ring(at, 4.0, 60.0, 0.6, col);
                self.juice.debris(at, Vec2::new(0.0, -1.0), 30, col, 90.0, true);
                let bonus: Vec<String> = p.bonus.iter().map(|&(s, v)| menus::stat_fx(&self.lang, s, v)).collect();
                self.hud.toasts.push(crate::hud::Toast {
                    icon: self.vis.potions[p.color],
                    title: self.lang.get("ui.witch.drunk").to_string(),
                    name: bonus.join(", "),
                    sub: format!("{} {}", self.lang.get("ui.witch.malus"), menus::stat_fx(&self.lang, p.malus.0, p.malus.1)),
                    t: 0.0,
                    life: 4.5,
                });
                self.resume(ctx);
                None
            }
            Some(_) => {
                self.rec_act(Act::Witch { p: None });
                self.sfx(ctx, "menu_close");
                self.resume(ctx);
                None
            }
            None => Some(State::Witch { sel, t }),
        }
    }

    /// Morshu : un de ses trois objets, sans pouvoir refuser ; il agit des le retour au jeu. `None` quand la partie reprend.
    pub(super) fn update_morshu(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, t: f32) -> Option<State> {
        let n = self.world.morshu_offer.len();
        let (mut pick, moved) = menus::input_levelup(nav, ctx.view, n, &mut sel, t);
        if moved {
            self.sfx(ctx, "cursor");
        }
        if self.opts.demo && t > 1.2 {
            pick = Some(self.chaos(n).unwrap_or(0));
        }
        if self.watch.is_some() {
            pick = None;
            if t > WATCH_MENU || self.seeking() {
                pick = Some(match self.watch_act(|a| matches!(a, Act::Morshu { .. })) {
                    Some(Act::Morshu { k }) => k as usize,
                    _ => 0,
                });
            }
        }
        let Some(k) = pick.or((n == 0).then_some(0)) else { return Some(State::Morshu { sel, t }) };
        self.rec_act(Act::Morshu { k: k as u8 });
        self.sfx(ctx, "confirm");
        self.world.morshu_gives(k);
        self.resume(ctx);
        None
    }

    pub(super) fn draw_morshu(&self, ctx: &Ctx, list: &mut DrawList, sel: usize, t: f32) {
        let lang = &self.lang;
        let infos: Vec<menus::OfferInfo> = self
            .world
            .morshu_offer
            .iter()
            .map(|&kind| {
                let (key, icon) = match kind {
                    PickupKind::Medallion => ("ice", 2),
                    PickupKind::Star => ("star", 3),
                    PickupKind::Hammer => ("hammer", 4),
                    PickupKind::Arrows => ("arrows", 5),
                    PickupKind::Shield => ("shield", 6),
                    PickupKind::Puff => ("puff", 7),
                    _ => ("net", 0),
                };
                menus::OfferInfo {
                    icon: self.vis.specials[icon],
                    name: lang.get(&format!("ui.morshu.{key}")).to_string(),
                    tag: format!("{} s", sim::World::GIFT_TIME),
                    is_new: true,
                    desc: lang.get(&format!("ui.morshu.{key}_desc")).to_string(),
                    level: 0,
                    max: 0,
                    evo: Vec::new(),
                    evo_label: String::new(),
                    keep: false,
                    fusion: 0,
                    clash: String::new(),
                    note: String::new(),
                    prio: false,
                    boosts: Vec::new(),
                    stats: Vec::new(),
                }
            })
            .collect();
        menus::draw_cards(list, ctx, &self.world, &self.vis, lang, (lang.get("ui.morshu.title"), lang.get("ui.morshu.sub"), MORSHU), &infos, sel, t);
    }

    /// Marchand : six armes au hasard, ni evoluees, ni verrouillees, ni deja portees (le meme tirage a
    /// chaque visite de la partie, et dans son replay ; 1.3.1 : different a chaque partie, `merchant_salt`).
    pub(super) fn roll_merchant(&mut self) {
        let c = &self.world.content;
        let w = &self.world;
        let pool: Vec<u16> = (0..c.weapons.len() as u16).filter(|&i| !c.weapons[i as usize].evolved && !w.locked_weapons.contains(&i) && !w.weapons.iter().any(|s| s.id == i)).collect();
        self.merchant_offer = crate::merchant::pick(pool, self.opts.seed ^ 0x3e7c_4a11 ^ self.merchant_salt);
    }

    /// Emplacement de l'arme de depart du personnage (la premiere a defaut).
    fn start_slot(&self) -> usize {
        let own = self.world.mods.own_weapon.as_ref();
        let start = own.or_else(|| self.content.characters.get(&self.opts.character).map(|d| &d.weapon)).and_then(|w| self.content.weapon_index(w));
        self.world.weapons.iter().position(|s| Some(s.id) == start).unwrap_or(0)
    }

    /// Marchand : achat d'une arme (rubis rouges) ou depart. `None` quand la partie reprend.
    pub(super) fn update_merchant(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, t: f32, warn: f32) -> Option<State> {
        use crate::merchant::{LEAVE, PRICE};
        let lh = ctx.atlas.font("main").line_height as f32;
        let (mut pick, moved) = if t >= menus::LEVELUP_LOCK { crate::merchant::input(nav, ctx.view, lh, &mut sel) } else { (None, false) };
        if moved {
            self.sfx(ctx, "cursor");
        }
        // replay : l'arme achetee (mise a sa place si absente du tirage), ou rien
        let mut bought = None;
        if self.watch.is_some() {
            pick = None;
            if t > WATCH_MENU || self.seeking() {
                pick = Some(LEAVE);
                if let Some(Act::Merchant { w: Some(id) }) = self.watch_act(|a| matches!(a, Act::Merchant { .. })) {
                    bought = self.content.weapon_index(&id);
                    self.forged("marchand", !bought.is_some_and(|w| self.merchant_offer.contains(&w)));
                }
            }
        }
        let new = match pick {
            Some(k) if k < self.merchant_offer.len() => self.merchant_offer[k],
            _ if bought.is_some() => bought.unwrap_or_default(),
            Some(_) => {
                self.rec_act(Act::Merchant { w: None });
                self.sfx(ctx, "menu_close");
                self.resume(ctx);
                return None;
            }
            None => return Some(State::Merchant { sel, t, warn }),
        };
        if self.watch.is_none() {
            if self.profile.rupees < PRICE {
                self.sfx(ctx, "error");
                return Some(State::Merchant { sel, t, warn: 2.5 });
            }
            self.profile.rupees -= PRICE;
            self.profile.save(&ctx.root);
        }
        self.rec_act(Act::Merchant { w: Some(self.content.weapon_ids[new as usize].clone()) });
        self.sfx(ctx, "buy");
        let slot = self.start_slot();
        let old = self.world.weapons.get(slot).map_or(new, |s| s.id);
        self.merchant_offer.clear();
        Some(State::Swap { t: 0.0, slot, old, new })
    }

    /// Echange : bruitages, puis la nouvelle arme remplace l'ancienne et le marchand s'en va.
    pub(super) fn update_swap(&mut self, ctx: &mut Ctx, t: f32, t2: f32, slot: usize, old: u16, new: u16) -> Option<State> {
        for s in crate::merchant::swap_sounds(t, t2) {
            self.sfx(ctx, s);
        }
        if t2 < crate::merchant::SWAP_END && !self.seeking() {
            return Some(State::Swap { t: t2, slot, old, new });
        }
        if slot < self.world.weapons.len() {
            self.world.swap_weapon(slot, new);
            // l'arme rendue n'est plus la en fin de partie : comptee dans la Collection des maintenant
            if self.watch.is_none() {
                *self.profile.armory.entry(self.content.weapon_ids[old as usize].clone()).or_default() += 1;
            }
        }
        self.world.remove_npc(NpcKind::Merchant);
        let name = self.lang.get(&format!("weapon.{}.name", self.content.weapon_ids[new as usize])).to_string();
        let s = self.lang.get("ui.merchant.got").replace("{w}", &name);
        self.hud.banner(&s, GOLD, 2.6);
        self.resume(ctx);
        None
    }

    pub(super) fn start_weapon_name(&self) -> String {
        let id = self.world.weapons.get(self.start_slot()).map(|s| self.content.weapon_ids[s.id as usize].clone()).unwrap_or_default();
        self.lang.get(&format!("weapon.{id}.name")).to_string()
    }

    fn weapon_icon(&self, ctx: &Ctx, id: u16) -> Option<engine::assets::AnimId> {
        ctx.atlas.find(&self.content.weapons[id as usize].icon, "0")
    }

    pub(super) fn draw_merchant(&self, ctx: &Ctx, list: &mut DrawList, sel: usize, t: f32, warn: f32) {
        let lang = &self.lang;
        let start = self.world.weapons.get(self.start_slot()).map(|s| self.content.weapon_ids[s.id as usize].clone()).unwrap_or_default();
        let sub = lang.get("ui.merchant.sub").replace("{w}", lang.get(&format!("weapon.{start}.name"))).replace("{n}", &crate::scores::fmt_score(crate::merchant::PRICE));
        let have = format!("{} {}", lang.get("ui.chance_have"), crate::scores::fmt_score(self.profile.rupees));
        let names: Vec<(String, String)> = self
            .merchant_offer
            .iter()
            .map(|&i| {
                let id = &self.content.weapon_ids[i as usize];
                (lang.get(&format!("weapon.{id}.name")).to_string(), lang.get(&format!("weapon.{id}.desc")).to_string())
            })
            .collect();
        let offers: Vec<crate::merchant::Offer> =
            self.merchant_offer.iter().zip(&names).map(|(&i, (n, d))| crate::merchant::Offer { icon: self.weapon_icon(ctx, i), name: n, desc: d }).collect();
        let v = crate::merchant::View {
            title: lang.get("ui.merchant.title"),
            sub: &sub,
            have: &have,
            leave: lang.get("ui.merchant.leave"),
            poor_msg: lang.get("ui.not_enough"),
            offers: &offers,
            poor: self.watch.is_none() && self.profile.rupees < crate::merchant::PRICE,
            warn,
            merchant: Some(self.vis.npc_merchant),
            sel,
            t,
        };
        crate::merchant::draw(list, ctx, &v);
    }

    pub(super) fn draw_swap(&self, ctx: &Ctx, list: &mut DrawList, t: f32, old: u16, new: u16) {
        let cam = self.cam.unwrap_or(self.world.player.pos);
        let npc = self.world.npcs.iter().find(|n| n.kind == NpcKind::Merchant).map_or(self.world.player.pos + MERCHANT_AT, |n| n.pos);
        let s = crate::merchant::Swap {
            t,
            hero: self.to_ui(self.world.player.pos, cam, ctx.view),
            merchant: self.to_ui(npc, cam, ctx.view),
            zoom: self.view_zoom,
            old: self.weapon_icon(ctx, old),
            new: self.weapon_icon(ctx, new),
            poof: self.vis.poof,
            twinkle: ctx.atlas.find("fx_twinkle", "0"),
        };
        crate::merchant::draw_swap(list, ctx, &s);
    }

    pub(super) fn draw_fortune(&self, ctx: &Ctx, list: &mut DrawList, phase: &Phase, sel: usize, t: f32) {
        let lang = &self.lang;
        let vis = &self.vis;
        let head = (lang.get("ui.fortune.title"), lang.get("ui.fortune.sub"), fortune::PURPLE);
        match phase {
            Phase::Menu => {
                let infos = fortune::menu_infos(vis, lang, [0, 1].map(|k| self.fortune_left(k)), self.meta.fortune_plays(&self.rules()), self.profile.rupees, self.run_bank_if_won());
                let on = [self.fortune_open(0), self.fortune_open(1), true];
                fortune::draw_row(list, ctx, vis, lang, head.0, head.1, &infos, 0, &on, sel, t);
            }
            Phase::Stake => {
                let infos = fortune::stake_infos(vis, lang, self.profile.rupees);
                let on: Vec<bool> = infos.iter().enumerate().map(|(k, i)| k >= fortune::STAKES.len() || i.is_new).collect();
                fortune::draw_row(list, ctx, vis, lang, lang.get("ui.fortune.chests"), lang.get("ui.fortune.stake_sub"), &infos, fortune::STAKES.len(), &on, sel, t);
            }
            Phase::Chests { stake } => fortune::draw_chests(list, ctx, vis, lang, *stake, None, sel, t),
            Phase::Opened { stake, mults, pick } => fortune::draw_chests(list, ctx, vis, lang, *stake, Some((*mults, *pick)), sel, t),
            Phase::Double { win } => fortune::draw_double(list, ctx, vis, lang, self.run_bank_if_won(), *win, t),
        }
    }

    pub(super) fn draw_witch(&self, ctx: &Ctx, list: &mut DrawList, sel: usize, t: f32) {
        let lang = &self.lang;
        let rupees = self.world.player.rupees;
        let mut infos: Vec<menus::OfferInfo> = self.witch_offer.iter().map(|p| witch::info(&self.vis, lang, p, rupees)).collect();
        // 1.5.2 : sur la potion choisie : le mini-boss de la carte la rembourse
        if let Some(i) = infos.get_mut(sel).filter(|_| self.world.guest_ahead()) {
            i.desc = format!("{}\n{}", i.desc, crate::hud::hl_new(&self.guest_text("ui.witch.refund")));
        }
        infos.push(menus::OfferInfo {
            icon: self.vis.potions[3],
            name: lang.get("ui.witch.none").to_string(),
            tag: String::new(),
            is_new: false,
            desc: lang.get("ui.witch.none_desc").to_string(),
            level: 0,
            max: 0,
            evo: Vec::new(),
            evo_label: String::new(),
            keep: false,
            fusion: 0,
            clash: String::new(),
            note: String::new(),
            prio: false,
            boosts: Vec::new(),
            stats: Vec::new(),
        });
        let sub = lang.get("ui.witch.sub").replace("{n}", &rupees.to_string());
        menus::draw_cards(list, ctx, &self.world, &self.vis, lang, (lang.get("ui.witch.title"), &sub, WITCH), &infos, sel, t);
    }

    /// PNJ dans le monde (apres les objets au sol) : ombre, sprite et bulle « ! » qui sautille.
    pub(super) fn draw_npcs(&self, ctx: &Ctx, list: &mut DrawList, lo: Vec2, hi: Vec2) {
        let atlas = &ctx.atlas;
        let white = &self.vis.white;
        let rt = ctx.real_time as f32;
        let shadow = atlas.frame(self.vis.shadow, 0.0);
        for n in &self.world.npcs {
            if n.pos.x < lo.x || n.pos.y < lo.y || n.pos.x > hi.x || n.pos.y > hi.y {
                continue;
            }
            let anim = match n.kind {
                NpcKind::Fortune => self.vis.npc_fortune,
                NpcKind::Witch => self.vis.npc_witch,
                NpcKind::Merchant => self.vis.npc_merchant,
                NpcKind::Morshu => self.vis.npc_morshu,
            };
            let a = (n.t / 0.4).min(1.0);
            // la sorciere clignote pendant ses 5 dernieres secondes
            if n.life - n.t < 5.0 && (rt * 8.0).fract() < 0.35 {
                continue;
            }
            // marchand : un cercle dore qui pulse a ses pieds, pour qu'on le remarque
            if n.kind == NpcKind::Merchant {
                let p = 0.5 + 0.5 * (rt * 5.0).sin();
                list.set(Space::World, Blend::Add);
                list.frame(shadow, n.pos, &Params::default().scale(Vec2::new(3.5 + p, 1.8 + p * 0.5)).flash([GOLD[0], GOLD[1], GOLD[2]], 1.0).color([1.0, 1.0, 1.0, (0.35 + 0.3 * p) * a]));
                list.set(Space::World, Blend::Alpha);
            }
            list.frame(shadow, n.pos, &Params::default().scale(Vec2::new(2.0, 1.0)).color([1.0, 1.0, 1.0, 0.55 * a]));
            let f = atlas.frame(anim, rt);
            list.frame(f, n.pos, &Params::default().color([1.0, 1.0, 1.0, a]));
            if n.kind == NpcKind::Fortune {
                fortune::draw_table(list, &self.vis, n.pos + Vec2::new(0.0, 1.0), 1.0, fortune::PURPLE);
            }
            let bob = (2.0 * (rt * 4.0).sin()).round();
            let top = (n.pos - Vec2::new(0.0, f.h as f32 + 9.0 + bob)).round();
            crate::hud::bubble(list, white, top, 1.0, a);
        }
    }

    /// Fleches vers les PNJ hors champ ; temps restant de la sorciere quand elle est visible.
    pub(super) fn draw_npc_markers(&self, ctx: &Ctx, list: &mut DrawList, cam: Vec2, over: &[(Vec2, Vec2)]) {
        let view = ctx.view;
        let font = ctx.atlas.font("main");
        let blink = (ctx.real_time * 3.0).fract() < 0.65;
        for n in &self.world.npcs {
            // pas encore apparu (arrivee du heros, roulette) : ni fleche ni compte a rebours
            if n.t < 0.4 {
                continue;
            }
            let ui = self.to_ui(n.pos, cam, view);
            let col = match n.kind {
                NpcKind::Witch => WITCH,
                NpcKind::Merchant => GOLD,
                NpcKind::Morshu => MORSHU,
                NpcKind::Fortune => fortune::PURPLE,
            };
            match Self::edge_point(view, ui) {
                Some((c, d)) => self.edge_arrow(ctx, list, over, c, d, col, true),
                None if n.kind != NpcKind::Fortune => {
                    let s = format!("{}s", (n.life - n.t).ceil() as i32);
                    // marchand : au-dessus de sa bulle (sous lui, il toucherait la barre de vie du heros voisin)
                    let off = if n.kind == NpcKind::Merchant { Vec2::new(0.0, -(17.0 + 9.0 + 9.0) * self.view_zoom - 14.0) } else { Vec2::new(0.0, 6.0) };
                    crate::hud::text(list, font, &s, ui + off, 1.0, with_alpha(col, if blink { 1.0 } else { 0.7 }), engine::draw::Align::Center);
                }
                None => {}
            }
        }
    }

    /// Potion bue : la fiole monte au-dessus de Link, se penche, des bulles de sa couleur montent.
    pub(super) fn draw_drink(&self, ctx: &Ctx, list: &mut DrawList, ui: Vec2) {
        let Some((c, t0)) = self.drink else { return };
        let age = (ctx.real_time - t0) as f32;
        if age >= DRINK_TIME {
            return;
        }
        let white = &self.vis.white;
        list.set(Space::Ui, Blend::Alpha);
        let rise = (age / 0.3).min(1.0);
        let tilt = ((age - 0.3) / 0.4).clamp(0.0, 1.0) * 2.0;
        let fade = 1.0 - ((age - 1.0) / 0.4).clamp(0.0, 1.0);
        let f = ctx.atlas.frame(self.vis.potions[c], 0.0);
        let at = (ui - Vec2::new(0.0, 16.0 + 10.0 * rise)).round();
        list.frame(f, at, &Params::default().rot(-tilt).scale(Vec2::splat(2.0)).color([1.0, 1.0, 1.0, fade]));
        list.set(Space::Ui, Blend::Add);
        let col = POTION_COLORS[c];
        for k in 0..10 {
            let ph = (age * 1.2 + k as f32 * 0.29).fract();
            let x = ((k as f32 * 2.3).sin() * 12.0).round();
            let q = ui + Vec2::new(x, 4.0 - ph * 34.0);
            let s = if k % 3 == 0 { 2.0 } else { 1.0 };
            list.rect(white, q.round(), Vec2::splat(s), with_alpha(col, (1.0 - ph) * fade));
        }
        list.set(Space::Ui, Blend::Alpha);
    }
}
