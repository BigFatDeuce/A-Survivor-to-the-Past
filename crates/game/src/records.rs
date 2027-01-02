//! Onglets du Recueil (bestiaire, armes, objets, fusions), des Exploits (trophees, statistiques) et
//! de la Sauvegarde (export / import du profil, depuis les options) : trois ecrans, une seule liste.
use crate::hub::{Row, DIMMED, GREEN};
use crate::lang::Lang;
use crate::profile::Profile;
use crate::visuals::Vis;
use sim::defs::Content;
use sim::horde::FACE_DOWN;

pub const TABS: [&str; 8] = ["ui.tab.bestiary", "ui.tab.weapons", "ui.tab.items", "ui.tab.fusions", "ui.tab.gallery", "ui.tab.trophies", "ui.tab.stats", "ui.tab.save"];
pub const TAB_BESTIARY: usize = 0;
pub const TAB_WEAPONS: usize = 1;
pub const TAB_ITEMS: usize = 2;
pub const TAB_FUSIONS: usize = 3;
/// Galerie : une ligne par aile, A y fait entrer Link (voir `gallery`).
pub const TAB_GALLERY: usize = 4;
pub const TAB_TROPHIES: usize = 5;
pub const TAB_STATS: usize = 6;
pub const TAB_SAVE: usize = 7;
/// Fiches des personnages (statues de la galerie) : pas un onglet, l'indice est dans `chars::roster`.
pub const CARD_CHARS: usize = 100;

/// Ecran d'un onglet : ses onglets voisins et son titre (0.6.4 : l'ancien Profil est partage en deux).
pub fn book(tab: usize) -> (std::ops::Range<usize>, &'static str) {
    match tab {
        TAB_TROPHIES | TAB_STATS => (TAB_TROPHIES..TAB_SAVE, "ui.exploits"),
        TAB_SAVE => (TAB_SAVE..TAB_SAVE + 1, "ui.options"),
        _ => (0..TAB_TROPHIES, "ui.collection"),
    }
}

/// Rang d'un boss : premier stage ou il apparait, mi-parcours (pair) puis final (impair).
pub fn boss_rank(content: &Content, boss: &str) -> u32 {
    content
        .maps
        .values()
        .filter(|m| m.order > 0)
        .filter_map(|m| {
            if m.boss.as_ref().is_some_and(|b| b.enemy == boss) {
                Some(m.order * 2)
            } else if m.final_boss.as_ref().is_some_and(|b| b.enemy == boss) {
                Some(m.order * 2 + 1)
            } else {
                None
            }
        })
        .min()
        .unwrap_or(u32::MAX)
}

/// Parties ou l'arme `k` a ete tenue. `Profile::armory` ne note que l'equipement de fin de partie : une arme fusionnee y est
/// sous le nom de sa fusion, comptee ici aussi pour l'arme de base. Fusion connue d'un ancien profil : une fois au moins.
pub fn weapon_runs(content: &Content, p: &Profile, k: usize) -> u32 {
    let n = |id: &String| p.armory.get(id).copied().unwrap_or(0).max(p.evolutions.contains(id) as u32);
    n(&content.weapon_ids[k]) + content.weapons[k].recipes().map(|e| n(&e.into)).sum::<u32>()
}

/// Armes de l'armurerie, dans l'ordre ou on les rencontre : armes de depart (ordre du fichier), puis
/// celles des boss (ordre des stages). Fusions : dans l'ordre de leur arme de base.
pub fn armory_weapons(content: &Content, fusions: bool) -> Vec<usize> {
    let mut base: Vec<usize> = (0..content.weapons.len()).filter(|&k| !content.weapons[k].evolved).collect();
    base.sort_by_key(|&k| content.weapons[k].unlock.as_deref().map_or(0, |b| boss_rank(content, b)));
    if !fusions {
        return base;
    }
    let mut out: Vec<usize> = Vec::new();
    for k in base {
        for e in content.weapons[k].recipes() {
            if let Some(i) = content.weapon_index(&e.into).map(|i| i as usize) {
                if !out.contains(&i) {
                    out.push(i);
                }
            }
        }
    }
    // fusions sans arme de base (par securite) : a la fin
    out.extend((0..content.weapons.len()).filter(|&k| content.weapons[k].evolved && !out.contains(&k)).collect::<Vec<_>>());
    out
}

/// Elements de l'onglet (armes, fusions ou objets) dans l'ordre des lignes, et ceux deja decouverts
/// (seuls ceux-la ont une fiche).
pub fn card_items(content: &Content, meta: &crate::meta::Meta, p: &Profile, tab: usize) -> (Vec<usize>, Vec<usize>) {
    if tab == TAB_TROPHIES {
        let all: Vec<usize> = (0..crate::trophies::families(content, meta, p).len()).collect();
        return (all.clone(), all);
    }
    if tab == CARD_CHARS {
        let ids = crate::chars::roster(content);
        let known = (0..ids.len()).filter(|&k| crate::chars::unlocked(content, &content.characters[&ids[k]], p)).collect();
        return ((0..ids.len()).collect(), known);
    }
    let all: Vec<usize> = if tab == TAB_ITEMS { (0..content.passives.len()).collect() } else { armory_weapons(content, tab == TAB_FUSIONS) };
    let known = all
        .iter()
        .copied()
        .filter(|&k| {
            if tab == TAB_ITEMS {
                p.armory.get(&content.passive_ids[k]).copied().unwrap_or(0) > 0
            } else {
                weapon_runs(content, p, k) > 0
            }
        })
        .collect();
    (all, known)
}

/// « Fusion : arme + objet » pour une arme evoluee.
pub fn fusion_recipe(content: &Content, lang: &Lang, evolved: usize) -> Option<String> {
    let into = &content.weapon_ids[evolved];
    let (k, e) = content.weapons.iter().enumerate().find_map(|(k, w)| w.recipes().find(|e| &e.into == into).map(|e| (k, e)))?;
    let a = crate::hud::hl(lang.get(&format!("weapon.{}.name", content.weapon_ids[k])));
    let b = crate::hud::hl(lang.get(&format!("passive.{}.name", e.passive)));
    Some(lang.get("ui.evo_fusion").replace("{a}", &a).replace("{b}", &b))
}

/// Partie d'un grand dessin montree dans les listes du bestiaire et des statistiques (`custom`) (1.5.4 ; 22 x 23 pixels, ou le double reduit de moitie, etc. ; 0 : tout, deux fois plus grand) : la tete ou le
/// corps des plus gros, sinon un petit corps dans une grande image (epee tendue, tour de magie), au-dessus de ses pieds.
pub fn beast_crop(id: &str, radius: f32, f: &assetkit::meta::Frame) -> Option<(u16, u16, u16)> {
    match id {
        "trinexx" => Some((0, 85, 1)),
        "mothula" => Some((21, 0, 1)),
        "kholdstare" => Some((18, 9, 2)),
        "helmasaur_king" => Some((13, 50, 2)),
        "guardian_stalker" => Some((59, 30, 2)),
        "gohma" => Some((15, 2, 1)),
        // stages du DLC
        "mc_darknut_chief" => Some(((f.px - 6).max(0) as u16, 2, 1)),
        "mc_vaati_eye" | "mc_spark" => Some((0, 0, 0)),
        "mc_big_moldworm" => Some((18, 0, 1)),
        "mc_vaati_reborn" => Some((11, 0, 1)),
        "mc_vaati_orb" => Some((11, 22, 1)),
        "mc_big_chuchu" => Some((0, 0, 2)),
        "mc_big_octorok" => Some((18, 22, 2)),
        "mc_gleerok" => Some((2, 18, 2)),
        "mc_mazaal" => Some((25, 8, 2)),
        "mc_mazaal_red" | "mc_mazaal_blue" => Some((3, 2, 2)),
        "mc_gyorg_male" => Some((9, 1, 2)),
        "mc_vaati_wrath" => Some((5, 12, 2)),
        "mc_gyorg" => Some((74, 20, 4)),
        _ if radius > 11.0 || f.w.max(f.h) <= 36 => None,
        _ => {
            // chevaliers : plus hauts que la ligne, leur tete et leur buste
            let up = if id.starts_with("hyrulean") { 33 } else if id == "force_gem_knight" { 26 } else { 21 };
            Some(((f.px - 11).max(0) as u16, (f.py - up).max(0) as u16, 1))
        }
    }
}

/// Lignes de l'onglet Sauvegarde.
pub const SAVE_WORDS: usize = 0;
pub const SAVE_EXPORT: usize = 1;
pub const SAVE_IMPORT: usize = 2;
pub const SAVE_CLOUD: usize = 3;
pub const SAVE_LINK: usize = 4;
pub const SAVE_JOIN: usize = 5;

fn fmt_hours(s: f64) -> String {
    let m = (s / 60.0) as u64;
    format!("{}:{:02}", m / 60, m % 60)
}

/// Ordre du bestiaire : ennemis ordinaires d'abord, puis les boss (dans l'ordre des stages, comme
/// ils sont declares) ; 1.7.0 : puis ceux de The Minish Cap, et ceux de l'arbre Mojo, dans le meme ordre. Un ennemi qu'aucun stage n'utilise n'y figure
/// que s'il a deja ete vaincu.
pub fn bestiary_order(content: &Content, p: &Profile) -> Vec<usize> {
    // The Minish Cap : ses stages n'ont pas d'`order` ; la Colere de Vaati suit la forme dont elle vient
    let rank = |k: usize| -> u32 {
        let id = &content.enemy_ids[k];
        let first = content.enemies.iter().zip(&content.enemy_ids).find(|(e, _)| e.turns.as_ref().is_some_and(|t| t.1 == *id)).map(|(_, i)| i);
        let at = |b: &Option<sim::defs::SpawnAt>| b.as_ref().is_some_and(|b| b.enemy == *first.unwrap_or(id));
        let dlc = content.maps.values().filter(|m| m.dlc > 0).find_map(|m| if at(&m.boss) { Some(m.dlc * 4) } else { at(&m.final_boss).then_some(m.dlc * 4 + 2) });
        dlc.map_or_else(|| boss_rank(content, id), |n| n + first.is_some() as u32)
    };
    // ennemis ordinaires : du plus faible au plus fort (vie x degats de contact)
    let threat = |k: usize| -> u32 {
        let e = &content.enemies[k];
        (e.hp * e.damage.max(5.0)) as u32
    };
    let dlc = |k: usize| book_of(content, k);
    let mut order: Vec<usize> = (0..content.enemies.len())
        .filter(|&k| content.enemies[k].bestiary || dlc(k) > MAIN || p.slain(&content.enemy_ids[k]) > 0)
        .collect();
    // les rencontres (Bob-omb, voleur de rubis) : entre les ennemis ordinaires et les boss
    let r = &content.rules;
    let encounter = |k: usize| content.enemy_ids[k] == r.bomb_enemy || content.enemy_ids[k] == r.thief.enemy;
    order.sort_by_cached_key(|&k| (dlc(k), content.enemies[k].boss, encounter(k), if content.enemies[k].boss { rank(k) } else { threat(k) }));
    order
}

/// Les bestiaires, dans l'ordre de leurs boutons (`hub::BOOKS`) : A Link to the Past, The Minish Cap, l'arbre Mojo.
pub const MAIN: usize = 0;
pub const MINISH: usize = 1;
pub const TREE: usize = 2;

/// Monstres et boss propres a l'arbre Mojo ; les autres qu'on y croise sont deja dans A Link to the Past.
const TREE_BEASTS: [&str; 9] = ["gohma_larva", "like_like", "mad_scrub", "deku_flyer", "deku_scrub", "deku_baba", "deku_guard", "deku_baba_big", "gohma"];

/// Le bestiaire d'un ennemi.
pub fn book_of(content: &Content, k: usize) -> usize {
    match content.enemy_ids[k].as_str() {
        id if id.starts_with("mc_") => MINISH,
        id if TREE_BEASTS.contains(&id) => TREE,
        _ => MAIN,
    }
}

/// Un seul bestiaire.
pub fn bestiary_of(content: &Content, p: &Profile, book: usize) -> Vec<usize> {
    bestiary_order(content, p).into_iter().filter(|&k| book_of(content, k) == book).collect()
}

/// Nom et compte des boss dans le bestiaire (le nom de leur fiche a la meme couleur).
pub const BOSS_PINK: engine::draw::Color = engine::draw::rgb(255, 170, 170);

/// L'ennemi a sa fiche : deja vaincu (prestiges compris), ou sa figurine gardee.
pub fn beast_open(p: &Profile, id: &str) -> bool {
    p.slain(id) > 0 || p.figurines.contains(id)
}

/// Ou croiser chaque ennemi : ses stages, dans l'ordre (les deux caches une fois ouverts) ; ceux qui sortent d'un autre (mains, yeux,
/// transformations) sont la ou il est.
fn haunts<'a>(content: &'a Content, p: &Profile) -> std::collections::BTreeMap<&'a str, Vec<String>> {
    use crate::stages;
    let ids = stages::stage_ids(content);
    let mut all: Vec<String> = ids.iter().enumerate().filter(|&(k, s)| s != stages::RUSH && (k <= stages::LAST || stages::unlocked(&ids, p, k))).map(|(_, s)| s.clone()).collect();
    all.extend(stages::dlc_ids(content));
    all.push(crate::quest::FIRST.into());
    let r = &content.rules;
    let guests = [&r.bomb_enemy, &r.thief.enemy, &r.encounter.enemy, &r.cave.enemy, &r.hyu.enemy];
    let mut out = std::collections::BTreeMap::<&str, Vec<String>>::new();
    for s in all {
        let Some(m) = content.maps.get(&s) else { continue };
        let mut here: Vec<&str> = m.waves.iter().map(|w| &w.enemy).chain(m.bursts.iter().map(|b| &b.enemy)).chain([&m.guest]).map(String::as_str).collect();
        here.extend(m.elites.iter().chain(&m.boss).chain(&m.final_boss).map(|e| e.enemy.as_str()));
        here.extend(guests.iter().map(|e| m.role(e)));
        let mut k = 0;
        while let Some(id) = here.get(k).copied() {
            k += 1;
            let Some(e) = content.enemy_index(id).map(|i| &content.enemies[i as usize]) else { continue };
            let split = e.split.iter().flat_map(|s| std::iter::once(&s.enemy).chain(&s.other));
            let calls = if let sim::defs::Behavior::Boss { actions } = &e.behavior { &actions[..] } else { &[] };
            let calls = calls.iter().filter_map(|a| if let sim::defs::BossAction::Summon { enemy, .. } = a { Some(enemy) } else { None });
            for child in split.chain(calls).chain(e.turns.iter().map(|t| &t.1)).map(String::as_str) {
                if !here.contains(&child) {
                    here.push(child);
                }
            }
        }
        for id in here {
            let v = out.entry(id).or_default();
            if !v.contains(&s) {
                v.push(s.clone());
            }
        }
    }
    out
}

/// Ennemi inconnu : ou le trouver.
fn whereabouts(lang: &Lang, stages: Option<&Vec<String>>) -> String {
    /// Au-dela, la liste ne dit plus rien.
    const MOST: usize = 4;
    let first = lang.get("ui.unknown_enemy");
    match stages {
        Some(v) if v.len() > MOST => format!("{first} {}", lang.get("ui.unknown_many")),
        Some(v) => format!("{first} {}", lang.get("ui.unknown_where").replace("{s}", &v.iter().map(|s| crate::stages::stage_name(lang, s)).collect::<Vec<_>>().join(", "))),
        None => first.to_string(),
    }
}

/// Ennemis deja vaincus, dans l'ordre du bestiaire.
pub fn bestiary_known(content: &Content, p: &Profile) -> Vec<usize> {
    bestiary_order(content, p).into_iter().filter(|&k| p.slain(&content.enemy_ids[k]) > 0).collect()
}

#[allow(clippy::too_many_arguments)]
pub fn rows(content: &Content, meta: &crate::meta::Meta, atlas: &engine::assets::Atlas, vis: &Vis, p: &Profile, lang: &Lang, tab: usize, armed: Option<usize>, cloud_code: Option<&str>, beasts: usize) -> (Vec<Row>, Vec<String>) {
    let mut rows = Vec::new();
    let mut details = Vec::new();
    match tab {
        TAB_TROPHIES => return crate::trophies::rows(content, meta, atlas, p, lang),
        TAB_GALLERY => return crate::gallery::rows(content, meta, vis, atlas, p, lang),
        TAB_BESTIARY => {
            let order = bestiary_of(content, p, beasts);
            let figs = order.iter().filter(|&&k| p.figurines.contains(&content.enemy_ids[k])).count();
            let figs = lang.get("ui.figurines_count").replace("{a}", &figs.to_string()).replace("{b}", &order.len().to_string());
            let haunts = haunts(content, p);
            for k in order {
                let id = &content.enemy_ids[k];
                let n = p.slain(id);
                let e = &content.enemies[k];
                // figurine achetee : nom en or
                let fig = p.figurines.contains(id);
                let known = beast_open(p, id);
                rows.push(Row {
                    icon_soft: false,
                    tint: None,
                    // 1.3.3 : boss en rose (comme le nom de sa fiche) et « Boss » devant le compte, meme inconnu
                    label_color: if fig { Some(crate::hud::GOLD) } else { e.boss.then_some(BOSS_PINK) },
                    icon: Some(vis.enemies[k].pick(FACE_DOWN, 0.0, false).0),
                    icon_crop: beast_crop(id, e.radius, atlas.frame(vis.enemies[k].pick(FACE_DOWN, 0.0, false).0, 0.0)),
                    icon_dim: !known,
                    label: if known { lang.get(&format!("enemy.{id}")).to_string() } else { "???".into() },
                    key: String::new(),
                    value: if e.boss { format!("{} - {n}", lang.get("ui.boss_tag")) } else { n.to_string() },
                    value_color: Some(if e.boss { BOSS_PINK } else if n > 0 { GREEN } else { DIMMED }),
                    dim: !known,
                    mark: false,
                });
                details.push(if known {
                    let kind = if e.boss { lang.get("ui.boss_tag") } else { "" };
                    let s = format!("{kind} {}", lang.get("ui.defeated_n").replace("{n}", &n.to_string()));
                    format!("{}\n{}  {figs}", s.trim(), lang.get(if fig { "ui.figurine_owned" } else { "ui.beast_open" }))
                } else {
                    whereabouts(lang, haunts.get(id.as_str()))
                });
            }
        }
        TAB_WEAPONS | TAB_FUSIONS => {
            for k in armory_weapons(content, tab == TAB_FUSIONS) {
                let id = &content.weapon_ids[k];
                let w = &content.weapons[k];
                let n = weapon_runs(content, p, k);
                let known = n > 0;
                rows.push(Row {
                    icon_soft: false,
                    icon_crop: None,
                    tint: None,
                    label_color: None,
                    icon: Some(vis.weapons[k].icon),
                    icon_dim: !known,
                    label: if known { lang.get(&format!("weapon.{id}.name")).to_string() } else { "???".into() },
                    key: String::new(),
                    value: if w.evolved && known { lang.get("ui.evolution").to_string() } else { n.to_string() },
                    value_color: Some(if !known {
                        DIMMED
                    } else if w.evolved {
                        GREEN
                    } else {
                        crate::hud::GOLD
                    }),
                    dim: !known,
                    mark: w.evolved && known,
                });
                details.push(if w.evolved {
                    // fusion : recette toujours affichee (arme + objet), le resultat seulement une fois obtenu
                    let recipe = fusion_recipe(content, lang, k).unwrap_or_default();
                    if known {
                        format!("{}\n{recipe} {}", lang.get(&format!("weapon.{id}.desc")), lang.get("ui.beast_open"))
                    } else {
                        format!("{}\n{recipe}", lang.get("ui.unknown_evolution"))
                    }
                } else if known {
                    let mut d = lang.get(&format!("weapon.{id}.desc")).to_string();
                    if let Some(e) = &w.evolution {
                        if let Some(need) = content.passive_index(&e.passive) {
                            let pid = &content.passive_ids[need as usize];
                            let into = lang.get(&format!("weapon.{}.name", e.into)).to_string();
                            let into = if p.evolutions.contains(&e.into) { crate::hud::hl_fusion(&into) } else { "???".into() };
                            let partner = crate::hud::hl(lang.get(&format!("passive.{pid}.name")));
                            d = format!("{d} {}", lang.get("ui.evolves_into").replace("{a}", &partner).replace("{b}", &into));
                        }
                    }
                    format!("{d}\n{}", lang.get("ui.beast_open"))
                } else if let Some(e) = w.unlock.as_ref().filter(|_| !p.weapons.contains(id)) {
                    let boss = crate::hud::hl(lang.get(&format!("enemy.{e}")));
                    format!("{}\n{}", lang.get("ui.unknown_item"), lang.get("ui.weapon_locked_hint").replace("{a}", &boss))
                } else {
                    lang.get("ui.unknown_item").to_string()
                });
            }
        }
        TAB_ITEMS => {
            for (k, id) in content.passive_ids.iter().enumerate() {
                let n = p.armory.get(id).copied().unwrap_or(0);
                rows.push(Row {
                    icon_soft: false,
                    icon_crop: None,
                    tint: None,
                    label_color: None,
                    icon: Some(vis.passives[k]),
                    icon_dim: n == 0,
                    label: if n > 0 { lang.get(&format!("passive.{id}.name")).to_string() } else { "???".into() },
                    key: String::new(),
                    value: n.to_string(),
                    value_color: Some(if n > 0 { crate::hud::GOLD } else { DIMMED }),
                    dim: n == 0,
                    mark: false,
                });
                details.push(if n > 0 { format!("{}\n{}", lang.get(&format!("passive.{id}.desc")), lang.get("ui.beast_open")) } else { lang.get("ui.unknown_item").to_string() });
            }
        }
        TAB_STATS => {
            let t = &p.totals;
            let of = |(a, b): (usize, usize)| format!("{a} / {b}");
            let [past, minish] = crate::stages::tally(content, p);
            let ids = crate::stages::stage_ids(content);
            // la quete en cours compte aussi
            let quest = p.quests.iter().map(|q| q.wins).chain(p.quest.as_ref().map(|q| q.wins)).max().unwrap_or(0);
            let beasts = bestiary_order(content, p);
            let have = |f: &dyn Fn(&str) -> bool| (beasts.iter().filter(|&&k| f(&content.enemy_ids[k])).count(), beasts.len());
            let heroes = crate::chars::roster(content);
            let free = heroes.iter().filter(|c| crate::chars::unlocked(content, &content.characters[*c], p)).count();
            let fusions: Vec<&String> = content.weapons.iter().zip(&content.weapon_ids).filter(|(w, _)| w.evolved).map(|(_, id)| id).collect();
            let trophies = crate::trophies::count(&crate::trophies::families(content, meta, p));
            // deux colonnes : chaque paire est cote a cote
            let stats: [(&str, String); 22] = [
                ("ui.st.runs", t.runs.to_string()),
                ("ui.st.wins", t.wins.to_string()),
                ("ui.st.time", fmt_hours(t.time)),
                ("ui.st.deaths", t.deaths.to_string()),
                ("ui.st.past", of(past)),
                ("ui.st.minish", of(minish)),
                ("ui.st.quest", quest.to_string()),
                ("ui.st.best_level", t.best_level.to_string()),
                ("ui.st.kills", t.kills.to_string()),
                ("ui.st.elites", t.elites.to_string()),
                ("ui.st.bosses", t.bosses.to_string()),
                ("ui.st.chests", t.chests.to_string()),
                ("ui.tab.bestiary", of(have(&|id| beast_open(p, id)))),
                ("ui.st.figurines", of(have(&|id| p.figurines.contains(id)))),
                ("ui.characters", of((free, heroes.len()))),
                ("ui.st.captured", t.captured.to_string()),
                ("ui.tab.fusions", of((fusions.iter().filter(|id| p.evolutions.contains(**id)).count(), fusions.len()))),
                ("ui.tab.relics", of((meta.relics.iter().filter(|r| p.relics.contains(&r.id)).count(), meta.relics.len()))),
                ("ui.auras", of((crate::aura::owned(p, &ids) as usize, crate::aura::count(p) - 1))),
                ("ui.tab.trophies", of((trophies.0.iter().sum(), trophies.1))),
                ("ui.st.rupees", t.rupees.to_string()),
                ("ui.st.banked", t.banked.to_string()),
            ];
            for (key, v) in stats {
                rows.push(Row { label: lang.get(key).to_string(), value: v, value_color: Some(crate::hud::GOLD), ..Default::default() });
                details.push(String::new());
            }
        }
        _ => {
            // 1.5.1 : code permanent, d'abord ; cache tant qu'on ne le demande pas (une partie filmee ne le montre pas)
            let words = lang.get("ui.words");
            let label = if p.is_new("save.words") { crate::hud::hl_new(words) } else { words.to_string() };
            rows.push(Row { label, value: lang.get("ui.words.show").to_string(), value_color: Some(crate::hud::GOLD), ..Default::default() });
            details.push(lang.get("ui.words.desc").to_string());
            rows.push(Row { label: lang.get("ui.export").to_string(), ..Default::default() });
            details.push(lang.get("ui.export_desc").to_string());
            rows.push(Row {
                label: lang.get("ui.import").to_string(),
                value: if armed == Some(SAVE_IMPORT) { lang.get("ui.confirm_again").to_string() } else { String::new() },
                value_color: Some(crate::hub::RED),
                ..Default::default()
            });
            details.push(lang.get("ui.import_desc").to_string());
            // sauvegarde en ligne : activer (ou couper), code pour lier un autre appareil, saisie d'un code
            let (value, color) = match (armed == Some(SAVE_CLOUD), p.cloud.is_some()) {
                (true, _) => (lang.get("ui.confirm_again"), Some(crate::hub::RED)),
                (false, true) => (lang.get("ui.cloud.on"), Some(crate::hub::GREEN)),
                (false, false) => (lang.get("ui.cloud.off"), Some(crate::hub::DIMMED)),
            };
            rows.push(Row { label: lang.get("ui.cloud").to_string(), value: value.to_string(), value_color: color, ..Default::default() });
            // coupure a confirmer : ce qui se passe vraiment (serveur, appareils lies, progression locale)
            let desc = if armed == Some(SAVE_CLOUD) { "ui.cloud.off_detail" } else { "ui.cloud_desc" };
            details.push(lang.get(desc).to_string());
            rows.push(Row {
                label: lang.get("ui.cloud_link").to_string(),
                value: cloud_code.unwrap_or_default().to_string(),
                value_color: Some(crate::hud::GOLD),
                dim: p.cloud.is_none(),
                ..Default::default()
            });
            details.push(lang.get("ui.cloud_link_desc").to_string());
            rows.push(Row { label: lang.get("ui.cloud_join").to_string(), ..Default::default() });
            details.push(lang.get("ui.cloud_join_desc").to_string());
        }
    }
    (rows, details)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1.7.0 : monstres et boss de The Minish Cap au bestiaire des le debut, apres les autres, boss a la fin ; les trophees ne
    /// demandent rien de plus, meme apres en avoir vaincu.
    #[test]
    fn the_minish_cap_is_in_the_bestiary() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (c, m) = (crate::content::load_content(&root), crate::meta::Meta::load(&root));
        let mut p = Profile::default();
        let order = bestiary_order(&c, &p);
        let mc: Vec<&str> = order.iter().map(|&k| c.enemy_ids[k].as_str()).skip_while(|id| !id.starts_with("mc_")).take_while(|id| id.starts_with("mc_")).collect();
        assert_eq!(mc.len(), c.enemy_ids.iter().filter(|id| id.starts_with("mc_")).count());
        let bosses: Vec<&str> = mc.iter().copied().filter(|id| c.enemies[c.enemy_index(id).unwrap() as usize].boss).collect();
        assert_eq!(bosses[..4], ["mc_big_moblin", "mc_big_chuchu", "mc_big_puffstool", "mc_big_octorok"]);
        assert_eq!(bosses[bosses.len() - 3..], ["mc_vaati_reborn", "mc_vaati_orb", "mc_vaati_wrath"]);
        assert!(mc.ends_with(&bosses));
        let goals = |p: &Profile| crate::trophies::families(&c, &m, p).iter().map(|f| f.goals).collect::<Vec<_>>();
        let before = goals(&p);
        p.bestiary = c.enemy_ids.iter().map(|id| (id.clone(), 1)).collect();
        assert_eq!(goals(&p), before);
        // sa premiere forme ne meurt jamais : comptee avec la seconde
        p.bestiary.remove("mc_vaati_orb");
        let p = Profile::import_code(&p.export_code()).unwrap();
        assert_eq!(p.bestiary.get("mc_vaati_orb"), Some(&1));
    }

    /// L'arbre Mojo a son bestiaire : tout ce qu'on croise dans son stage est dans un des trois, ses deux boss a la fin.
    #[test]
    fn every_unknown_enemy_says_where_it_lives() {
        let c = crate::content::load_content(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let fresh = Profile::new();
        let map = haunts(&c, &fresh);
        let lost: Vec<&str> = bestiary_order(&c, &fresh).into_iter().map(|k| c.enemy_ids[k].as_str()).filter(|id| !map.contains_key(id)).collect();
        // le seul dont on ne dit rien : son stage est cache
        assert_eq!(lost, ["gay_link"]);
        assert_eq!(map["ganon"], ["pyramid"]);
        assert!(map["mc_vaati_orb"] == ["mc_dark_castle"] && map["gohma"] == [crate::quest::FIRST]);
        // les stages caches ne se trahissent pas
        assert!(map.values().flatten().all(|s| s != crate::stages::WTF && s != crate::stages::RUSH));
    }

    #[test]
    fn the_deku_tree_has_its_own_bestiary() {
        let c = crate::content::load_content(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let p = Profile::default();
        let ids = |book| bestiary_of(&c, &p, book).iter().map(|&k| c.enemy_ids[k].as_str()).collect::<Vec<_>>();
        let tree = ids(TREE);
        assert_eq!(tree.len(), TREE_BEASTS.len());
        assert_eq!(tree[tree.len() - 2..], ["deku_baba_big", "gohma"]);
        let m = &c.maps[crate::quest::FIRST];
        let seen = m.waves.iter().map(|w| &w.enemy).chain(m.bursts.iter().map(|b| &b.enemy)).chain(m.elites.iter().map(|e| &e.enemy)).chain(m.roles.values());
        for id in seen {
            assert!(tree.contains(&id.as_str()) || ids(MAIN).contains(&id.as_str()), "{id} dans aucun bestiaire");
        }
    }

    /// Statistiques : tous les stages y sont, ceux de The Minish Cap compris ; les deux caches, une fois la Pyramide gagnee.
    #[test]
    fn every_stage_is_counted() {
        let c = crate::content::load_content(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let mut p = Profile::default();
        assert_eq!(crate::stages::tally(&c, &p), [(0, 10), (0, 7)]);
        for id in crate::stages::stage_ids(&c).iter().chain(&crate::stages::dlc_ids(&c)) {
            p.stages.entry(id.clone()).or_default().wins = 1;
        }
        assert_eq!(crate::stages::tally(&c, &p), [(12, 12), (7, 7)]);
        // tout ce qui a un rang dans le jeu est compte quelque part, sauf l'arbre Mojo
        let known = c.maps.values().filter(|m| m.order > 0 || m.dlc > 0).count();
        assert_eq!(known, 19);
    }

    #[test]
    fn a_fused_weapon_counts_as_picked_up() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (c, m) = (crate::content::load_content(&root), crate::meta::Meta::load(&root));
        let k = |id: &str| c.weapon_index(id).unwrap() as usize;
        let known = |p: &Profile, tab, id| card_items(&c, &m, p, tab).1.contains(&k(id));
        let mut p = Profile::default();
        assert!(!known(&p, TAB_WEAPONS, "bow"));
        // deux parties finies avec l'arc fusionne, une avec l'arc seul ; les bombes : leurs deux fusions
        p.armory = [("silver_bow", 2), ("bow", 1), ("super_bomb", 1), ("powder_keg", 3)].map(|(i, n)| (i.to_string(), n)).into();
        assert_eq!((weapon_runs(&c, &p, k("bow")), weapon_runs(&c, &p, k("silver_bow")), weapon_runs(&c, &p, k("bombs"))), (3, 2, 4));
        assert!(known(&p, TAB_WEAPONS, "bow") && known(&p, TAB_WEAPONS, "bombs") && known(&p, TAB_FUSIONS, "powder_keg"));
        // une arme jamais fusionnee ne revele pas sa fusion
        p.armory = [("hookshot".to_string(), 5)].into();
        assert!(known(&p, TAB_WEAPONS, "hookshot") && !known(&p, TAB_FUSIONS, "longshot") && !known(&p, TAB_WEAPONS, "bow"));
        // ancien profil : fusion connue sans son nombre
        p.evolutions.insert("longshot".into());
        assert_eq!(weapon_runs(&c, &p, k("hookshot")), 6);
    }
}
