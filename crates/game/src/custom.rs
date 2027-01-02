//! 1.5.1 : Personnalisation : lots de statistiques et armes de depart, achetes une fois puis donnes a n'importe quel personnage,
//! et une aura par personnage. Les definitions (`data/characters`) ne changent jamais : `worn` rend le personnage tel que le
//! joueur l'a modifie, et la partie recoit `RunMods::own_stats` et `own_weapon` (`dress`).
use crate::chars;
use crate::figbuy::Goods;
use crate::hub::{Row, DIMMED, GREEN, RED};
use crate::hud::GOLD;
use crate::lang::Lang;
use crate::meta::{Meta, StatSet};
use crate::profile::Profile;
use crate::visuals::Vis;
use engine::assets::Atlas;
use sim::defs::{CharacterDef, Content};
use sim::mods::RunMods;
use sim::upgrades::Bonus;
use std::borrow::Cow;

pub const TABS: [&str; 3] = ["ui.custom.stats", "ui.char_weapon", "ui.auras"];
pub const STATS: usize = 0;
pub const WEAPON: usize = 1;
pub const AURA: usize = 2;

/// Ce que le joueur est en train de donner a ses personnages (grille ouverte depuis le menu).
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub tab: usize,
    /// Lot, arme ou aura (vide : aucune aura).
    pub id: String,
    /// Ligne du menu au retour.
    pub sel: usize,
}

/// Armes de depart proposees : toutes, sauf les fusions.
pub fn weapons(content: &Content) -> Vec<usize> {
    (0..content.weapons.len()).filter(|&k| !content.weapons[k].evolved).collect()
}

fn set_of<'a>(meta: &'a Meta, p: &Profile, char: &str) -> Option<&'a StatSet> {
    let id = p.char_stats.get(char).filter(|id| p.stat_sets.contains(*id))?;
    meta.custom.stats.iter().find(|s| s.id == *id)
}

fn weapon_of<'a>(content: &Content, p: &'a Profile, char: &str) -> Option<&'a String> {
    let ok = |w: &&String| p.start_weapons.contains(*w) && content.weapon_index(w).is_some_and(|k| !content.weapons[k as usize].evolved);
    p.char_weapons.get(char).filter(ok)
}

/// Personnage tel que le joueur l'a modifie ; `fit` : avec en plus ce qu'il s'apprete a lui donner.
pub fn worn<'a>(content: &'a Content, meta: &Meta, p: &Profile, id: &str, fit: Option<&Fit>) -> Cow<'a, CharacterDef> {
    let mut def = Cow::Borrowed(&content.characters[id]);
    let trying = |tab: usize| fit.filter(|f| f.tab == tab).map(|f| &f.id);
    let set = trying(STATS).and_then(|f| meta.custom.stats.iter().find(|s| s.id == *f)).or_else(|| set_of(meta, p, id));
    if let Some(s) = set {
        def.to_mut().stats = s.stats.clone();
    }
    if let Some(w) = trying(WEAPON).or_else(|| weapon_of(content, p, id)) {
        def.to_mut().weapon = w.clone();
    }
    def
}

/// Nom du lot porte par ce personnage.
pub fn set_name(lang: &Lang, meta: &Meta, p: &Profile, char: &str) -> Option<String> {
    set_of(meta, p, char).map(|s| lang.get(&format!("custom.{}", s.id)).to_string())
}

/// Le joueur a change l'arme de depart de ce personnage.
pub fn rearmed(content: &Content, p: &Profile, char: &str) -> bool {
    weapon_of(content, p, char).is_some()
}

/// Aura d'un personnage : la sienne, sinon celle de tous.
pub fn aura_id<'a>(p: &'a Profile, char: &str) -> &'a str {
    p.auras.get(char).unwrap_or(&p.aura)
}

pub fn aura(p: &Profile, char: &str) -> Option<usize> {
    crate::aura::find(aura_id(p, char))
}

/// Partie avec ce personnage : ses modifications.
pub fn dress(content: &Content, meta: &Meta, p: &Profile, char: &str, m: &mut RunMods) {
    m.own_stats = set_of(meta, p, char).map(|s| s.stats.clone());
    m.own_weapon = weapon_of(content, p, char).cloned();
}

/// Bonus au debut d'une partie de `char` avec ces modificateurs (page Stats des Preparatifs).
pub fn start_bonus(content: &Content, char: &str, m: &RunMods) -> Bonus {
    let own = m.own_stats.as_deref().or_else(|| content.characters.get(char).map(|c| &c.stats[..]));
    Bonus::start(own.unwrap_or(&[]), m)
}

/// Verification d'une partie : un des lots du jeu, une arme qui se donne.
pub fn possible(content: &Content, meta: &Meta, m: &RunMods) -> bool {
    m.own_stats.as_ref().is_none_or(|s| meta.custom.stats.iter().any(|x| x.stats == *s))
        && m.own_weapon.as_ref().is_none_or(|w| content.weapon_index(w).is_some_and(|k| !content.weapons[k as usize].evolved))
}

/// Ce personnage porte-t-il deja cet element ?
pub fn wears(content: &Content, p: &Profile, fit: &Fit, char: &str) -> bool {
    match fit.tab {
        STATS => p.char_stats.get(char) == Some(&fit.id),
        WEAPON => *p.char_weapons.get(char).unwrap_or(&content.characters[char].weapon) == fit.id,
        _ => aura_id(p, char) == fit.id,
    }
}

/// Donne l'element a ce personnage (vrai), ou le lui reprend : il retrouve ce qu'il avait a l'origine (faux). None : rien a
/// changer (sa propre arme de depart, aucune aura a enlever).
pub fn toggle(content: &Content, p: &mut Profile, fit: &Fit, char: &str) -> Option<bool> {
    let on = wears(content, p, fit, char);
    let give = |m: &mut std::collections::BTreeMap<String, String>| match on {
        true => m.remove(char).map(|_| false),
        false => {
            m.insert(char.to_string(), fit.id.clone());
            Some(true)
        }
    };
    match fit.tab {
        STATS => give(&mut p.char_stats),
        // son arme d'origine : il la retrouve
        WEAPON if content.characters[char].weapon == fit.id => p.char_weapons.remove(char).map(|_| true),
        WEAPON => give(&mut p.char_weapons),
        _ if !on => {
            p.auras.remove(char);
            if p.aura != fit.id {
                p.auras.insert(char.to_string(), fit.id.clone());
            }
            Some(true)
        }
        _ => {
            p.auras.remove(char);
            if aura_id(p, char) == fit.id {
                if fit.id.is_empty() {
                    return None;
                }
                p.auras.insert(char.to_string(), String::new());
            }
            Some(false)
        }
    }
}

/// Porte, sans rien a enlever : sa propre arme, aucune aura.
pub fn fixed(content: &Content, p: &Profile, fit: &Fit, char: &str) -> bool {
    match fit.tab {
        STATS => false,
        WEAPON => content.characters[char].weapon == fit.id && !p.char_weapons.contains_key(char),
        _ => fit.id.is_empty() && p.aura.is_empty(),
    }
}

pub fn fit_name(lang: &Lang, fit: &Fit) -> String {
    match (fit.tab, crate::aura::find(&fit.id)) {
        (STATS, _) => lang.get(&format!("custom.{}", fit.id)).to_string(),
        (WEAPON, _) => lang.get(&format!("weapon.{}.name", fit.id)).to_string(),
        (_, Some(k)) => crate::aura::name(lang, k),
        _ => lang.get("ui.custom.no_aura").to_string(),
    }
}

/// Aura gagnee suivante (ou precedente) pour ce personnage seulement, « Aucune » comprise.
pub fn next_aura(p: &mut Profile, stages: &[String], char: &str, next: bool) {
    let all: Vec<&str> = std::iter::once("").chain((0..crate::aura::count(p) - 1).filter(|&k| crate::aura::open(k, p, stages)).map(crate::aura::id)).collect();
    let at = all.iter().position(|a| *a == aura_id(p, char)).unwrap_or(0);
    let id = all[(at + if next { 1 } else { all.len() - 1 }) % all.len()];
    p.auras.remove(char);
    if p.aura != id {
        p.auras.insert(char.to_string(), id.to_string());
    }
}

/// Aura pour tous les personnages.
pub fn aura_for_all(p: &mut Profile, id: &str) {
    p.aura = id.to_string();
    p.auras.clear();
}

/// « Donne a : Link, Mario, Zelda +4 », ou rien.
pub fn given(content: &Content, lang: &Lang, p: &Profile, tab: usize, id: &str) -> Option<String> {
    let map = match tab {
        STATS => &p.char_stats,
        WEAPON => &p.char_weapons,
        _ => &p.auras,
    };
    let mut names: Vec<String> = Vec::new();
    if tab == AURA && !id.is_empty() && p.aura == id {
        // ceux qui ont la leur ne l'ont pas
        let others = map.iter().filter(|(c, v)| *v != id && content.characters.contains_key(*c)).count();
        names.push(if others == 0 { lang.get("ui.custom.everyone").to_string() } else { lang.get("ui.custom.except").replace("{n}", &others.to_string()) });
    }
    names.extend(map.iter().filter(|(c, v)| *v == id && content.characters.contains_key(*c)).map(|(c, _)| chars::name(lang, c)));
    let more = names.len().saturating_sub(3);
    names.truncate(3);
    let list = names.join(", ") + &if more > 0 { format!(" +{more}") } else { String::new() };
    (!list.is_empty()).then(|| lang.get("ui.custom.given").replace("{s}", &crate::hud::hl(&list)))
}

/// Ligne du menu : son element, s'il est achete, et le mini-boss a vaincre avant.
pub struct Item<'a> {
    pub id: &'a str,
    pub owned: bool,
    pub boss: Option<&'a str>,
}

pub fn item<'a>(content: &'a Content, meta: &'a Meta, p: &Profile, tab: usize, k: usize) -> Option<Item<'a>> {
    if tab == STATS {
        return meta.custom.stats.get(k).map(|s| Item { id: &s.id, owned: p.stat_sets.contains(&s.id), boss: None });
    }
    let w = *weapons(content).get(k)?;
    let id = &content.weapon_ids[w];
    let boss = content.weapons[w].unlock.as_deref().filter(|_| !p.weapons.contains(id));
    Some(Item { id, owned: p.start_weapons.contains(id), boss })
}

/// Achat ; faux : deja a lui, ferme, ou trop cher.
pub fn buy(content: &Content, meta: &Meta, p: &mut Profile, tab: usize, k: usize) -> bool {
    let price = meta.custom.price;
    let Some(it) = item(content, meta, p, tab, k).filter(|i| !i.owned && i.boss.is_none() && p.rupees >= price) else { return false };
    let id = it.id.to_string();
    p.rupees -= price;
    if tab == STATS { &mut p.stat_sets } else { &mut p.start_weapons }.insert(id)
}

/// Nombre de lignes d'un onglet (pas celui des auras).
pub fn count(content: &Content, meta: &Meta, tab: usize) -> usize {
    if tab == STATS { meta.custom.stats.len() } else { weapons(content).len() }
}

/// Dessin et nom de l'element `k` d'un onglet.
fn look(content: &Content, meta: &Meta, (vis, atlas): (&Vis, &Atlas), lang: &Lang, tab: usize, k: usize) -> (Option<engine::assets::AnimId>, String) {
    if tab == STATS {
        let set = &meta.custom.stats[k];
        let kind = content.enemy_ids.iter().position(|e| *e == set.id);
        let icon = match &set.icon {
            Some((sprite, anim)) => atlas.find(sprite, anim),
            None => kind.map(|e| vis.enemies[e].pick(sim::horde::FACE_DOWN, 0.0, false).0),
        };
        return (icon, lang.get(&format!("custom.{}", set.id)).to_string());
    }
    let w = weapons(content)[k];
    (Some(vis.weapons[w].icon), lang.get(&format!("weapon.{}.name", content.weapon_ids[w])).to_string())
}

/// Fenetre d'achat : l'element, avec toutes ses statistiques (arme : celles de son premier niveau).
pub fn goods(content: &Content, meta: &Meta, art: (&Vis, &Atlas), p: &Profile, lang: &Lang, tab: usize, k: usize) -> Goods {
    let (icon, name) = look(content, meta, art, lang, tab, k);
    if tab == STATS {
        let stats = meta.custom.stats[k].stats.iter().map(|&(s, v)| {
            let (n, x) = crate::menus::stat_parts(lang, s, v);
            (crate::meta::stat_mark(s, v, n), crate::meta::stat_mark(s, v, &x))
        });
        return Goods { title: lang.get("ui.custom.ask_stats").to_string(), name, icon, about: String::new(), stats: stats.collect() };
    }
    let card = crate::card::weapon(content, lang, p, weapons(content)[k]);
    let stats = card.lines.into_iter().map(|l| match l {
        crate::card::Line::Stat(n, x, _) | crate::card::Line::Text(n, x) => (n, x),
    });
    Goods { title: lang.get("ui.custom.ask_weapon").to_string(), name, icon, about: card.desc, stats: stats.collect() }
}

/// Lignes et textes d'un onglet (auras : `crate::aura`).
pub fn rows(content: &Content, meta: &Meta, art: (&Vis, &Atlas), p: &Profile, lang: &Lang, tab: usize) -> (Vec<Row>, Vec<String>) {
    let n = count(content, meta, tab);
    let price = meta.custom.price;
    let mut out = (Vec::new(), Vec::new());
    for (k, it) in (0..n).filter_map(|k| Some((k, item(content, meta, p, tab, k)?))) {
        let who = given(content, lang, p, tab, it.id);
        let closed = it.boss.is_some();
        let (icon, label) = look(content, meta, art, lang, tab, k);
        let about = if tab == STATS {
            meta.custom.stats[k].stats.iter().map(|&(s, v)| crate::menus::stat_fx(lang, s, v)).collect::<Vec<_>>().join("  ")
        } else {
            lang.get(&format!("weapon.{}.desc", it.id)).to_string()
        };
        // monstres : meme taille et meme cadrage qu'au bestiaire
        let beast = (tab == STATS && meta.custom.stats[k].icon.is_none()).then(|| content.enemy_ids.iter().position(|e| e == it.id)).flatten();
        let icon_crop = beast.zip(icon).and_then(|(e, i)| crate::records::beast_crop(it.id, content.enemies[e].radius, art.1.frame(i, 0.0)));
        out.0.push(Row {
            icon,
            icon_crop,
            icon_dim: closed,
            label,
            value: if it.owned { lang.get("ui.owned").to_string() } else { crate::scores::fmt_score(price) },
            value_color: Some(if it.owned {
                GREEN
            } else if closed {
                DIMMED
            } else if price <= p.rupees {
                GOLD
            } else {
                RED
            }),
            dim: closed,
            mark: who.is_some(),
            ..Default::default()
        });
        let next = match (it.boss, it.owned) {
            (Some(b), _) => lang.get("ui.weapon_locked_hint").replace("{a}", &crate::hud::hl(lang.get(&format!("enemy.{b}")))),
            (_, true) => who.unwrap_or_else(|| lang.get("ui.custom.choose").to_string()),
            _ => lang.get("ui.custom.buy").to_string(),
        };
        out.1.push(format!("{about}\n{next}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::defs::Stat;
    use std::collections::BTreeSet;
    use std::path::Path;

    fn load() -> (Content, Meta) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        (crate::content::load_content(&root), Meta::load(&root))
    }

    fn fit(tab: usize, id: &str) -> Fit {
        Fit { tab, id: id.into(), sel: 0 }
    }

    /// Les lots ne rendent personne plus fort : au bareme des personnages (`research/tools/char_dna.py`), autant de points en
    /// bonus qu'en malus, et pas plus que les personnages du jeu.
    #[test]
    fn stat_sets_are_as_strong_as_characters() {
        let (content, meta) = load();
        assert_eq!(meta.custom.stats.len(), 50);
        let points = |s: Stat, v: f32| match s {
            Stat::Might => 6.0 * v,
            Stat::Area => 6.5 * v,
            Stat::Cooldown => -8.0 * v,
            Stat::Duration => 2.5 * v,
            Stat::Speed => 1.2 * v,
            Stat::MoveSpeed => 4.5 * v,
            Stat::MaxHp => 0.085 * v,
            Stat::Armor => 0.2 * v,
            // bonus de chance et d'attraction baisses en 1.5.1, au meme prix
            Stat::Luck => if v > 0.0 { v / 0.75 } else { v },
            Stat::Magnet => 1.2 * if v > 0.0 { v / 0.8 } else { v },
            Stat::DashCooldown => -1.5 * v,
            Stat::Regen => 0.5 * v,
            Stat::Growth => 5.0 * v,
            _ => panic!("statistique sans bareme"),
        };
        for s in &meta.custom.stats {
            assert!(content.enemy_ids.contains(&s.id) || s.icon.is_some(), "{} : pas de dessin", s.id);
            let all: Vec<f32> = s.stats.iter().map(|&(k, v)| points(k, v)).collect();
            let (good, bad) = (all.iter().filter(|x| **x > 0.0).sum::<f32>(), -all.iter().filter(|x| **x < 0.0).sum::<f32>());
            assert!((1.15..=1.3).contains(&good) && (1.15..=1.3).contains(&bad), "{} : {good} contre {bad}", s.id);
        }
    }

    /// Ensemble, les lots couvrent toutes les paires de bonus et tous les couples bonus et malus ; chacun est unique et
    /// porte un dessin a lui.
    #[test]
    fn stat_sets_cover_every_combination() {
        let (_, meta) = load();
        let better = |&(s, v): &(Stat, f32)| (v > 0.0) != matches!(s, Stat::Cooldown | Stat::DashCooldown);
        let (mut pairs, mut trades) = (BTreeSet::new(), BTreeSet::new());
        let mut seen: Vec<&StatSet> = Vec::new();
        for set in &meta.custom.stats {
            assert!(seen.iter().all(|o| o.id != set.id && o.stats != set.stats && (o.icon.is_none() || o.icon != set.icon)), "{} : en double", set.id);
            seen.push(set);
            let (good, bad): (Vec<_>, Vec<_>) = set.stats.iter().copied().partition(better);
            for (k, g) in good.iter().enumerate() {
                pairs.extend(good[k + 1..].iter().map(|o| (g.0 as u8).min(o.0 as u8) as u32 * 100 + (g.0 as u8).max(o.0 as u8) as u32));
                trades.extend(bad.iter().map(|o| g.0 as u32 * 100 + o.0 as u32));
            }
        }
        // 13 statistiques ; la regeneration n'a pas de malus
        assert_eq!((pairs.len(), trades.len()), (13 * 12 / 2, 13 * 12 - 12));
    }

    #[test]
    fn given_and_taken_back() {
        let (content, meta) = load();
        let mut p = Profile::new();
        let set = meta.custom.stats[0].clone();
        let own = content.characters["link"].clone();
        // pas achete : sans effet, meme ecrit dans le profil
        assert_eq!(toggle(&content, &mut p, &fit(STATS, &set.id), "link"), Some(true));
        toggle(&content, &mut p, &fit(WEAPON, "bow"), "link");
        assert_eq!(worn(&content, &meta, &p, "link", None).stats, own.stats);
        let mut m = RunMods::default();
        dress(&content, &meta, &p, "link", &mut m);
        assert_eq!(m, RunMods::default());
        // achete : porte, et la partie le recoit
        p.rupees = 2 * meta.custom.price;
        let bow = weapons(&content).iter().position(|&w| content.weapon_ids[w] == "bow").unwrap();
        assert!(buy(&content, &meta, &mut p, STATS, 0) && buy(&content, &meta, &mut p, WEAPON, bow));
        assert!(!buy(&content, &meta, &mut p, STATS, 0) && !buy(&content, &meta, &mut p, STATS, 1), "deja a lui, puis plus un rubis");
        assert_eq!(p.rupees, 0);
        let w = worn(&content, &meta, &p, "link", None);
        assert_eq!((w.stats.clone(), w.weapon.as_str()), (set.stats.clone(), "bow"));
        assert_eq!(worn(&content, &meta, &p, "mario", None).stats, content.characters["mario"].stats, "lui seul");
        dress(&content, &meta, &p, "link", &mut m);
        assert!(m.own_stats == Some(set.stats.clone()) && m.own_weapon.as_deref() == Some("bow") && possible(&content, &meta, &m));
        // repris : comme a l'origine
        assert_eq!(toggle(&content, &mut p, &fit(STATS, &set.id), "link"), Some(false));
        assert_eq!(toggle(&content, &mut p, &fit(WEAPON, &own.weapon), "link"), Some(true));
        assert!(fixed(&content, &p, &fit(WEAPON, &own.weapon), "link"));
        assert_eq!(toggle(&content, &mut p, &fit(WEAPON, &own.weapon), "link"), None);
        assert!(p.char_stats.is_empty() && p.char_weapons.is_empty());
        // fusion ou statistiques inventees : refusees par le verificateur
        let m = RunMods { own_weapon: Some("master_sword".into()), ..Default::default() };
        assert!(!possible(&content, &meta, &m));
        let m = RunMods { own_stats: Some(vec![(Stat::Might, 5.0)]), ..Default::default() };
        assert!(!possible(&content, &meta, &m));
        // arme d'un mini-boss pas encore vaincu
        p.rupees = meta.custom.price;
        let k = weapons(&content).iter().position(|&w| content.weapons[w].unlock.is_some()).unwrap();
        assert!(!buy(&content, &meta, &mut p, WEAPON, k));
        p.weapons.insert(content.weapon_ids[weapons(&content)[k]].clone());
        assert!(buy(&content, &meta, &mut p, WEAPON, k));
    }

    #[test]
    fn auras_one_after_the_other() {
        let mut p = Profile { aura: "green".into(), ..Default::default() };
        let stages = ["a", "b", "c"].map(String::from);
        for s in ["a", "c"] {
            p.stages.insert(s.into(), crate::profile::StageRecord { wins: 1, ..Default::default() });
        }
        // vert, rouge (le bleu n'est pas gagne), aucune, puis le tour recommence ; les autres gardent la leur
        let mut go = |next| {
            next_aura(&mut p, &stages, "link", next);
            assert_eq!(aura_id(&p, "mario"), "green");
            aura_id(&p, "link").to_string()
        };
        assert_eq!([go(true), go(true), go(true), go(false)], ["red", "", "green", ""]);
    }

    #[test]
    fn auras_per_character() {
        let (content, _) = load();
        let mut p = Profile::new();
        let red = fit(AURA, "red");
        assert_eq!(toggle(&content, &mut p, &fit(AURA, ""), "link"), None, "deja sans aura");
        assert_eq!(toggle(&content, &mut p, &red, "link"), Some(true));
        assert_eq!((aura_id(&p, "link"), aura_id(&p, "mario")), ("red", ""));
        // la meme pour tous, sauf un
        aura_for_all(&mut p, "blue");
        assert!(p.auras.is_empty() && aura_id(&p, "link") == "blue");
        assert_eq!(toggle(&content, &mut p, &fit(AURA, "blue"), "link"), Some(false));
        assert_eq!((aura_id(&p, "link"), aura_id(&p, "mario")), ("", "blue"));
        toggle(&content, &mut p, &red, "link");
        assert_eq!(toggle(&content, &mut p, &fit(AURA, "blue"), "link"), Some(true));
        assert!(p.auras.is_empty(), "comme tous les autres : rien a retenir");
    }

    /// Page Stats des Preparatifs : les memes totaux que la partie qui commence, avec tout ce qu'un profil peut porter.
    #[test]
    fn stats_page_matches_the_run() {
        let (content, meta) = load();
        let mut p = Profile::new();
        p.shop.extend(meta.shop.iter().map(|s| (s.id.clone(), s.max)));
        p.blessings.extend(meta.blessings.iter().map(|b| b.id.clone()));
        p.equipped = meta.relics.iter().take(4).map(|r| r.id.clone()).collect();
        p.relics.extend(p.equipped.clone());
        p.seals.extend(["seal_swarm".to_string()]);
        for (ch, own) in [("link", false), ("ganondorf", false), ("link", true)] {
            for profile in [&Profile::new(), &p] {
                let mut m = meta.run_mods(profile);
                m.own_stats = own.then(|| meta.custom.stats[0].stats.clone());
                let mut w = sim::world::World::new(content.clone(), ch, "hyrule_field", 7);
                w.set_mods(m.clone());
                assert_eq!(start_bonus(&content, ch, &m), w.bonus(), "{ch}");
            }
        }
    }

    /// Partie : les statistiques et l'arme du joueur remplacent celles du personnage, sauf l'arme sur un stage qui impose les siennes.
    #[test]
    fn run_uses_them() {
        let (content, meta) = load();
        let set = &meta.custom.stats[0];
        let m = RunMods { own_stats: Some(set.stats.clone()), own_weapon: Some("bow".into()), ..Default::default() };
        let start = |map: &str, m: Option<RunMods>| {
            let mut w = sim::world::World::new(content.clone(), "link", map, 7);
            if let Some(m) = m {
                w.set_mods(m);
            }
            let ids: Vec<String> = w.weapons.iter().map(|s| content.weapon_ids[s.id as usize].clone()).collect();
            (w.player.stats.might, w.player.max_hp, ids)
        };
        let (plain, mine) = (start("hyrule_field", Some(RunMods::default())), start("hyrule_field", Some(m.clone())));
        assert_eq!((plain.2.as_slice(), mine.2.as_slice()), (["sword".to_string()].as_slice(), ["bow".to_string()].as_slice()));
        assert_ne!((plain.0, plain.1), (mine.0, mine.1));
        assert_eq!(start("boss_rush", Some(m)).2, start("boss_rush", None).2);
    }
}
