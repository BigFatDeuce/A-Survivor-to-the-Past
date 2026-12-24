//! 1.5.1 : bonus du joueur qui ont un maximum (`RulesDef::caps`) : « +35 / 50 % » sur une jauge qui se remplit (rouge sous
//! zero, verte au-dessus, bleue au maximum), le nom dans la couleur de la caracteristique. En tableau dans la pause et a la
//! page Stats des Preparatifs ; en colonnes autour des cartes a choisir, ou la carte visee montre ce qu'elle changerait. Sans
//! maximum (coeurs, armure, regeneration) : pas montre.
use crate::hud::{frame_rect, mid_y, one_line, stat_col, tag, text, BACK, C_DAMAGE, C_HP, C_LUCK, GOLD};
use crate::lang::Lang;
use crate::meta::stat_good;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, WHITE};
use engine::gfx::DrawList;
use engine::Vec2;
use sim::defs::{RulesDef, Stat};
use sim::upgrades::Bonus;

/// Ordre d'affichage : ce qui sert aux armes, puis au heros.
pub const WEAPON: [Stat; 6] = [Stat::Might, Stat::Cooldown, Stat::Area, Stat::Amount, Stat::Speed, Stat::Duration];
pub const HERO: [Stat; 8] = [Stat::Luck, Stat::Magnet, Stat::Growth, Stat::MoveSpeed, Stat::DashCooldown, Stat::MaxHp, Stat::Armor, Stat::Regen];

/// Case d'une colonne : le nom, et la jauge dessous (moins haute, un jambage ou un accent toucherait la ligne voisine).
pub const CELL: Vec2 = Vec2::new(102.0, 31.0);
const GAUGE_H: f32 = 13.0;

const SOFT: Color = rgb(200, 200, 230);
/// Les trois couleurs d'une jauge : sous zero, au-dessus, au maximum (l'ecran les eclaircit) ; cadre et « MAX » de la pleine.
const NEGATIVE: Color = rgb(166, 11, 11);
const POSITIVE: Color = rgb(9, 98, 20);
const FULL: Color = rgb(9, 44, 213);
const FULL_LIGHT: Color = rgb(150, 200, 255);
/// Ce que la carte visee ajouterait (clignote) ; ce qu'elle retirerait est en rouge.
const GAIN: Color = rgb(175, 255, 160);

/// Nom d'une caracteristique (cle de langue).
fn stat_key(s: Stat) -> &'static str {
    match s {
        Stat::Might => "stat.might",
        Stat::Area => "stat.area",
        Stat::Cooldown => "stat.cooldown",
        Stat::Amount => "stat.amount",
        Stat::Duration => "stat.duration",
        Stat::Speed => "stat.speed",
        Stat::MoveSpeed => "stat.move_speed",
        Stat::MaxHp => "stat.max_hp",
        Stat::Armor => "stat.armor",
        Stat::Magnet => "stat.magnet",
        Stat::DashCooldown => "stat.dash_cd",
        Stat::Regen => "stat.regen",
        Stat::Luck => "stat.luck",
        Stat::Growth => "stat.growth",
    }
}

/// Valeur montree au joueur (coeurs, coeurs par minute, pourcentage...) et son unite.
fn shown(s: Stat, v: f32) -> (f32, &'static str) {
    match s {
        Stat::MaxHp => (v / 10.0, ""),
        Stat::Regen => (v * 6.0, "/min"),
        Stat::Armor | Stat::Amount => (v, ""),
        _ => ((v * 100.0).round(), " %"),
    }
}

/// « +35 », « -4 », « +1.5 », « 0 » : une decimale seulement si elle compte.
fn signed(v: f32) -> String {
    let v = (v * 10.0).round() / 10.0;
    if v == 0.0 {
        "0".into()
    } else if v.fract() == 0.0 {
        format!("{v:+.0}")
    } else {
        format!("{v:+.1}")
    }
}

/// Bonus d'un joueur, et ceux de la carte qu'il vise.
pub struct View<'a> {
    pub lang: &'a Lang,
    pub rules: &'a RulesDef,
    pub now: Bonus,
    /// Objet, relique ou potion vise : ses bonus et ses malus.
    pub item: &'a [(Stat, f32)],
}

impl View<'_> {
    /// Celles de `of` qui ont un maximum.
    pub fn capped(&self, of: &[Stat]) -> Vec<Stat> {
        of.iter().copied().filter(|&s| self.rules.cap(s).is_some()).collect()
    }

    pub fn all(&self) -> Vec<Stat> {
        [self.capped(&WEAPON), self.capped(&HERO)].concat()
    }

    /// Total de `s`, et ce qu'il deviendrait avec ce qui est vise.
    fn change(&self, s: Stat) -> (f32, f32) {
        let now = self.now.get(s);
        (now, now + self.item.iter().filter(|x| x.0 == s).map(|x| x.1).sum::<f32>())
    }

    fn name(&self, s: Stat) -> &str {
        self.lang.get(stat_key(s))
    }

    /// « Puissance : deja au maximum » : ce que l'objet vise ne ferait plus monter (None : tout ce qu'il donne sert) ; sans les
    /// noms au-dela de `room` pixels.
    pub fn full(&self, ctx: &Ctx, room: f32) -> Option<String> {
        let mut names = self.all();
        names.retain(|&s| {
            let (now, to) = self.change(s);
            stat_good(s, to - now) && self.rules.maxed(s, now)
        });
        let names: Vec<&str> = names.into_iter().map(|s| self.name(s)).collect();
        if names.is_empty() {
            return None;
        }
        let all = self.lang.get("ui.caps.full").replace("{a}", &names.join(", "));
        Some(if ctx.atlas.font("main").measure(&all) as f32 <= room { all } else { self.lang.get("ui.caps.full_short").to_string() })
    }

    /// « +35 / 50 % », et « +35 ▶ +45 / 50 % » si ce qui est vise y touche : gain en or (le vert ne se lirait pas sur la jauge),
    /// perte en rouge clair, en orange un gain qui ne compterait pas (deja au maximum).
    fn value(&self, s: Stat) -> String {
        let (now, to) = self.change(s);
        let mut t = signed(shown(s, now).0);
        if to != now {
            let code = if !stat_good(s, to - now) { C_HP } else if self.rules.maxed(s, now) { C_DAMAGE } else { C_LUCK };
            t = format!("{t} ▶ {}", tag(code, &signed(shown(s, to).0)));
        }
        if let Some(c) = self.rules.cap(s) {
            t = format!("{t} / {}", signed(shown(s, c).0).trim_start_matches('+'));
        }
        t + shown(s, to).1
    }

    /// Couleur de la caracteristique, la meme que dans les descriptions.
    fn ink(s: Stat) -> Color {
        stat_col(crate::card::stat_code(s)).unwrap_or(SOFT)
    }

    /// Jauge remplie vers le maximum, « total / maximum » par-dessus ; pleine : bleue, un reflet y passe de temps en temps, avec
    /// « MAX » s'il y a la place.
    fn gauge(&self, list: &mut DrawList, ctx: &Ctx, s: Stat, p: Vec2, w: f32, a: f32) {
        let white = &ctx.atlas.white;
        let main = ctx.atlas.font("main");
        let (now, to) = self.change(s);
        let part = |v: f32| self.rules.cap(s).map_or(0.0, |c| (v / c).clamp(-1.0, 1.0));
        let (f0, f1) = (part(now), part(to));
        let max = self.rules.maxed(s, to);
        list.rect(white, p, Vec2::new(w, GAUGE_H), [0.0, 0.0, 0.0, 0.6 * a]);
        // ce qui est deja la, puis ce qui serait gagne ou perdu
        let full = self.rules.maxed(s, now);
        let ink = if full { FULL } else if f0 < 0.0 { NEGATIVE } else { POSITIVE };
        let (keep, moved) = if f0 * f1 < 0.0 { (0.0, f1.abs()) } else { (f0.abs().min(f1.abs()), f0.abs().max(f1.abs())) };
        let x = |f: f32| (w * f).round();
        let t = ctx.real_time as f32;
        list.rect(white, p, Vec2::new(x(keep), GAUGE_H), with_alpha(ink, (if full { 0.9 + 0.08 * (t * 2.0).sin() } else { 0.9 }) * a));
        if full {
            // reflet : une bande claire traverse la jauge, puis une pause
            let at = (t * 0.3).fract() * (w + 16.0) * 2.0 - 8.0;
            for (dx, bw, k) in [(-6.0f32, 12.0, 0.05), (-3.0, 6.0, 0.08)] {
                let (l, r) = ((at + dx).round().clamp(0.0, x(keep)), (at + dx + bw).round().clamp(0.0, x(keep)));
                list.rect(white, p + Vec2::new(l, 0.0), Vec2::new(r - l, GAUGE_H), with_alpha(WHITE, k * a));
            }
        }
        if to != now {
            let beat = 0.55 + 0.25 * (t * 6.0).sin();
            list.rect(white, p + Vec2::new(x(keep), 0.0), Vec2::new(x(moved) - x(keep), GAUGE_H), with_alpha(if stat_good(s, to - now) { GAIN } else { NEGATIVE }, beat * a));
        }
        if max {
            frame_rect(list, white, p, Vec2::new(w, GAUGE_H), with_alpha(FULL_LIGHT, 0.8 * a));
        }
        let color = if f1 < 0.0 { crate::hub::RED } else if to == 0.0 && to == now { SOFT } else { WHITE };
        let y = mid_y(main, p.y, GAUGE_H, 1.0);
        let tw = text(list, main, &self.value(s), Vec2::new(p.x + w - 4.0, y), 1.0, with_alpha(color, a), Align::Right);
        let word = self.lang.get("ui.max");
        if max && p.x + 4.0 + main.measure(word) as f32 + 6.0 <= p.x + w - 4.0 - tw {
            text(list, main, word, Vec2::new(p.x + 4.0, y), 1.0, with_alpha(FULL_LIGHT, a), Align::Left);
        }
    }

    fn names_w(&self, ctx: &Ctx) -> f32 {
        let main = ctx.atlas.font("main");
        self.all().iter().map(|&s| main.measure(self.name(s))).max().unwrap_or(0) as f32
    }

    /// Lignes « nom, jauge » sous un titre (`head` a gauche, « actuel / max » a droite), dans un cadre.
    #[allow(clippy::too_many_arguments)]
    fn rows(&self, list: &mut DrawList, ctx: &Ctx, head: &str, p: Vec2, w: f32, gauge: f32, pitch: f32) -> Vec2 {
        let white = &ctx.atlas.white;
        let main = ctx.atlas.font("main");
        let stats = self.all();
        let s = Vec2::new(w, pitch * (stats.len() + 1) as f32 + 6.0);
        list.rect(white, p, s, BACK);
        frame_rect(list, white, p, s, with_alpha(GOLD, 0.6));
        let gx = p.x + w - 4.0 - gauge;
        text(list, main, head, Vec2::new(p.x + 5.0, p.y + 3.0), 1.0, GOLD, Align::Left);
        text(list, main, self.lang.get("ui.caps.head"), Vec2::new(p.x + w - 8.0, p.y + 3.0), 1.0, GOLD, Align::Right);
        for (k, &stat) in stats.iter().enumerate() {
            let y = p.y + 4.0 + (k + 1) as f32 * pitch;
            let name = one_line(main, self.name(stat), gx - p.x - 7.0);
            text(list, main, &name, Vec2::new(p.x + 5.0, mid_y(main, y, GAUGE_H, 1.0)), 1.0, Self::ink(stat), Align::Left);
            self.gauge(list, ctx, stat, Vec2::new(gx, y), gauge, 1.0);
        }
        s
    }

    /// Tableau de la pause, contre `x1`, sans depasser `x0` a gauche ni `y1` en bas (il remonte alors). Rend son cadre.
    pub fn table(&self, list: &mut DrawList, ctx: &Ctx, (x0, x1): (f32, f32), (top, y1): (f32, f32)) -> (Vec2, Vec2) {
        // la jauge garde la place de « +135 / 200 % », et de « MAX » quand l'ecran est assez large
        let names = self.names_w(ctx) + 12.0;
        let gauge = (x1 - x0 - names).clamp(63.0, 92.0);
        let w = (names + gauge).min(x1 - x0).round();
        let pitch = 16.0;
        let p = Vec2::new(x1 - w, top.min(y1 - pitch * (self.all().len() + 1) as f32 - 6.0));
        let s = self.rows(list, ctx, self.lang.get("ui.caps.title"), p, w, gauge, pitch);
        (p, s)
    }

    /// Page Stats des Preparatifs : le meme tableau en grand entre `top` et `bottom`, et ce que devient un bonus de trop.
    pub fn page(&self, list: &mut DrawList, ctx: &Ctx, top: f32, bottom: f32) {
        let main = ctx.atlas.font("main");
        let w = (ctx.view.x - 32.0).min(420.0);
        let n = (self.all().len() + 1) as f32;
        let note = 20.0;
        let pitch = ((bottom - top - note - 6.0) / n).floor().clamp(15.0, 19.0);
        let h = pitch * n + 6.0;
        let p = Vec2::new(((ctx.view.x - w) * 0.5).round(), (top + (bottom - top - h - note) * 0.5).round());
        self.rows(list, ctx, self.lang.get("ui.stats.start"), p, w, w - 12.0 - self.names_w(ctx), pitch);
        text(list, main, self.lang.get("ui.stats.over"), Vec2::new(ctx.view.x * 0.5, p.y + h + 4.0), 1.0, SOFT, Align::Center);
    }

    /// Colonne de cases (nom, jauge dessous) dont `p` est le coin haut gauche ; cadre d'or autour de ce que l'objet vise change.
    pub fn column(&self, list: &mut DrawList, ctx: &Ctx, stats: &[Stat], p: Vec2, a: f32) {
        let white = &ctx.atlas.white;
        let main = ctx.atlas.font("main");
        list.rect(white, p, Vec2::new(CELL.x, CELL.y * stats.len() as f32), with_alpha(BACK, 0.88 * a));
        for (k, &stat) in stats.iter().enumerate() {
            let q = p + Vec2::new(0.0, k as f32 * CELL.y);
            let hot = self.item.iter().any(|x| x.0 == stat && x.1 != 0.0);
            if hot {
                list.rect(white, q, CELL, [1.0, 0.85, 0.3, 0.14 * a]);
            }
            let name = one_line(main, self.name(stat), CELL.x - 5.0);
            text(list, main, &name, Vec2::new(q.x + 4.0, q.y - 1.0), 1.0, with_alpha(Self::ink(stat), a), Align::Left);
            self.gauge(list, ctx, stat, q + Vec2::new(2.0, 15.0), CELL.x - 4.0, a);
            if hot {
                frame_rect(list, white, q, CELL, with_alpha(GOLD, 0.9 * a));
            }
        }
    }
}
