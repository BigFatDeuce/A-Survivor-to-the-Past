//! 1.5.1 : bonus du joueur qui ont un maximum (`RulesDef::caps`) : « +35 / 50 % » sur une jauge qui se remplit (rouge sous
//! zero, verte au-dessus, bleue au maximum), le nom dans la couleur de la caracteristique. En tableau dans la pause et a la
//! page Stats des Preparatifs ; en colonnes autour des cartes a choisir, ou la carte visee montre ce qu'elle changerait. Sans
//! maximum (coeurs, armure, regeneration) : leur montant seul, sans jauge.
use crate::hud::{frame_rect, mid_y, one_line, stat_col, tag, text, BACK, C_GAIN, C_LESS, C_OVER, GOLD};
use crate::lang::Lang;
use crate::meta::stat_good;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, WHITE};
use engine::gfx::DrawList;
use engine::Vec2;
use sim::defs::{RulesDef, Stat};
use sim::upgrades::Bonus;

/// Ordre d'affichage : ce qui sert aux armes, puis au heros.
pub const WEAPON: [Stat; 6] = [Stat::Might, Stat::Area, Stat::Cooldown, Stat::Amount, Stat::Speed, Stat::Duration];
pub const HERO: [Stat; 5] = [Stat::Luck, Stat::Magnet, Stat::Growth, Stat::MoveSpeed, Stat::DashCooldown];
/// Sans maximum : un petit dessin et le montant.
const PLAIN: [Stat; 3] = [Stat::MaxHp, Stat::Armor, Stat::Regen];

/// Case d'une colonne : le nom, et la jauge dessous (moins haute, un jambage ou un accent toucherait la ligne voisine).
pub const CELL: Vec2 = Vec2::new(102.0, 31.0);
const GAUGE_H: f32 = 13.0;
/// Tableau : marge de chaque cote, et hauteur des bonus sans maximum quand le nom est au-dessus du montant.
const PAD: f32 = 8.0;
const STACK: f32 = 30.0;
/// Ecart de deux lignes au plus serre : rien ne se touche.
const PITCH: f32 = 15.0;

const SOFT: Color = rgb(200, 200, 230);
/// Les trois couleurs d'une jauge : sous zero, au-dessus, au maximum (l'ecran les eclaircit) ; cadre et « MAX » de la pleine.
const NEGATIVE: Color = rgb(166, 11, 11);
const POSITIVE: Color = rgb(9, 98, 20);
const FULL: Color = rgb(9, 44, 213);
const FULL_LIGHT: Color = rgb(150, 200, 255);
/// Ce que la carte visee ajouterait (clignote) ; ce qu'elle retirerait est en rouge.
const GAIN: Color = rgb(175, 255, 160);

/// 1.5.2 : hauteur du titre d'un cadre et de son trait, jusqu'a la premiere ligne.
pub const HEAD: f32 = 24.0;

/// Cadre de la pause (bonus, reliques) : son titre au milieu, `more` en plus pale a sa suite, puis un trait.
pub fn panel(list: &mut DrawList, ctx: &Ctx, title: &str, more: &str, p: Vec2, s: Vec2) {
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    list.rect(white, p, s, BACK);
    frame_rect(list, white, p, s, with_alpha(GOLD, 0.6));
    let gap = if more.is_empty() { 0.0 } else { 8.0 };
    let w = main.measure(title) as f32 + gap + main.measure(more) as f32;
    let at = Vec2::new((p.x + (s.x - w) * 0.5).round(), p.y + 3.0);
    let tw = text(list, main, title, at, 1.0, GOLD, Align::Left);
    if !more.is_empty() {
        text(list, main, more, at + Vec2::new(tw + gap, 0.0), 1.0, with_alpha(SOFT, 0.75), Align::Left);
    }
    list.rect(white, p + Vec2::new(8.0, 19.0), Vec2::new(s.x - 16.0, 1.0), with_alpha(GOLD, 0.45));
}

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

/// Valeur montree au joueur (coeurs, pourcentage...) et son unite : comme dans les descriptions.
fn shown(s: Stat, v: f32) -> (f32, &'static str) {
    match s {
        Stat::MaxHp => (v / 10.0, ""),
        Stat::Armor | Stat::Amount | Stat::Regen => (v, ""),
        _ => ((v * 100.0).round(), " %"),
    }
}

/// « +35 », « -4 », « +0.25 », « 0 » : des decimales (deux au plus) seulement si elles comptent.
fn signed(v: f32) -> String {
    let v = (v * 100.0).round() / 100.0;
    if v == 0.0 {
        "0".into()
    } else {
        format!("{v:+}")
    }
}

/// Dessins des caracteristiques sans maximum, 9 x 8 pixels : coeur, bouclier, coeur vert a croix (se soigne avec le temps).
const MARK: Vec2 = Vec2::new(9.0, 8.0);
fn mark(list: &mut DrawList, ctx: &Ctx, s: Stat, at: Vec2, a: f32) {
    const HEART: [&str; 8] = [".###.###.", "#owo#ooo#", "#wooooox#", "#oooooox#", ".#ooooo#.", "..#oox#..", "...#x#...", "....#...."];
    const SHIELD: [&str; 8] = ["#########", "#wwwwoox#", "#wwwwoox#", "#wwwwoox#", "#wwwwoox#", ".#wwwox#.", "..#wwo#..", "...###..."];
    const CARE: [&str; 8] = [".###.###.", "#ooo#ooo#", "#oooWoox#", "#ooWWWox#", ".#ooWoo#.", "..#oox#..", "...#x#...", "....#...."];
    // clair, plein, ombre (l'ecran les eclaircit)
    let (rows, ink) = match s {
        Stat::Armor => (SHIELD, [rgb(150, 172, 206), rgb(62, 88, 134), rgb(26, 40, 74)]),
        Stat::Regen => (CARE, [WHITE, rgb(7, 124, 14), rgb(1, 56, 5)]),
        _ => (HEART, [rgb(255, 104, 104), rgb(207, 5, 8), rgb(92, 1, 4)]),
    };
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let c = match c {
                '#' => rgb(1, 0, 4),
                'w' => ink[0],
                'W' => WHITE,
                'o' => ink[1],
                'x' => ink[2],
                _ => continue,
            };
            list.rect(&ctx.atlas.white, at + Vec2::new(x as f32, y as f32), Vec2::ONE, with_alpha(c, a));
        }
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

    /// 1.5.3 : toutes, sans maximum comprises, en deux colonnes egales (roulette de « Tentez votre chance »).
    pub fn sides(&self) -> [Vec<Stat>; 2] {
        let mut left = [self.all(), PLAIN.to_vec()].concat();
        let right = left.split_off(left.len().div_ceil(2));
        [left, right]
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
            let code = if !stat_good(s, to - now) { C_LESS } else if self.rules.maxed(s, now) { C_OVER } else { C_GAIN };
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
    /// « MAX » s'il y a la place. `mid` : « total / maximum » au milieu, sinon contre la droite.
    #[allow(clippy::too_many_arguments)]
    fn gauge(&self, list: &mut DrawList, ctx: &Ctx, s: Stat, p: Vec2, w: f32, a: f32, mid: bool) {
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
        let (value, word) = (self.value(s), self.lang.get("ui.max"));
        let (tw, ww) = (main.measure(&value) as f32, main.measure(word) as f32);
        let word = (max && 4.0 + ww + 6.0 + tw + 4.0 <= w).then_some(word);
        // au milieu : « MAX » et la valeur ensemble
        let right = if mid { ((w + tw + word.map_or(0.0, |_| ww + 6.0)) * 0.5).round() } else { w - 4.0 };
        text(list, main, &value, Vec2::new(p.x + right, y), 1.0, with_alpha(color, a), Align::Right);
        if let Some(word) = word {
            let x = if mid { right - tw - 6.0 - ww } else { 4.0 };
            text(list, main, word, Vec2::new(p.x + x, y), 1.0, with_alpha(FULL_LIGHT, a), Align::Left);
        }
    }

    fn names_w(&self, ctx: &Ctx) -> f32 {
        let main = ctx.atlas.font("main");
        self.all().iter().map(|&s| main.measure(self.name(s))).max().unwrap_or(0) as f32
    }

    /// Montant d'une caracteristique sans maximum, avec ce qui est vise : or s'il monte, rouge s'il baisse ou reste sous zero.
    fn amount(&self, s: Stat) -> (String, Color, bool) {
        let (now, to) = self.change(s);
        let c = if to < now || to < 0.0 { crate::hub::RED } else if to > now { GOLD } else if to == 0.0 { SOFT } else { WHITE };
        (signed(shown(s, to).0), c, to != now)
    }

    /// Sans maximum, a la place d'une jauge : le dessin, puis « +2 ▶ +3 » ; regeneration en coeurs par minute, comme les rouleaux.
    fn plain(&self, list: &mut DrawList, ctx: &Ctx, s: Stat, p: Vec2, w: f32, a: f32) {
        let main = ctx.atlas.font("main");
        let (now, to) = self.change(s);
        let (k, unit) = if s == Stat::Regen { (6.0, "/min") } else { (1.0, "") };
        let show = |v: f32| signed(shown(s, v).0 * k);
        let c = if to < 0.0 { crate::hub::RED } else if to == 0.0 && to == now { SOFT } else { WHITE };
        let label = if to == now { show(now) } else { format!("{} ▶ {}", show(now), tag(if to > now { C_GAIN } else { C_LESS }, &show(to))) };
        mark(list, ctx, s, p + Vec2::new(3.0, 3.0), a);
        text(list, main, &format!("{label}{unit}"), Vec2::new(p.x + w - 4.0, mid_y(main, p.y, GAUGE_H, 1.0)), 1.0, with_alpha(c, a), Align::Right);
    }

    /// Case de plus au bas d'une colonne : les caracteristiques sans maximum, un dessin et le montant dessous ; celles que l'objet
    /// vise change sont encadrees et montrent leur nouveau total.
    pub fn amounts(&self, list: &mut DrawList, ctx: &Ctx, p: Vec2, a: f32) {
        let white = &ctx.atlas.white;
        let main = ctx.atlas.font("main");
        list.rect(white, p, CELL, with_alpha(BACK, 0.88 * a));
        let s = Vec2::new(CELL.x / PLAIN.len() as f32, CELL.y);
        for (k, stat) in PLAIN.into_iter().enumerate() {
            let q = p + Vec2::new(k as f32 * s.x, 0.0);
            let (label, c, hot) = self.amount(stat);
            if hot {
                list.rect(white, q, s, [1.0, 0.85, 0.3, 0.14 * a]);
                frame_rect(list, white, q, s, with_alpha(GOLD, 0.9 * a));
            }
            mark(list, ctx, stat, Vec2::new(q.x + ((s.x - MARK.x) * 0.5).round(), q.y + 5.0), a);
            text(list, main, &label, Vec2::new(q.x + s.x * 0.5, q.y + 13.0), 1.0, with_alpha(c, a), Align::Center);
        }
    }

    /// Les memes sur une ligne qui finit en `right` (ecran etroit : la colonne prend toute la hauteur).
    pub fn amounts_line(&self, list: &mut DrawList, ctx: &Ctx, right: Vec2, a: f32) {
        let main = ctx.atlas.font("main");
        let mut x = right.x;
        for stat in PLAIN.into_iter().rev() {
            let (label, c, _) = self.amount(stat);
            x -= text(list, main, &label, Vec2::new(x, right.y), 1.0, with_alpha(c, a), Align::Right) + 3.0 + MARK.x;
            mark(list, ctx, stat, Vec2::new(x, right.y + 4.0), a);
            x -= 9.0;
        }
    }

    /// Tableau dans le cadre `p`, `s` : titre (`head`, « actuel / max »), une ligne « nom, jauge » par bonus, aussi espacees que la
    /// hauteur le permet, et les bonus sans maximum cote a cote dessous.
    pub fn table(&self, list: &mut DrawList, ctx: &Ctx, head: &str, p: Vec2, s: Vec2) {
        let main = ctx.atlas.font("main");
        panel(list, ctx, head, self.lang.get("ui.caps.head"), p, s);
        let stats = self.all();
        let n = stats.len() as f32;
        let inner = s.x - 2.0 * PAD;
        // bonus sans maximum : le nom, le montant dessous ; les montants seuls si les noms ne tiennent pas cote a cote
        let tail: Vec<(Stat, String, Color)> = PLAIN.iter().map(|&k| (k, self.amount(k))).map(|(k, (l, c, _))| (k, l, c)).collect();
        let vw = |l: &str| MARK.x + 4.0 + main.measure(l) as f32;
        let stack: Vec<f32> = tail.iter().map(|(k, l, _)| vw(l).max(main.measure(self.name(*k)) as f32)).collect();
        let names = stack.iter().sum::<f32>() + 6.0 * (stack.len() - 1) as f32 <= s.x - 8.0;
        let cells = if names { stack } else { tail.iter().map(|(_, l, _)| vw(l)).collect() };
        let room = s.y - HEAD - 1.0;
        let pitch = ((room - STACK) / n).floor().clamp(PITCH, 20.0);
        let top = p.y + HEAD + ((room - pitch * n - STACK) * 0.5).floor().max(0.0);
        let gauge = (inner - self.names_w(ctx) - 8.0).clamp(63.0, 200.0);
        let gx = (p.x + s.x - PAD - gauge).round();
        for (k, &stat) in stats.iter().enumerate() {
            let y = top + k as f32 * pitch;
            let name = one_line(main, self.name(stat), gx - p.x - PAD - 2.0);
            // lignes serrees : une capitale accentuee (« Área ») toucherait le nom du dessus
            let dy = if pitch < 16.0 && name.starts_with(['Á', 'À', 'É', 'È', 'Ü', 'Ä', 'Ö']) { 1.0 } else { 0.0 };
            text(list, main, &name, Vec2::new(p.x + PAD, mid_y(main, y, GAUGE_H, 1.0) + dy), 1.0, Self::ink(stat), Align::Left);
            self.gauge(list, ctx, stat, Vec2::new(gx, y), gauge, 1.0, true);
        }
        // la place qui reste, partagee entre les cases
        let side = if names { 4.0 } else { PAD };
        let gap = (s.x - 2.0 * side - cells.iter().sum::<f32>()) / cells.len() as f32;
        let y = mid_y(main, top + n * pitch, GAUGE_H, 1.0) + 1.0;
        let mut x = p.x + side + gap * 0.5;
        for ((stat, label, c), w) in tail.iter().zip(&cells) {
            let vy = y + if names { STACK - GAUGE_H - 1.0 } else { 6.0 };
            if names {
                text(list, main, self.name(*stat), Vec2::new((x + w * 0.5).round(), y), 1.0, Self::ink(*stat), Align::Center);
            }
            let at = (x + (w - vw(label)) * 0.5).round();
            mark(list, ctx, *stat, Vec2::new(at, vy + 4.0), 1.0);
            text(list, main, label, Vec2::new(at + MARK.x + 4.0, vy), 1.0, *c, Align::Left);
            x += w + gap;
        }
    }

    /// Une caracteristique sur une ligne, sans jauge : nom a gauche, total a droite (petit ecran).
    pub fn line(&self, list: &mut DrawList, ctx: &Ctx, s: Stat, p: Vec2, w: f32) {
        let main = ctx.atlas.font("main");
        let value = self.value(s);
        let c = if self.change(s).1 == 0.0 { SOFT } else { WHITE };
        let vw = text(list, main, &value, Vec2::new(p.x + w, p.y), 1.0, c, Align::Right);
        text(list, main, &one_line(main, self.name(s), w - vw - 4.0), p, 1.0, Self::ink(s), Align::Left);
    }

    /// Hauteur du plus petit tableau lisible.
    pub fn least(&self) -> f32 {
        HEAD + 1.0 + STACK + PITCH * self.all().len() as f32
    }

    /// Page Stats des Preparatifs : le meme tableau en grand entre `top` et `bottom`, et ce que devient un bonus de trop.
    pub fn page(&self, list: &mut DrawList, ctx: &Ctx, top: f32, bottom: f32) {
        let main = ctx.atlas.font("main");
        let w = (ctx.view.x - 32.0).min(420.0);
        let note = 20.0;
        let h = (HEAD + 1.0 + STACK + 19.0 * self.all().len() as f32).min(bottom - top - note).floor();
        let p = Vec2::new(((ctx.view.x - w) * 0.5).round(), (top + (bottom - top - h - note) * 0.5).round());
        self.table(list, ctx, self.lang.get("ui.stats.start"), p, Vec2::new(w, h));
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
            if self.rules.cap(stat).is_some() {
                self.gauge(list, ctx, stat, q + Vec2::new(2.0, 15.0), CELL.x - 4.0, a, false);
            } else {
                self.plain(list, ctx, stat, q + Vec2::new(2.0, 15.0), CELL.x - 4.0, a);
            }
            if hot {
                frame_rect(list, white, q, CELL, with_alpha(GOLD, 0.9 * a));
            }
        }
    }
}
