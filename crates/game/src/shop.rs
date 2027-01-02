//! Boutique (entre les parties) : Cocorico (ameliorations), Grande Fee (benedictions), offrandes,
//! personnages (et leur garde-robe : les tenues) et juke-box (musique de l'ecran titre). Les reliques (a equiper)
//! et les defis (difficulte, Sceaux de Ganon) se reglent juste avant de partir, dans l'ecran des
//! Preparatifs (0.8) : memes onglets, autre ecran. Contenu des onglets et achats.
use crate::hub::{Row, DIMMED, GREEN, RED};
use crate::lang::Lang;
use crate::meta::{perk_text, relic_fx, stat_fx, BlessingEffect, Meta};
use crate::profile::Profile;
use engine::assets::Atlas;
use engine::draw::{rgb, Color};

/// 1.3.3 : couleur de chaque difficulte, de la plus facile a la plus dure (Normal garde le vert des cases cochees).
pub const DIFFICULTY_COLORS: [Color; 4] = [rgb(120, 190, 255), GREEN, rgb(255, 165, 70), rgb(240, 75, 85)];
use engine::Vec2;

/// 0.8 : Cocorico ouvre la boutique, puis la Grande Fee ; reliques et defis passent aux Preparatifs.
pub const TABS: [&str; 8] =
    ["ui.tab.kakariko", "ui.tab.fairy", "ui.tab.offerings", "ui.tab.characters", "ui.tab.jukebox", "ui.tab.wardrobe", "ui.tab.relics", "ui.tab.challenges"];
pub const TAB_KAKARIKO: usize = 0;
pub const TAB_FAIRY: usize = 1;
pub const TAB_OFFERINGS: usize = 2;
pub const TAB_CHARS: usize = 3;
pub const TAB_JUKEBOX: usize = 4;
/// 1.5.5 : page ouverte depuis la premiere ligne de Personnages, sans onglet a elle.
pub const TAB_WARDROBE: usize = 5;
pub const TAB_RELICS: usize = 6;
pub const TAB_CHALLENGES: usize = 7;
/// Onglets de la boutique, puis ceux des Preparatifs (avant de lancer une partie).
pub const SHOP: std::ops::Range<usize> = TAB_KAKARIKO..TAB_WARDROBE;

/// 1.3.3 : onglets ou le filtre « pas encore achetes » existe.
pub fn has_unowned_filter(tab: usize) -> bool {
    tab == TAB_CHARS || tab == TAB_WARDROBE
}

/// Ligne deja achetee (Personnages, Garde-robe) : leur valeur est en vert si et seulement si elle l'est.
pub fn owned_row(r: &Row) -> bool {
    r.value_color == Some(GREEN)
}

/// Nom d'une benediction parmi les nouveautes (`profile::NEW_MENUS`).
pub fn blessing_news(id: &str) -> String {
    format!("blessing.{id}")
}

/// Offrande deja achetee a la ligne `k` (liste complete) : son effet (1 a 8), a choisir dans `namefx`.
pub fn owned_offering(p: &Profile, k: usize) -> Option<u32> {
    (k < p.title as usize).then_some(k as u32 + 1)
}
pub const PREP: std::ops::Range<usize> = TAB_RELICS..TABS.len();

/// Couleurs des rangs de reliques : legendaire, rare, commune.
pub const TIER_COLORS: [engine::draw::Color; 3] = [rgb(255, 205, 70), rgb(200, 140, 255), rgb(130, 200, 255)];

/// Nom d'une musique d'apres son identifiant (titres anglais officiels de la bande originale) :
/// « princess_zelda_s_rescue » -> « Princess Zelda's Rescue ».
/// Icones des lignes d'offrande et du juke-box (chaque icone ne sert qu'a une chose : trophies::tests).
pub const OFFERING_ICON: &str = "icon_moon_pearl";
pub const JUKEBOX_ICON: &str = "icon_surf_harp";
/// 1.6.0 : l'element du Vent, pour les musiques de The Minish Cap.
pub const MINISH_ICON: &str = "mc_element";

pub fn localized_track(lang: &Lang, id: &str) -> String {
    let key = format!("track.{id}");
    if lang.has(&key) { lang.get(&key).to_owned() } else { track_title(id) }
}

pub fn track_title(id: &str) -> String {
    let id = match id.strip_prefix("mc_") {
        Some("syrup") => "syrup_the_witch",
        Some("danger") => "danger!",
        Some("vaatis_wrath") => "vaati_s_wrath",
        Some(id) => id,
        None if id == "oot_boss_battle" => "boss_battle",
        None if id == "great_fairys_fountain" => "great_fairy_s_fountain",
        None => id,
    };
    let small = ["of", "the", "to", "in", "a"];
    id.replace("_s_", "'s_")
        .split('_')
        .enumerate()
        .map(|(k, w)| {
            if k > 0 && small.contains(&w) {
                w.to_string()
            } else {
                let mut c = w.chars();
                c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Musique de l'ecran titre choisie au juke-box (None : celle par defaut).
pub fn title_music<'a>(meta: &'a Meta, p: &Profile) -> Option<&'a str> {
    meta.jukebox.iter().find(|t| t.id == p.title_music && track_owned(t, p)).map(|t| t.id.as_str())
}

/// « Aleatoire » (premiere ligne du juke-box) : les musiques du joueur, sauf celles qu'il a retirees.
pub fn shuffle_pool<'a>(meta: &'a Meta, p: &Profile) -> Vec<&'a str> {
    meta.jukebox.iter().filter(|t| track_owned(t, p) && !p.shuffle_off.contains(&t.id)).map(|t| t.id.as_str()).collect()
}

/// Musique suivante du mode aleatoire : parmi celles pas encore passees (`heard`) ; toutes passees, on recommence, jamais deux
/// fois de suite la meme. None : rien d'autre a jouer que `now`.
pub fn next_track(pool: &[&str], heard: &mut Vec<String>, now: &str, rng: &mut sim::rng::Rng) -> Option<String> {
    let fresh = |heard: &[String]| pool.iter().copied().filter(|&t| t != now && !heard.iter().any(|h| h == t)).collect::<Vec<_>>();
    let mut left = fresh(heard);
    if left.is_empty() {
        heard.clear();
        left = fresh(heard);
    }
    let id = left.get(rng.below(left.len().max(1) as u32) as usize)?.to_string();
    heard.push(id.clone());
    Some(id)
}

pub fn track_owned(t: &crate::meta::Track, p: &Profile) -> bool {
    if t.prestige > 0 { p.prestige >= t.prestige } else { t.cost == 0 || p.jukebox.contains(&t.id) }
}

/// Pseudo au classement selon le titre offert (1 a 3) : vert, or, rose chatoyant ; 4 a 8 : rose dans un cadre dore.
/// 1.5.0 : au-dela de 15 (`Profile::badge`) : prestige, une Triforce a la suite du pseudo.
pub fn titled_name(title: u32, name: &str) -> String {
    if title > 15 {
        return crate::hud::with_prestige(&titled_name(title & 15, name), title >> 4);
    }
    match title {
        0 => name.to_string(),
        1 => crate::hud::hl_new(name),
        2 => crate::hud::hl(name),
        3 => crate::hud::hl_fusion(name),
        // 1.1.5 : cadres dores (offrandes 4 a 8)
        t => format!("{}{}", crate::hud::frame_mark(t - 3), crate::hud::hl_fusion(name)),
    }
}

const PRICE: engine::draw::Color = rgb(248, 216, 88);

/// Tenues des personnages debloques, sans ordre.
fn outfits<'a>(meta: &'a Meta, content: &sim::defs::Content, p: &Profile) -> Vec<&'a crate::meta::WardrobeItem> {
    meta.wardrobe.iter().filter(|w| content.characters.get(&w.character).is_some_and(|d| crate::chars::unlocked(content, d, p))).collect()
}

/// Tenues montrees a la garde-robe : celles des personnages deja debloques (ou achetes), pour ne pas
/// noyer la liste sous les centaines de couleurs des personnages encore inconnus. Par ordre
/// alphabetique du nom affiche (dans la langue choisie).
pub fn wardrobe_items<'a>(meta: &'a Meta, content: &sim::defs::Content, p: &Profile, lang: &Lang) -> Vec<&'a crate::meta::WardrobeItem> {
    let mut items = outfits(meta, content, p);
    items.sort_by_cached_key(|w| sort_key(&wardrobe_label(lang, content, w)));
    items
}

/// Nom d'une tenue ; couleur ajoutee au chargement : « Personnage : couleur ».
fn wardrobe_label(lang: &Lang, content: &sim::defs::Content, w: &crate::meta::WardrobeItem) -> String {
    if !w.auto {
        return lang.get(&format!("wardrobe.{}.name", w.sprite)).to_string();
    }
    let color = content.characters.get(&w.character).and_then(|d| d.skins.iter().find(|s| s.0 == w.sprite)).map(|s| lang.get(&format!("skin.{}", s.1)).to_string()).unwrap_or_default();
    format!("{} : {color}", crate::chars::name(lang, &w.character))
}

/// Cle de tri alphabetique : minuscules, lettres accentuees ramenees a leur base (« Écho » avec les e).
pub fn sort_key(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a".to_string(),
            'ç' => "c".to_string(),
            'è' | 'é' | 'ê' | 'ë' => "e".to_string(),
            'ì' | 'í' | 'î' | 'ï' => "i".to_string(),
            'ñ' => "n".to_string(),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => "o".to_string(),
            'ù' | 'ú' | 'û' | 'ü' => "u".to_string(),
            'ý' | 'ÿ' => "y".to_string(),
            'ß' => "ss".to_string(),
            'œ' => "oe".to_string(),
            'æ' => "ae".to_string(),
            c => c.to_string(),
        })
        .collect()
}

fn icon(atlas: &Atlas, name: &str) -> Option<engine::assets::AnimId> {
    atlas.find(name, "0")
}

/// Lignes de l'onglet et texte de detail de chaque ligne.
pub fn rows(meta: &Meta, content: &sim::defs::Content, p: &Profile, lang: &Lang, atlas: &Atlas, tab: usize) -> (Vec<Row>, Vec<String>) {
    let mut rows = Vec::new();
    let mut details = Vec::new();
    match tab {
        TAB_KAKARIKO => {
            for it in &meta.shop {
                let lv = p.shop_level(&it.id);
                let cost = meta.shop_cost(it, lv);
                let open = meta.shop_open(it, p);
                let afford = open && cost.is_some_and(|c| c <= p.rupees);
                rows.push(Row {
                    icon: icon(atlas, &it.icon),
                    icon_dim: !open,
                    label: format!("{}  {}", lang.get(&format!("shop.{}.name", it.id)), lang.get("ui.level_of").replace("{a}", &lv.to_string()).replace("{b}", &it.max.to_string())),
                    value: cost.map(|c| c.to_string()).unwrap_or_else(|| lang.get("ui.max").to_string()),
                    value_color: Some(match cost {
                        None => GREEN,
                        Some(_) if afford => PRICE,
                        Some(_) => RED,
                    }),
                    dim: cost.is_none(),
                    ..Default::default()
                });
                let effect = match (it.stat, it.perk) {
                    (_, Some(pk)) => perk_text(lang, pk, it.per_level.round() as u32),
                    (Some(s), None) => stat_fx(lang, s, it.per_level),
                    (None, None) => format!("+{} % {}", (it.per_level * 100.0).round(), lang.get("stat.greed")),
                };
                let mut d = format!("{} {}", lang.get(&format!("shop.{}.desc", it.id)), lang.get("ui.per_level").replace("{v}", &effect));
                if !open {
                    d = format!("{d} {}", lang.get("ui.triforce_locked"));
                }
                details.push(d);
            }
        }
        TAB_FAIRY => {
            for b in &meta.blessings {
                let owned = p.blessings.contains(&b.id);
                let open = meta.blessing_open(b, p);
                // la sorciere (en tete de la boutique) : son portrait et son nom en rose chatoyant
                let witch = matches!(b.effect, BlessingEffect::Witch);
                let name = lang.get(&format!("blessing.{}.name", b.id));
                rows.push(Row {
                    icon_soft: false,
                    icon_crop: None,
                    tint: None,
                    label_color: None,
                    icon: if witch { atlas.find("npc_witch", "0") } else { icon(atlas, &b.icon) },
                    icon_dim: !open && !owned,
                    label: if witch && !owned {
                        crate::hud::hl_fusion(name)
                    } else if p.is_new(&blessing_news(&b.id)) {
                        crate::hud::hl_new(name)
                    } else {
                        name.to_string()
                    },
                    key: String::new(),
                    value: if owned { lang.get("ui.owned").to_string() } else { b.cost.to_string() },
                    value_color: Some(if owned {
                        GREEN
                    } else if open && b.cost as u64 <= p.rupees {
                        PRICE
                    } else {
                        RED
                    }),
                    dim: owned || !open,
                    mark: owned,
                });
                let mut d = lang.get(&format!("blessing.{}.desc", b.id)).to_string();
                if let BlessingEffect::Stat(s, v) = b.effect {
                    d = crate::meta::stat_mark(s, v, &d);
                } else if let BlessingEffect::Stats(a) = b.effect {
                    d = a.map(|(s, v)| stat_fx(lang, s, v)).join(", ");
                }
                if let (false, Some(r)) = (open, b.requires.as_ref()) {
                    d = format!("{d} {}", lang.get("ui.requires").replace("{s}", lang.get(&format!("blessing.{r}.name"))));
                }
                details.push(d);
            }
        }
        // offrandes : titres au classement, dans l'ordre
        TAB_OFFERINGS => {
            for (j, t) in meta.titles.iter().enumerate() {
                let owned = (p.title as usize) > j;
                let open = p.title as usize >= j;
                let name = lang.get(&format!("title.{}", t.id));
                rows.push(Row {
                    icon: icon(atlas, OFFERING_ICON),
                    icon_dim: !open && !owned,
                    label: format!("{} {}", lang.get("ui.offering"), titled_name(j as u32 + 1 + (p.prestige << 4), name)),
                    value: if owned { lang.get(if p.worn_title() as usize == j + 1 { "ui.equipped" } else { "ui.owned" }).to_string() } else { t.cost.to_string() },
                    value_color: Some(if owned {
                        GREEN
                    } else if open && t.cost <= p.rupees {
                        PRICE
                    } else {
                        RED
                    }),
                    dim: !open,
                    mark: p.worn_title() as usize == j + 1,
                    ..Default::default()
                });
                let mut d = lang.get("ui.offering_desc").replace("{s}", &titled_name(j as u32 + 1 + (p.prestige << 4), name));
                if owned {
                    d = format!("{d} {}", lang.get("ui.name_fx.change"));
                }
                if j > 0 && !open {
                    d = format!("{d} {}", lang.get("ui.requires").replace("{s}", lang.get(&format!("title.{}", meta.titles[j - 1].id))));
                }
                details.push(d);
            }
        }
        TAB_CHARS => {
            // la garde-robe d'abord (le personnage `k` est a la ligne `k` + 1)
            let (name, all) = (lang.get("ui.tab.wardrobe"), outfits(meta, content, p));
            rows.push(Row {
                label: if p.is_new("shop.wardrobe") { crate::hud::hl_new(name) } else { name.to_string() },
                value: format!("{} / {}", all.iter().filter(|w| p.wardrobe.contains(&w.sprite)).count(), all.len()),
                value_color: Some(PRICE),
                ..Default::default()
            });
            details.push(lang.get("ui.wardrobe_open").to_string());
            for (id, cost) in crate::chars::for_sale(content, p.ending) {
                let owned = p.chars_bought.contains(&id);
                let def = &*crate::custom::worn(content, meta, p, &id, None);
                rows.push(Row {
                    icon: atlas.find(&def.sprite, "idle_down"),
                    label: crate::chars::name(lang, &id),
                    value: if owned { lang.get("ui.owned").to_string() } else { crate::scores::fmt_score(cost) },
                    value_color: Some(if owned {
                        GREEN
                    } else if cost <= p.rupees {
                        PRICE
                    } else {
                        RED
                    }),
                    mark: owned,
                    ..Default::default()
                });
                let mut d = crate::chars::desc(lang, def);
                if id == crate::carp::ID {
                    d = format!("{d} {}", lang.get("ui.carp.with_portrait"));
                }
                // ce que le joueur achete : coeurs, vitesse, avantages et defauts, puis la description
                details.push(format!("{}\n{d} {}", crate::chars::stats_line(lang, def), lang.get(if owned { "ui.char_bought" } else { "ui.char_buy" })));
            }
        }
        TAB_WARDROBE => {
            for w in wardrobe_items(meta, content, p, lang) {
                let owned = p.wardrobe.contains(&w.sprite);
                let def = content.characters.get(&w.character);
                let worn = def.is_some_and(|d| d.skins.get(crate::chars::skin(d, p, &w.character, meta)).is_some_and(|s| s.0 == w.sprite));
                let cname = crate::chars::name(lang, &w.character);
                rows.push(Row {
                    icon: icon(atlas, &w.icon).or_else(|| atlas.find(&w.sprite, "idle_down")),
                    label: wardrobe_label(lang, content, w),
                    key: format!("{cname} {}", w.character),
                    value: if worn {
                        lang.get("ui.equipped").to_string()
                    } else if owned {
                        lang.get("ui.owned").to_string()
                    } else {
                        w.cost.to_string()
                    },
                    value_color: Some(if owned {
                        GREEN
                    } else if w.cost <= p.rupees {
                        PRICE
                    } else {
                        RED
                    }),
                    mark: worn,
                    ..Default::default()
                });
                let desc = if w.auto { lang.get("ui.wardrobe_auto_desc").replace("{c}", &cname) } else { lang.get(&format!("wardrobe.{}.desc", w.sprite)).to_string() };
                details.push(format!("{desc} {}", lang.get(if owned { "ui.wardrobe_wear" } else { "ui.wardrobe_buy" })));
            }
        }
        TAB_JUKEBOX => {
            // « Aleatoire » d'abord (la musique `k` est a la ligne `k` + 1)
            let new = p.is_new("jukebox.random");
            let name = lang.get("ui.jukebox.random");
            rows.push(Row {
                label: if new { crate::hud::hl_new(name) } else { name.to_string() },
                value: lang.get(if p.shuffle { "ui.on" } else { "ui.off" }).to_string(),
                value_color: Some(if p.shuffle { GREEN } else { DIMMED }),
                mark: p.shuffle,
                ..Default::default()
            });
            details.push(lang.get(if p.shuffle { "ui.jukebox.random_on" } else { "ui.jukebox.random_off" }).to_string());
            let current = title_music(meta, p).filter(|_| !p.shuffle);
            for (j, t) in meta.jukebox.iter().enumerate().filter(|(_, t)| p.prestige >= t.prestige) {
                let owned = track_owned(t, p);
                // sans choix : la premiere (offerte) est celle de l'ecran titre
                let on = !p.shuffle && current.map_or(j == 0, |c| c == t.id);
                // mode aleatoire : cochee tant qu'elle y passe
                let kept = p.shuffle && owned && !p.shuffle_off.contains(&t.id);
                rows.push(Row {
                    icon: icon(atlas, if t.minish() { MINISH_ICON } else { JUKEBOX_ICON }),
                    icon_dim: !owned,
                    icon_soft: t.minish(),
                    label: localized_track(lang, &t.id),
                    key: track_title(&t.id),
                    value: if on {
                        lang.get("ui.jukebox_on").to_string()
                    } else if p.shuffle && owned {
                        lang.get(if kept { "ui.jukebox.kept" } else { "ui.jukebox.removed" }).to_string()
                    } else if owned {
                        lang.get("ui.owned").to_string()
                    } else {
                        t.cost.to_string()
                    },
                    value_color: Some(if p.shuffle && owned && !kept {
                        DIMMED
                    } else if owned {
                        GREEN
                    } else if t.cost <= p.rupees {
                        PRICE
                    } else {
                        RED
                    }),
                    mark: on || kept,
                    ..Default::default()
                });
                let help = if p.shuffle && owned {
                    if kept { "ui.jukebox.remove" } else { "ui.jukebox.keep" }
                } else if t.prestige > 0 {
                    if t.prestige > 3 { "ui.jukebox_secret_dark" } else { "ui.jukebox_secret" }
                } else if owned {
                    "ui.jukebox_play"
                } else {
                    if t.minish() { "ui.jukebox_buy_minish" } else if t.from.is_empty() { "ui.jukebox_buy" } else { "ui.jukebox_buy_other" }
                };
                details.push(lang.get(help).replace("{g}", &t.from));
            }
        }
        TAB_RELICS => {
            let active: Vec<&str> = meta.active_relics(p).into_iter().map(|k| meta.relics[k].id.as_str()).collect();
            // de la plus forte a la plus faible, le nom a la couleur de son rang
            for r in meta.relic_order().into_iter().map(|k| &meta.relics[k]) {
                let found = p.relics.contains(&r.id);
                let on = active.contains(&r.id.as_str());
                let tier = crate::meta::relic_tier(r);
                // grille (1.1.0) : le bord a la couleur du rang, le prix sous l'icone tant qu'elle est a vendre
                let price = !found && r.cost > 0;
                rows.push(Row {
                    icon_soft: false,
                    icon_crop: None,
                    tint: None,
                    label_color: Some(TIER_COLORS[tier]),
                    icon: icon(atlas, &r.icon),
                    icon_dim: !found && r.cost == 0,
                    // a vendre : nom et prix visibles avant l'achat
                    label: if found || r.cost > 0 { lang.get(&format!("relic.{}.name", r.id)).to_string() } else { "???".into() },
                    key: String::new(),
                    value: if price { r.cost.to_string() } else { String::new() },
                    value_color: Some(if r.cost <= p.rupees { PRICE } else { RED }),
                    dim: !found && r.cost == 0,
                    mark: on,
                });
                // les noms ne tiennent pas dans les cases : en tete du detail, avec le rang
                let head = format!("{} ({})", rows.last().map_or("", |r| r.label.as_str()), lang.get(&format!("ui.tier.{tier}")));
                let fx = relic_fx(lang, r).join(", ");
                details.push(if found {
                    let state = if on { format!(" {}.", lang.get("ui.equipped")) } else { String::new() };
                    format!("{head} : {fx}{state}")
                } else if r.cost > 0 {
                    format!("{head} : {fx}\n{} {}", lang.get("ui.relic_buy").replace("{n}", &r.cost.to_string()), lang.get("ui.relic_hint_also"))
                } else {
                    let hint = if r.encounter {
                        lang.get("ui.relic_hint_encounter").to_string()
                    } else {
                        format!("{} {}", lang.get("ui.relic_hint").replace("{s}", &crate::stages::stage_name(lang, &r.stage)), lang.get("ui.relic_hint_also"))
                    };
                    format!("{head} : {hint}")
                });
            }
        }
        _ => {
            // cartes (1.1.0) : une par difficulte, la choisie cochee ; les totaux sont dans le bandeau (`grid`)
            let cur = meta.difficulty(p).map(|d| d.id.as_str());
            for (k, d) in meta.difficulties.iter().enumerate() {
                let on = cur == Some(d.id.as_str());
                let c = DIFFICULTY_COLORS[k.min(DIFFICULTY_COLORS.len() - 1)];
                rows.push(Row {
                    label: lang.get(&format!("difficulty.{}.name", d.id)).to_string(),
                    value: lang.get("ui.score_mult").replace("{m}", &mult_text(d.score)).trim_end_matches(['.', '。']).to_string(),
                    value_color: Some(if on { c } else { DIMMED }),
                    label_color: Some(c),
                    mark: on,
                    tint: Some(c),
                    ..Default::default()
                });
                // 1.4.1 : points des boss et de la victoire de cette difficulte (Heros : sans Sceau, puis par Sceau)
                let (bp, vp) = crate::profile::boss_bonus(k, 0);
                let pts = lang.get("ui.boss_points").replace("{b}", &crate::scores::fmt_score(bp)).replace("{v}", &crate::scores::fmt_score(vp));
                let seals = if k + 1 == meta.difficulties.len() { format!("\n{}", lang.get("ui.boss_points_seals")) } else { String::new() };
                details.push(format!("{}\n{pts}{seals}", lang.get(&format!("difficulty.{}.desc", d.id))));
            }
            for s in &meta.seals {
                let on = p.seals.contains(&s.id);
                rows.push(Row {
                    icon: icon(atlas, &s.icon),
                    label: lang.get(&format!("seal.{}.name", s.id)).to_string(),
                    value: lang.get("ui.score_bonus").replace("{n}", &(s.score * 100.0).round().to_string()),
                    value_color: Some(if on { GREEN } else { DIMMED }),
                    mark: on,
                    ..Default::default()
                });
                let pct = |key: &str, v: f32| lang.get(key).replace("{n}", &(v * 100.0).round().to_string());
                let detail = format!("{}\n{}, {}", lang.get(&format!("seal.{}.desc", s.id)), pct("ui.score_bonus", s.score), pct("ui.rupee_bonus", s.bonus));
                details.push(detail);
            }
        }
    }
    (rows, details)
}

/// Multiplicateur sans zeros inutiles : x10, x7.5, x1.25.
fn mult_text(m: f32) -> String {
    format!("{m:.2}").trim_end_matches('0').trim_end_matches('.').to_string()
}

/// « Tentez votre chance » (panneau de detail des Preparatifs) : la regle, le tirage en cours, quand il change.
pub fn luck_detail(meta: &Meta, p: &Profile, lang: &Lang) -> String {
    let Some([g, b]) = meta.luck.as_ref().and_then(|l| crate::meta::chance_draw(l, p.chance_seed)) else { return String::new() };
    let draw = lang.get("ui.chance_draw").replace("{a}", &crate::menus::stat_fx(lang, g.0, g.1)).replace("{b}", &crate::menus::stat_fx(lang, b.0, b.1));
    let renew = lang.get("ui.chance_renew").replace("{n}", &crate::stages::fmt_time(crate::meta::CHANCE_RUN_TIME));
    format!("{}\n{draw}\n{renew}", lang.get("seal.luck.desc"))
}

pub enum Outcome {
    Nothing,
    /// Achat fait (profil a enregistrer).
    Done,
    /// Choix fait sans achat : equiper, porter une tenue, choisir une musique (profil a enregistrer).
    Selected,
    /// Refus, avec la cle du message (pas assez de rubis, maximum, verrouille).
    Refused(&'static str),
}

/// Action sur la ligne `k` : `dir` 0 = choisir, -1 / +1 = gauche / droite.
pub fn act(meta: &Meta, content: &sim::defs::Content, lang: &Lang, p: &mut Profile, tab: usize, k: usize, dir: i32) -> Outcome {
    match tab {
        TAB_KAKARIKO if dir == 0 => {
            let Some(it) = meta.shop.get(k) else { return Outcome::Nothing };
            let lv = p.shop_level(&it.id);
            if !meta.shop_open(it, p) {
                return Outcome::Refused("ui.triforce_locked");
            }
            match meta.shop_cost(it, lv) {
                Some(c) if c <= p.rupees => {
                    p.rupees -= c;
                    p.shop.insert(it.id.clone(), lv + 1);
                    Outcome::Done
                }
                Some(_) => Outcome::Refused("ui.not_enough"),
                None => Outcome::Refused("ui.maxed"),
            }
        }
        TAB_OFFERINGS if dir == 0 => {
            let Some(t) = meta.titles.get(k) else { return Outcome::Nothing };
            if (p.title as usize) > k {
                return Outcome::Refused("ui.owned");
            }
            if (p.title as usize) < k {
                return Outcome::Refused("ui.locked");
            }
            if t.cost > p.rupees {
                return Outcome::Refused("ui.not_enough");
            }
            p.rupees -= t.cost;
            p.title = k as u32 + 1;
            p.wear_title(p.title);
            Outcome::Done
        }
        TAB_FAIRY if dir == 0 => {
            let Some(b) = meta.blessings.get(k) else { return Outcome::Nothing };
            if p.blessings.contains(&b.id) {
                return Outcome::Refused("ui.owned");
            }
            if !meta.blessing_open(b, p) {
                return Outcome::Refused("ui.locked");
            }
            if (b.cost as u64) > p.rupees {
                return Outcome::Refused("ui.not_enough");
            }
            p.rupees -= b.cost as u64;
            p.blessings.insert(b.id.clone());
            Outcome::Done
        }
        TAB_RELICS if dir == 0 => {
            let Some(r) = meta.relic_order().get(k).map(|&i| &meta.relics[i]) else { return Outcome::Nothing };
            if !p.relics.contains(&r.id) && r.cost > 0 {
                // achat : equipee d'office s'il reste un emplacement (comme une relique trouvee)
                if r.cost > p.rupees {
                    return Outcome::Refused("ui.not_enough");
                }
                p.rupees -= r.cost;
                p.relics.insert(r.id.clone());
                if meta.equip_refusal(p, &r.id).is_none() {
                    p.equipped.push(r.id.clone());
                }
                return Outcome::Done;
            }
            if !p.relics.contains(&r.id) {
                return Outcome::Refused("ui.locked");
            }
            if let Some(i) = p.equipped.iter().position(|e| *e == r.id) {
                p.equipped.remove(i);
            } else if let Some(why) = meta.equip_refusal(p, &r.id) {
                return Outcome::Refused(why);
            } else {
                p.equipped.push(r.id.clone());
            }
            Outcome::Selected
        }
        TAB_CHARS if dir == 0 && k > 0 => {
            let Some((id, cost)) = crate::chars::for_sale(content, p.ending).into_iter().nth(k - 1) else { return Outcome::Nothing };
            if p.chars_bought.contains(&id) {
                return Outcome::Refused("ui.owned");
            }
            if cost > p.rupees {
                return Outcome::Refused("ui.not_enough");
            }
            p.rupees -= cost;
            p.chars_bought.insert(id.clone());
            // pas encore joue : etincelle dans l'ecran des personnages
            p.new_chars.insert(id);
            Outcome::Done
        }
        // la tenue est ensuite portee par le jeu (il connait les couleurs du personnage)
        TAB_WARDROBE if dir == 0 => {
            let Some(w) = wardrobe_items(meta, content, p, lang).get(k).copied() else { return Outcome::Nothing };
            if p.wardrobe.contains(&w.sprite) {
                return Outcome::Selected;
            }
            if w.cost > p.rupees {
                return Outcome::Refused("ui.not_enough");
            }
            p.rupees -= w.cost;
            p.wardrobe.insert(w.sprite.clone());
            Outcome::Done
        }
        TAB_JUKEBOX if dir == 0 && k == 0 => {
            if !p.shuffle && meta.jukebox.iter().filter(|t| track_owned(t, p)).count() < 2 {
                return Outcome::Refused("ui.jukebox.need_two");
            }
            p.shuffle = !p.shuffle;
            Outcome::Selected
        }
        TAB_JUKEBOX if dir == 0 => {
            let Some(t) = meta.jukebox.get(k - 1).filter(|t| p.prestige >= t.prestige) else { return Outcome::Nothing };
            // mode aleatoire : une musique du joueur s'en retire et s'y remet, la derniere reste
            if p.shuffle && track_owned(t, p) {
                if !p.shuffle_off.remove(&t.id) {
                    if shuffle_pool(meta, p).len() < 2 {
                        return Outcome::Refused("ui.jukebox.keep_one");
                    }
                    p.shuffle_off.insert(t.id.clone());
                }
                return Outcome::Selected;
            }
            // la musique cachee se met et s'enleve
            if t.prestige > 0 && p.title_music == t.id {
                p.title_music.clear();
                return Outcome::Selected;
            }
            let bought = !track_owned(t, p);
            if bought {
                if t.cost > p.rupees {
                    return Outcome::Refused("ui.not_enough");
                }
                p.rupees -= t.cost;
                p.jukebox.insert(t.id.clone());
            }
            // achetee en mode aleatoire : elle y entre, la musique choisie pour l'ecran titre reste
            if !p.shuffle {
                p.title_music = t.id.clone();
            }
            if bought {
                Outcome::Done
            } else {
                Outcome::Selected
            }
        }
        TAB_CHALLENGES if dir == 0 && k < meta.difficulties.len() => {
            p.difficulty = k;
            Outcome::Selected
        }
        TAB_CHALLENGES if dir == 0 => {
            let Some(s) = meta.seals.get(k - meta.difficulties.len()) else { return Outcome::Nothing };
            if !p.seals.remove(&s.id) {
                p.seals.insert(s.id.clone());
            }
            Outcome::Selected
        }
        _ => Outcome::Nothing,
    }
}

/// Reliques et defis : en grille, tout visible sans defilement (1.1.0). Reliques : une ligne par rang,
/// les emplacements en bandeau ; defis : les difficultes puis les sceaux, les multiplicateurs en bandeau.
pub fn grid(meta: &Meta, p: &Profile, lang: &Lang, atlas: &Atlas, tab: usize) -> Option<crate::hub::Grid> {
    use crate::meta::{relic_tier, TIER_MAX};
    match tab {
        TAB_RELICS => {
            let mut lines = [0; 3];
            for r in &meta.relics {
                lines[relic_tier(r)] += 1;
            }
            let active = meta.active_relics(p);
            let mut slots: Vec<_> = active.iter().map(|&k| icon(atlas, &meta.relics[k].icon).map(|i| (i, TIER_COLORS[relic_tier(&meta.relics[k])]))).collect();
            slots.resize(meta.relic_slots(p), None);
            let used = |t| active.iter().filter(|&&k| relic_tier(&meta.relics[k]) == t).count();
            let tiers: Vec<String> = (0..2).map(|t| format!("{} {}/{}", lang.get(&format!("ui.tier.{t}")), used(t), TIER_MAX[t])).collect();
            let count = lang.get("ui.relic_slots").replace("{a}", &active.len().to_string()).replace("{b}", &meta.relic_slots(p).to_string());
            Some(crate::hub::Grid { lines: lines.into_iter().filter(|&n| n > 0).collect(), cell: Vec2::new(40.0, 44.0), slots, head: format!("{count}\n{}", tiers.join("   ")) })
        }
        TAB_CHALLENGES => {
            // Medaille des rubis a part : le reste est la difficulte et les Sceaux (x20 au maximum)
            let greed = (meta.greed(p) * 100.0).round();
            let greed = if greed > 0.0 { format!("   {} +{greed} %", lang.get("shop.greed.name")) } else { String::new() };
            let head = format!(
                "{}{greed}\n{}",
                lang.get("ui.bank_mult").replace("{m}", &mult_text(meta.rupee_mult(p))),
                lang.get("ui.score_mult").replace("{m}", &mult_text(meta.score_mult(p)))
            );
            // 1.4.1 : points des boss et de la victoire avec la difficulte et les Sceaux choisis
            let (bp, vp) = crate::profile::boss_bonus(p.difficulty, meta.seal_count(p));
            let head = format!(
                "{head}   {}",
                lang.get("ui.boss_points_short").replace("{b}", &crate::scores::fmt_score(bp)).replace("{v}", &crate::scores::fmt_score(vp))
            );
            // sceaux sur deux lignes : des cartes assez larges pour leur nom
            let half = meta.seals.len().div_ceil(2);
            let lines = [meta.difficulties.len(), half, meta.seals.len() - half].into_iter().filter(|&n| n > 0).collect();
            Some(crate::hub::Grid { lines, cell: Vec2::new(200.0, 60.0), slots: Vec::new(), head })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_rupee_sinks() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        let content = crate::content::load_content(&root);
        let lang = Lang::load(&root, "fr");
        let mut p = Profile::new();
        p.rupees = 100_000;
        // offrandes : dans l'ordre seulement
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_OFFERINGS, 1, 0), Outcome::Refused("ui.locked")));
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_OFFERINGS, 0, 0), Outcome::Done));
        assert_eq!((p.title, p.worn_title()), (1, 1));
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_OFFERINGS, 0, 0), Outcome::Refused("ui.owned")));
        // garde-robe : achetee une fois, puis seulement portee
        assert!(meta.skin_locked(&p, "link_blue"));
        let items = wardrobe_items(&meta, &content, &p, &lang);
        let blue = items.iter().position(|w| w.sprite == "link_blue").expect("tenue bleue de Link");
        // garde-robe triee par nom affiche, accents compris
        let keys: Vec<String> = items.iter().map(|w| sort_key(&wardrobe_label(&lang, &content, w))).collect();
        assert!(keys.windows(2).all(|k| k[0] <= k[1]), "garde-robe non triee");
        assert_eq!(sort_key("Écho Bleu"), "echo bleu");
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_WARDROBE, blue, 0), Outcome::Done));
        assert!(!meta.skin_locked(&p, "link_blue"));
        // filtre « pas encore achetes » : la tenue achetee est reconnue, une autre non
        let (atlas, _) = Atlas::load(&root);
        let (r, _) = rows(&meta, &content, &p, &lang, &atlas, TAB_WARDROBE);
        assert!(owned_row(&r[blue]) && r.iter().any(|x| !owned_row(x)));
        let left = p.rupees;
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_WARDROBE, blue, 0), Outcome::Selected));
        assert_eq!(p.rupees, left);
        // juke-box : la premiere est offerte, les autres achetees puis choisies
        assert_eq!(title_music(&meta, &p), None);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 1, 0), Outcome::Selected));
        // « Aleatoire » (premiere ligne) : rien a varier avec une seule musique
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 0, 0), Outcome::Refused("ui.jukebox.need_two")) && !p.shuffle);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 4, 0), Outcome::Done));
        assert_eq!(title_music(&meta, &p), Some(meta.jukebox[3].id.as_str()));
        // toutes les siennes y sont d'abord ; une s'en retire et s'y remet, la derniere reste ; la musique choisie ne change pas
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 0, 0), Outcome::Selected) && p.shuffle);
        assert_eq!(shuffle_pool(&meta, &p), [meta.jukebox[0].id.as_str(), meta.jukebox[3].id.as_str()]);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 1, 0), Outcome::Selected));
        assert_eq!(shuffle_pool(&meta, &p), [meta.jukebox[3].id.as_str()]);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 4, 0), Outcome::Refused("ui.jukebox.keep_one")));
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 1, 0), Outcome::Selected) && shuffle_pool(&meta, &p).len() == 2);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 5, 0), Outcome::Done) && shuffle_pool(&meta, &p).len() == 3);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 0, 0), Outcome::Selected) && !p.shuffle);
        assert_eq!(title_music(&meta, &p), Some(meta.jukebox[3].id.as_str()));
        assert_eq!(track_title("princess_zelda_s_rescue"), "Princess Zelda's Rescue");
        assert_eq!(track_title("mc_vaatis_wrath"), "Vaati's Wrath");
        assert_eq!((track_title("great_fairys_fountain"), track_title("oot_boss_battle")), ("Great Fairy's Fountain".into(), "Boss Battle".into()));
        assert_eq!(track_title("title_link_to_the_past"), "Title Link to the Past");
        // personnages : achetes une fois, alors debloques
        let (id, cost) = crate::chars::for_sale(&content, p.ending)[0].clone();
        assert!(!crate::chars::unlocked(&content, &content.characters[&id], &p));
        let left = p.rupees;
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_CHARS, 1, 0), Outcome::Done));
        assert_eq!(p.rupees, left - cost);
        assert!(crate::chars::unlocked(&content, &content.characters[&id], &p));
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_CHARS, 1, 0), Outcome::Refused("ui.owned")));
        // la garde-robe est la premiere ligne : elle s'ouvre, rien a acheter
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_CHARS, 0, 0), Outcome::Nothing));
        // pas assez de rubis : rien ne change
        p.rupees = 0;
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, 6, 0), Outcome::Refused("ui.not_enough")));
        assert!(!p.jukebox.contains(&meta.jukebox[5].id));
        // musiques cachees : absentes avant le troisieme prestige (le quatrieme pour la derniere), puis offertes, a mettre et a enlever
        let last = meta.jukebox.len() - 2;
        assert!(meta.jukebox[..last].iter().all(|t| t.prestige == 0) && meta.jukebox[last].id == crate::profile::PRESTIGE_MUSIC);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, last + 1, 0), Outcome::Nothing));
        p.ascend(3);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, last + 2, 0), Outcome::Nothing));
        assert_eq!(title_music(&meta, &p), Some(crate::profile::PRESTIGE_MUSIC));
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, last + 1, 0), Outcome::Selected));
        assert_eq!(title_music(&meta, &p), None);
        assert!(matches!(act(&meta, &content, &lang, &mut p, TAB_JUKEBOX, last + 1, 0), Outcome::Selected));
        assert_eq!(title_music(&meta, &p), Some(crate::profile::PRESTIGE_MUSIC));
        p.ascend(4);
        assert_eq!((title_music(&meta, &p), meta.jukebox[last + 1].id.as_str()), (Some(crate::profile::DARK_MUSIC), crate::profile::DARK_MUSIC));
    }

    /// Mode aleatoire : chacune passe une fois avant de revenir, jamais deux fois de suite la meme ; seule, rien d'autre a jouer.
    #[test]
    fn shuffle_plays_everything_before_repeating() {
        let pool = ["a", "b", "c", "d"];
        let mut rng = sim::rng::Rng::new(7);
        let (mut heard, mut now) = (Vec::new(), String::new());
        let mut order = Vec::new();
        for _ in 0..400 {
            let next = next_track(&pool, &mut heard, &now, &mut rng).unwrap();
            assert_ne!(next, now);
            order.push(next.clone());
            now = next;
        }
        let mut first: Vec<_> = order[..4].to_vec();
        first.sort();
        assert_eq!(first, pool);
        assert!(pool.iter().all(|t| order.windows(8).all(|w| w.iter().any(|x| x == t))));
        assert_eq!(next_track(&["a"], &mut Vec::new(), "a", &mut rng), None);
        assert_eq!(next_track(&[], &mut Vec::new(), "", &mut rng), None);
        // une musique retiree entre-temps ne passe plus
        assert_eq!(next_track(&["a", "b"], &mut vec!["c".into(), "a".into()], "a", &mut rng).as_deref(), Some("b"));
    }
}
