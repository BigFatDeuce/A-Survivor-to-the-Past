//! Trophees (0.6.4) : les exploits du joueur, en trois rangs (bronze, argent, or). Tout est calcule
//! d'apres le profil, donc les parties deja jouees comptent.
use crate::hub::Row;
use crate::lang::Lang;
use crate::meta::Meta;
use crate::profile::Profile;
use engine::assets::Atlas;
use engine::draw::{rgb, Color};
use sim::defs::Content;

pub const TIER_KEYS: [&str; 3] = ["ui.trophy.bronze", "ui.trophy.silver", "ui.trophy.gold"];
pub const TIER_COLORS: [Color; 3] = [
    rgb(214, 140, 76),
    rgb(200, 206, 226),
    crate::hud::GOLD,
];

/// Famille de trophees : une valeur du profil et jusqu'a trois paliers (0 : pas de trophee a ce rang).
pub struct Family {
    pub id: &'static str,
    pub icon: &'static str,
    pub goals: [u64; 3],
    pub value: u64,
    /// Valeur en secondes, affichee en heures.
    pub hours: bool,
}

impl Family {
    fn new(id: &'static str, icon: &'static str, goals: [u64; 3], value: u64) -> Family {
        Family { id, icon, goals, value, hours: false }
    }
}

pub fn families(content: &Content, meta: &Meta, p: &Profile) -> Vec<Family> {
    let t = &p.totals;
    let stages = crate::stages::LAST as u64 + 1;
    let won = crate::stages::journey(p) as u64;
    let seen = |id: &str| p.slain(id) > 0;
    let bosses: Vec<&String> = content.enemy_ids.iter().zip(&content.enemies).filter(|(_, e)| e.boss && e.bestiary).map(|(id, _)| id).collect();
    // sans les personnages secrets (ils viennent apres tous les trophees) ni Magikarp (un million de rubis pour rire)
    // ni ceux que donnent les stages de The Minish Cap, facultatif
    let extra = |d: &sim::defs::CharacterDef| matches!(&d.unlock, Some(sim::defs::UnlockDef::Win(s)) if content.maps.get(s).is_some_and(|m| m.dlc > 0));
    let open: Vec<&sim::defs::CharacterDef> =
        content.characters.values().filter(|d| d.unlock != Some(sim::defs::UnlockDef::AllTrophies) && d.id != crate::carp::ID && !extra(d)).collect();
    let chars = open.iter().filter(|d| crate::chars::unlocked(content, d, p)).count() as u64;
    let fusions = content.weapons.iter().filter(|w| w.evolved).count() as u64;
    // sans The Minish Cap, qui reste facultatif : ses monstres comptent, mais aucun trophee ne les exige
    let bestiary = content.enemies.iter().filter(|e| e.bestiary).count() as u64;
    // depuis un prestige : celui d'apres seulement, les meilleures parties restent au joueur
    let kept = p.scores.iter().filter(|(m, _)| *m != crate::stages::RUSH).flat_map(|(_, l)| l).map(|r| r.score).max().unwrap_or(0);
    let best_score = if p.prestige == 0 { kept.max(p.totals.best_score) } else { p.totals.best_score };
    let best_diff = p.stages.values().filter(|r| r.wins > 0).map(|r| r.best_difficulty.max(0) as u64).max().unwrap_or(0);
    let top_diff = meta.difficulties.len().saturating_sub(1) as u64;
    let n = |v: usize| v as u64;
    // 1.7.1 : The Minish Cap et la Master Quest (sa plus longue quete) ; facultatifs, `OPTIONAL`
    let minish = crate::stages::dlc_ids(content);
    let minish_won = minish.iter().filter(|s| p.won(s)).count();
    let quest = p.quests.iter().map(|q| q.wins).chain(p.quest.as_ref().map(|q| q.wins)).max().unwrap_or(0);
    let mut fams = vec![
        Family::new("wins", "icon_zora_sapphire", [1, 10, 50], n(t.wins as usize)),
        Family::new("stages", "icon_dungeon_map", [1, 5, stages], won),
        Family::new("bosses", "icon_odolwa_remains", [3, 12, n(bosses.len())], n(bosses.iter().filter(|b| seen(b)).count())),
        Family::new("ganon", "icon_triforce_full", [0, 0, 1], seen("ganon") as u64),
        Family::new("master_sword", "icon_goddess_sword", [0, 0, 1], p.evolutions.contains("master_sword") as u64),
        Family::new("difficulty", "icon_majora_mask", [1, top_diff.div_ceil(2), top_diff], best_diff),
        Family::new("score", "icon_gold_medallion", [25_000, 100_000, 300_000], best_score),
        Family::new("kills", "icon_skull", [1_000, 25_000, 250_000], t.kills),
        Family::new("elites", "icon_captain_hat", [5, 50, 250], n(t.elites as usize)),
        Family::new("level", "icon_seashell", [20, 40, 70], n(t.best_level as usize)),
        Family::new("characters", "icon_mojo_mask", [10, 50, open.len() as u64], chars),
        Family::new("fusions", "icon_gold_dust", [3, 10, fusions], n(p.evolutions.len())),
        Family::new("bestiary", "icon_monster_horn", [20, 40, bestiary], n(crate::records::bestiary_known(content, p).len())),
        Family::new("figurines", "icon_gold_statuette", [5, 25, bestiary], n(p.figurines.len())),
        Family::new("relics", "icon_conch_horn", [3, 8, n(meta.relics.len())], n(p.relics.len())),
        // tenues decrites dans meta.ron (pas les centaines de couleurs ajoutees en 0.7.1)
        Family::new("wardrobe", "icon_green_cap", [1, 4, n(meta.wardrobe.iter().filter(|w| !w.auto).count())], n(p.wardrobe.len())),
        // les 3 titres en couleur ; les cadres dores (1.1.5, jusqu'a 50 millions) ne comptent pas
        Family::new("titles", "icon_fairy_mask", [1, 2, 3], n(p.title as usize)),
        Family::new("banked", "icon_gold_bar", [5_000, 50_000, 500_000], t.banked),
        Family::new("chests", "icon_small_chest", [25, 250, 1_000], n(t.chests as usize)),
        Family::new("captured", "icon_wanted_caught", [5, 10, 25], n(t.captured as usize)),
        Family::new("minish", "icon_regal_ring", [1, 4, n(minish.len())], n(minish_won)),
        Family::new("quest", "prop_deku_flower", [1, 5, 10], quest as u64),
        Family::new("runs", "icon_compass", [10, 100, 500], n(t.runs as usize)),
        Family { hours: true, ..Family::new("time", "icon_pocket_watch", [3_600, 36_000, crate::profile::LONG_TIME], t.time as u64) },
    ];
    // ce qu'il avait atteint avant un prestige
    for f in &mut fams {
        f.value = f.value.max(p.trophy_best.get(f.id).copied().unwrap_or(0));
    }
    fams
}

/// Retient dans le profil jusqu'ou il est alle dans chaque famille : ses trophees traversent les prestiges.
pub fn keep(content: &Content, meta: &Meta, p: &mut Profile) {
    p.trophy_best = families(content, meta, p).into_iter().filter(|f| f.value > 0).map(|f| (f.id.to_string(), f.value)).collect();
    p.trophies_done |= all_done(content, meta, p);
}

/// Trophees effaces par les prestiges d'avant la 1.5.4 : repris des copies.
pub fn recover(content: &Content, meta: &Meta, p: &mut Profile, root: &std::path::Path) {
    if !std::mem::take(&mut p.trophies_due) {
        return;
    }
    for o in p.past(root) {
        p.trophies_done |= all_done(content, meta, &o);
        for f in families(content, meta, &o) {
            let best = p.trophy_best.entry(f.id.to_string()).or_default();
            *best = f.value.max(*best);
        }
    }
}

/// Trophees gagnes entre deux etats du profil : famille et rang, le plus haut seulement.
pub fn won(content: &Content, meta: &Meta, before: &Profile, after: &Profile) -> Vec<(&'static str, usize)> {
    let old = families(content, meta, before);
    let top = |f: &Family, v: u64| (0..3).rev().find(|&r| f.goals[r] > 0 && v >= f.goals[r]);
    families(content, meta, after).iter().zip(&old).filter_map(|(f, o)| top(f, f.value).filter(|&r| Some(r) > top(f, o.value)).map(|r| (f.id, r))).collect()
}

/// « Trophees : Pourfendeur (Or), Banquier (Argent) » : `most` au plus, puis combien d'autres.
pub fn line(lang: &Lang, won: &[(&str, usize)], most: usize) -> Option<String> {
    let mut v: Vec<String> = won.iter().take(most).map(|(id, r)| format!("{} ({})", crate::hud::hl_new(lang.get(&format!("trophy.{id}"))), lang.get(TIER_KEYS[*r]))).collect();
    if won.len() > most {
        v.push(format!("+{}", won.len() - most));
    }
    (!v.is_empty()).then(|| lang.get(if won.len() > 1 { "ui.trophies_won" } else { "ui.trophy_won" }).replace("{s}", &v.join(", ")))
}

/// Familles sans lesquelles les personnages secrets se debloquent quand meme.
const OPTIONAL: [&str; 3] = ["captured", "minish", "quest"];

/// Tous les trophees obtenus (deblocage des personnages secrets).
/// 1.4.0 : sans le Chasseur de primes (5 captures au plus par jour, jamais avant 5 jours) : les personnages
/// secrets deja ouverts ne se referment pas a la mise a jour.
pub fn all_done(content: &Content, meta: &Meta, p: &Profile) -> bool {
    let fams: Vec<Family> = families(content, meta, p).into_iter().filter(|f| !OPTIONAL.contains(&f.id)).collect();
    let (got, total) = count(&fams);
    got.iter().sum::<usize>() == total
}

/// Trophees obtenus et total, par rang (bronze, argent, or).
pub fn count(fams: &[Family]) -> ([usize; 3], usize) {
    let mut got = [0; 3];
    let mut total = 0;
    for f in fams {
        for (r, &g) in f.goals.iter().enumerate() {
            if g > 0 {
                total += 1;
                got[r] += (f.value >= g) as usize;
            }
        }
    }
    (got, total)
}

pub fn amount(f: &Family, v: u64) -> String {
    if f.hours {
        format!("{} h", v / 3600)
    } else {
        v.to_string()
    }
}

/// Trophees dans l'ordre des lignes : (famille, rang). Sur deux colonnes (1.5.5), deux familles face a face, bronze contre bronze,
/// argent contre argent, or contre or ; puis celles d'un seul trophee, face a face aussi.
fn order(fams: &[Family], two: bool) -> Vec<(&Family, usize)> {
    let tiers = |f: &Family| (0..3).filter(|&r| f.goals[r] > 0).collect::<Vec<_>>();
    if !two {
        return fams.iter().flat_map(|f| tiers(f).into_iter().map(move |r| (f, r))).collect();
    }
    let (full, lone): (Vec<&Family>, Vec<&Family>) = fams.iter().partition(|f| tiers(f).len() == 3);
    let pairs = full.chunks(2).flat_map(|pair| (0..3).flat_map(move |r| pair.iter().map(move |f| (*f, r))));
    pairs.chain(lone.into_iter().flat_map(|f| tiers(f).into_iter().map(move |r| (f, r)))).collect()
}

pub fn rows(content: &Content, meta: &Meta, atlas: &Atlas, p: &Profile, lang: &Lang) -> (Vec<Row>, Vec<String>) {
    let fams = families(content, meta, p);
    let (got, total) = count(&fams);
    let summary = lang
        .get("ui.trophies_count")
        .replace("{a}", &got.iter().sum::<usize>().to_string())
        .replace("{b}", &total.to_string())
        .replace("{g}", &got[2].to_string())
        .replace("{s}", &got[1].to_string())
        .replace("{c}", &got[0].to_string());
    let mut rows = Vec::new();
    let mut details = Vec::new();
    for (f, r) in order(&fams, crate::hub::cols() > 1) {
        let goal = f.goals[r];
        let ok = f.value >= goal;
        rows.push(Row {
            icon_soft: false,
            icon_crop: None,
            tint: None,
            icon: atlas.find(f.icon, "0").or_else(|| atlas.find("icon_crystal", "0")),
            icon_dim: !ok,
            label: format!("{} - {}", lang.get(&format!("trophy.{}", f.id)), lang.get(TIER_KEYS[r])),
            key: String::new(),
            label_color: ok.then_some(TIER_COLORS[r]),
            value: if ok { String::new() } else { format!("{} / {}", amount(f, f.value.min(goal)), amount(f, goal)) },
            value_color: Some(crate::hub::DIMMED),
            dim: !ok,
            mark: ok,
        });
        let desc = lang.get(&format!("trophy.{}.desc", f.id)).replace("{n}", &amount(f, goal));
        details.push(format!("{desc}\n{summary}"));
    }
    (rows, details)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Une icone ne sert qu'a une seule chose : arme, objet, relique, Sceau, bonus de boutique,
    /// benediction, tenue, trophee, offrande, juke-box.
    #[test]
    fn icons_are_unique() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = crate::content::load_content(&root);
        let meta = Meta::load(&root);
        let mut uses: Vec<(&str, String)> = Vec::new();
        uses.extend(content.weapons.iter().zip(&content.weapon_ids).map(|(w, id)| (w.icon.as_str(), format!("arme {id}"))));
        uses.extend(content.passives.iter().map(|p| (p.icon.as_str(), "objet".to_string())));
        uses.extend(meta.shop.iter().map(|s| (s.icon.as_str(), format!("boutique {}", s.id))));
        uses.extend(meta.blessings.iter().map(|b| (b.icon.as_str(), format!("benediction {}", b.id))));
        uses.extend(meta.relics.iter().map(|r| (r.icon.as_str(), format!("relique {}", r.id))));
        uses.extend(meta.seals.iter().map(|s| (s.icon.as_str(), format!("sceau {}", s.id))));
        uses.extend(meta.wardrobe.iter().filter(|w| !w.icon.is_empty()).map(|w| (w.icon.as_str(), format!("tenue {}", w.sprite))));
        let fams = families(&content, &meta, &Profile::new());
        uses.extend(fams.iter().map(|f| (f.icon, format!("trophee {}", f.id))));
        uses.push((crate::shop::OFFERING_ICON, "offrande".into()));
        uses.push((crate::shop::JUKEBOX_ICON, "juke-box".into()));
        uses.push((crate::shop::MINISH_ICON, "juke-box, The Minish Cap".into()));
        let mut seen: std::collections::BTreeMap<&str, &String> = std::collections::BTreeMap::new();
        let mut dups = Vec::new();
        for (icon, what) in &uses {
            if let Some(first) = seen.insert(icon, what) {
                dups.push(format!("{icon} : {first} et {what}"));
            }
        }
        assert!(dups.is_empty(), "icones partagees : {dups:#?}");
    }

    /// Profil neuf : aucun trophee ; tout gagne : tous. Chaque famille a un texte et une icone.
    #[test]
    fn trophies_follow_the_profile() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = crate::content::load_content(&root);
        let meta = Meta::load(&root);
        let p = Profile::new();
        let fams = families(&content, &meta, &p);
        let (got, total) = count(&fams);
        assert_eq!(got, [0, 0, 0]);
        assert!(total >= 50, "{total} trophees");
        for f in &fams {
            assert!(f.goals[0] <= f.goals[1] || f.goals[1] == 0, "{} : paliers dans le desordre", f.id);
            assert!(f.goals[1] <= f.goals[2], "{} : paliers dans le desordre", f.id);
        }
        let mut big = Profile::new();
        big.totals.kills = 1_000_000;
        let k = families(&content, &meta, &big).into_iter().find(|f| f.id == "kills").unwrap();
        assert!(k.goals.iter().all(|&g| k.value >= g));
    }

    /// 1.5.5 : sur deux colonnes, chaque rangee a deux fois le meme rang, et chaque famille reste dans sa colonne ; aucun trophee perdu.
    #[test]
    fn trophies_face_each_other() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = crate::content::load_content(&root);
        let fams = families(&content, &Meta::load(&root), &Profile::new());
        let two = order(&fams, true);
        assert_eq!(two.len(), count(&fams).1);
        assert_eq!(two.len(), order(&fams, false).len());
        // une famille de plus ou de moins : il en faut un nombre pair
        assert!(two.chunks(2).all(|l| l.len() == 2 && l[0].1 == l[1].1 && l[0].0.id != l[1].0.id));
        assert!(two.chunks(2).filter(|l| l[0].1 == 0).count() * 3 + 1 == two.len() / 2);
        for k in 2..two.len() - 2 {
            assert!(two[k].1 == 0 || two[k].0.id == two[k - 2].0.id, "{}", two[k].0.id);
        }
        let last = &two[two.len() - 2..];
        assert_eq!((last[0].0.id, last[1].0.id), ("ganon", "master_sword"));
    }

    /// 1.7.1 : un trophee gagne s'annonce une fois, au rang le plus haut ; The Minish Cap et la Master Quest restent facultatifs.
    #[test]
    fn a_won_trophy_is_announced_once() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = crate::content::load_content(&root);
        let meta = Meta::load(&root);
        let before = Profile::new();
        let mut p = before.clone();
        assert!(won(&content, &meta, &before, &p).is_empty());
        p.totals.kills = 30_000;
        assert_eq!(won(&content, &meta, &before, &p), [("kills", 1), ("characters", 0)]);
        assert!(won(&content, &meta, &p, &p).is_empty());
        for s in crate::stages::dlc_ids(&content) {
            p.stages.entry(s).or_default().wins = 1;
        }
        assert!(won(&content, &meta, &before, &p).contains(&("minish", 2)));
        // tout sauf le facultatif : les personnages secrets s'ouvrent
        for f in families(&content, &meta, &before).iter().filter(|f| !OPTIONAL.contains(&f.id)) {
            p.trophy_best.insert(f.id.into(), f.goals[2]);
        }
        p.stages.clear();
        assert!(all_done(&content, &meta, &p));
    }

    /// 1.5.4 : les trophees restent au prestige ; effaces par un prestige d'avant, ils reviennent de sa copie, une seule fois.
    #[test]
    fn trophies_survive_prestige() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = crate::content::load_content(&root);
        let meta = Meta::load(&root);
        let got = |p: &Profile| count(&families(&content, &meta, p)).0.iter().sum::<usize>();
        let mut p = Profile::fresh(0, "ZELDA", 0);
        p.wardrobe.insert("tenue".into());
        p.relics.extend(["a", "b", "c"].map(String::from));
        p.bestiary.extend(content.enemy_ids.iter().map(|id| (id.clone(), 1)));
        p.evolutions.insert("master_sword".into());
        (p.totals.wins, p.totals.time) = (12, 1_000_000.0);
        let n = got(&p);
        assert!(n >= 5, "{n}");
        let mut after = p.clone();
        keep(&content, &meta, &mut after);
        after.ascend(1);
        assert!(after.relics.is_empty() && after.wardrobe.is_empty());
        assert_eq!(got(&after), n);

        let dir = std::env::temp_dir().join(format!("astp_trophies_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        p.backup_prestige(&dir);
        let mut old = Profile { past_kept: false, prestige: 1, ..Profile::fresh(0, "ZELDA", 0) };
        old.save(&dir);
        old = Profile::load_slot(&dir, 0).unwrap();
        assert!(old.trophies_due && got(&old) < n);
        recover(&content, &meta, &mut old, &dir);
        assert!(!old.trophies_due);
        assert_eq!(got(&old), n);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
