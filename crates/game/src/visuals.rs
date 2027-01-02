//! Poignees graphiques resolues une fois au chargement (aucune recherche par nom pendant le jeu).
use assetkit::meta::Frame;
use engine::assets::{AnimId, Atlas};
use engine::draw::{rgb, Color, Params, WHITE};
use engine::gfx::DrawList;
use engine::Vec2;
use sim::defs::{CharacterDef, Content, Den, EnemyAnims, MapDef};
use sim::horde::{FACE_DOWN, FACE_LEFT, FACE_RIGHT, FACE_UP};

pub enum EnemyVis {
    Dir4 { down: AnimId, side: AnimId, up: AnimId, attack: Option<[AnimId; 3]>, side_faces_left: bool },
    Single(AnimId),
    /// Profil seul : retourne vers la droite s'il regarde a gauche (et inversement) ; animation pendant l'annonce d'un coup.
    Side(AnimId, bool, Option<AnimId>),
    /// `faces_left` : comme `Side`, s'il est de profil.
    Hop { idle: AnimId, jump: AnimId, faces_left: Option<bool> },
}

impl EnemyVis {
    /// Animation et miroir selon l'orientation, la hauteur et l'attaque en cours.
    #[inline]
    pub fn pick(&self, face: u8, z: f32, attacking: bool) -> (AnimId, bool) {
        match *self {
            EnemyVis::Dir4 { down, side, up, attack, side_faces_left } => {
                let [d, s, u] = match attack {
                    Some(a) if attacking => a,
                    _ => [down, side, up],
                };
                match face {
                    FACE_UP => (u, false),
                    FACE_DOWN => (d, false),
                    f => (s, if side_faces_left { f == FACE_RIGHT } else { f == FACE_LEFT }),
                }
            }
            EnemyVis::Single(a) => (a, false),
            EnemyVis::Side(a, faces_left, attack) => (attack.filter(|_| attacking).unwrap_or(a), if faces_left { face == FACE_RIGHT } else { face == FACE_LEFT }),
            EnemyVis::Hop { idle, jump, faces_left } => (if z > 0.5 { jump } else { idle }, faces_left.is_some_and(|l| face == if l { FACE_RIGHT } else { FACE_LEFT })),
        }
    }
}

pub struct CharVis {
    pub idle: [AnimId; 3],
    pub walk: [AnimId; 3],
    pub weapon: AnimId,
    /// Lame de l'epee de legende.
    pub weapon_master: AnimId,
    /// Le profil de la planche regarde a gauche (Minish Cap).
    pub side_faces_left: bool,
    /// Profil vu de l'autre cote, pour quand il est retourne (idle, marche) : un dessin asymetrique
    /// (chapeau de Shaco mi-rouge mi-violet) ne doit pas juste passer en miroir.
    pub side_flip: Option<(AnimId, AnimId)>,
}

impl CharVis {
    pub fn new(atlas: &Atlas, ch: &CharacterDef) -> CharVis {
        let s = &ch.sprite;
        CharVis {
            idle: [atlas.get(s, "idle_down"), atlas.get(s, "idle_side"), atlas.get(s, "idle_up")],
            walk: [atlas.get(s, "walk_down"), atlas.get(s, "walk_side"), atlas.get(s, "walk_up")],
            weapon: atlas.get(if ch.weapon_sprite.is_empty() { "sword1" } else { &ch.weapon_sprite }, "h"),
            weapon_master: atlas.find("sword2", "h").unwrap_or_else(|| atlas.get("sword1", "h")),
            side_faces_left: ch.side_faces_left,
            side_flip: atlas.find(s, "idle_side_flip").zip(atlas.find(s, "walk_side_flip")),
        }
    }

    /// (animation, miroir) pour une orientation.
    pub fn pick(&self, face: u8, moving: bool) -> (AnimId, bool) {
        let set = if moving { &self.walk } else { &self.idle };
        match face {
            FACE_DOWN => (set[0], false),
            FACE_UP => (set[2], false),
            f => {
                let flip = if self.side_faces_left { f == FACE_RIGHT } else { f == FACE_LEFT };
                match self.side_flip {
                    Some((idle, walk)) if flip => (if moving { walk } else { idle }, true),
                    _ => (set[1], flip),
                }
            }
        }
    }
}

/// Comment orienter un projectile a l'ecran.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Orient {
    /// Image fixe (boule de feu, bombe).
    Fixed,
    /// Tourne selon l'angle du projectile ; `true` = l'image d'origine pointe vers le haut.
    Angle(bool),
}

/// Choisit l'orientation d'apres la forme de l'image : allongee = suit sa direction.
fn orient_of(atlas: &Atlas, id: AnimId, spin: bool) -> Orient {
    let f = atlas.frame(id, 0.0);
    if spin || f.w > f.h + 2 {
        Orient::Angle(false)
    } else if f.h > f.w + 2 {
        Orient::Angle(true)
    } else {
        Orient::Fixed
    }
}

pub struct WeaponVis {
    pub icon: AnimId,
    /// Projectile, flamme, objet en orbite (selon la famille).
    pub sprite: Option<AnimId>,
    pub orient: Orient,
    pub beam: Option<(AnimId, Orient)>,
    /// Teinte de l'image (fleches d'argent : reflet argente).
    pub tint: Option<[f32; 3]>,
    /// Chaine entre le joueur et le projectile (grappin).
    pub chain: bool,
    /// Lueur des faisceaux (bleutee pour l'epee, orangee pour la Somaria).
    pub beam_glow: [f32; 3],
    /// Agrandissement du projectile (`WeaponDef::scale`).
    pub scale: f32,
}

pub struct Vis {
    pub player: CharVis,
    pub enemies: Vec<EnemyVis>,
    pub shadow_size: Vec<u8>,
    /// Pyramid of WTF? : tous les personnages jouables, d'abord ceux qui tirent a l'arc (leur nombre).
    pub cast: Vec<CharVis>,
    cast_bows: usize,
    /// Agrandissement d'affichage par type d'ennemi.
    pub enemy_scale: Vec<f32>,
    pub weapons: Vec<WeaponVis>,
    pub passives: Vec<AnimId>,
    /// Images des tirs ennemis (indice = `EnemyShot::sprite`) et leur orientation.
    pub shots: Vec<(AnimId, Orient)>,
    pub rupees: [AnimId; 3],
    pub heart_small: AnimId,
    pub chest: [AnimId; 2],
    pub chest_open: [AnimId; 2],
    /// Grand coffre de The Minish Cap (stages du DLC) : ferme, son couvercle qui se leve, ouvert.
    pub mc_chest: [AnimId; 3],
    pub mc_small: [AnimId; 2],
    pub shadow: AnimId,
    pub poof: AnimId,
    pub spark: AnimId,
    pub dust: AnimId,
    pub explosion: AnimId,
    pub flame: AnimId,
    pub flame_fade: AnimId,
    pub ice_shatter: AnimId,
    /// Objets rares du decor : filet, fee, medaillon, etoile, marteau, fleches, bouclier, Puffshroom.
    pub specials: [AnimId; 8],
    /// 1.5.3 : petite fee du Grand Envol (un coeur), d'autres couleurs que la fee du decor.
    pub fairy_small: AnimId,
    /// Cocotte qui suit le joueur : marche, vol (quand elle rattrape son retard).
    pub cucco: [AnimId; 2],
    /// Animation de casse de chaque element du decor (meme ordre que `MapDef::props`).
    pub prop_break: Vec<Option<AnimId>>,
    pub bomb_red: Option<AnimId>,
    /// 1.4.1 : image d'un boss separe (`SplitDef`), par ennemi : anim « split » de son sprite.
    pub split: Vec<Option<AnimId>>,
    /// 1.6.0 : boss renverse ou sonne ; son electricite ; griffe de Vaati (ennemi) et les boules de son bras.
    pub rest: Vec<Option<AnimId>>,
    pub shock: Vec<Option<AnimId>>,
    pub arm: Option<(usize, AnimId, AnimId)>,
    /// 1.5.0 : coup porte pendant la charge (bas, cote, haut), si le sprite en a un.
    pub strike: Vec<Option<[AnimId; 3]>>,
    /// Fleche d'indication (police d'A Link to the Past, pointe a droite).
    pub ui_arrow: AnimId,
    /// PNJ de passage (0.6.3) : diseuse, sorciere, coffres du jeu (ferme, ouvert), potions (rouge,
    /// verte, bleue, puis la bouteille vide).
    pub npc_fortune: AnimId,
    pub npc_witch: AnimId,
    pub npc_merchant: AnimId,
    pub npc_morshu: AnimId,
    /// Coffres de la diseuse, un par mise : ferme, ouvert.
    pub fortune_chest: [[AnimId; 2]; 3],
    pub potions: [AnimId; 4],
    /// Curseur de la souris (fee).
    pub cursor: AnimId,
    pub icon_heart: AnimId,
    pub icon_rupees: AnimId,
    pub hud_heart: [AnimId; 3],
    /// Caverne du Mad Batter : entree, salle, Chain Chomp (assis, qui tournoie), maillon et eclat magique.
    pub cave_hole: [AnimId; 2],
    pub cave_room: AnimId,
    pub chomp: [AnimId; 2],
    /// 1.6.0 : celui qui dort dans la salle (Eyegore, larve de Gohma) ; braseros de la crypte.
    pub asleep: Option<AnimId>,
    pub brazier: Option<AnimId>,
    /// 1.6.0 : il traine une chaine (celui du stage n'en a pas toujours).
    pub chained: bool,
    /// Roles du stage (`MapDef::roles`), pour les textes.
    pub roles: std::collections::BTreeMap<String, String>,
    pub hyu_spark: AnimId,
    pub kammy: crate::kammy::Look,
    pub guests: crate::guests::Look,
    pub chain_link: AnimId,
    pub fx_appear: AnimId,
    /// Rubis de l'interface (vert : partie, rouge : boutique).
    pub hud_rupee: [AnimId; 2],
    pub ground: Vec<Frame>,
    /// Decor de la carte (meme ordre que `MapDef::props`).
    pub props: Vec<AnimId>,
    pub white: Frame,
    /// Trinexx monte piece par piece : (indice d'ennemi, pieces).
    pub trinexx: Option<(usize, crate::trinexx::TrinexxVis)>,
    /// Autres boss montes piece par piece (Moldorm, Lanmola, Arrghus, Kholdstare, Roi Helmasaur).
    pub bosses: Vec<crate::bossvis::BossVis>,
}

impl Vis {
    /// Coffre ferme, puis ouvert ; `dlc` : ceux de The Minish Cap, dans les stages du DLC.
    pub fn chest_look(&self, big: bool, dlc: bool) -> [AnimId; 2] {
        match (big, dlc) {
            (true, true) => [self.mc_chest[0], self.mc_chest[2]],
            (_, true) => self.mc_small,
            _ => [self.chest[big as usize], self.chest_open[big as usize]],
        }
    }

    /// Pyramid of WTF? : le personnage que prend un ennemi ordinaire (`shoots` : un archer), d'apres sa graine.
    pub fn cast_of(&self, seed: u32, shoots: bool) -> Option<&CharVis> {
        let n = if shoots { self.cast_bows } else { self.cast.len() };
        self.cast.get((seed.wrapping_mul(2_654_435_761) >> 8) as usize % n.max(1))
    }

    pub fn new(atlas: &Atlas, content: &Content, ch: &CharacterDef, map: &MapDef) -> Vis {
        let player = CharVis::new(atlas, ch);
        let enemies = content
            .enemies
            .iter()
            .map(|e| match &e.anims {
                EnemyAnims::Dir4 { prefix, side_faces_left, attack } => EnemyVis::Dir4 {
                    down: atlas.get(&e.sprite, &format!("{prefix}_down")),
                    side: atlas.get(&e.sprite, &format!("{prefix}_side")),
                    up: atlas.get(&e.sprite, &format!("{prefix}_up")),
                    attack: attack.as_ref().map(|a| {
                        [
                            atlas.get(&e.sprite, &format!("{a}_down")),
                            atlas.get(&e.sprite, &format!("{a}_side")),
                            atlas.get(&e.sprite, &format!("{a}_up")),
                        ]
                    }),
                    side_faces_left: *side_faces_left,
                },
                EnemyAnims::Single(a) => EnemyVis::Single(atlas.get(&e.sprite, a)),
                EnemyAnims::Side { anim, faces_left, attack } => EnemyVis::Side(atlas.get(&e.sprite, anim), *faces_left, attack.as_ref().map(|a| atlas.get(&e.sprite, a))),
                EnemyAnims::Hop { idle, jump, faces_left } => {
                    EnemyVis::Hop { idle: atlas.get(&e.sprite, idle), jump: atlas.get(&e.sprite, jump), faces_left: *faces_left }
                }
            })
            .collect();
        let weapons = content
            .weapon_ids
            .iter()
            .zip(&content.weapons)
            .map(|(id, w)| {
                let sprite = (!w.sprite.is_empty()).then(|| atlas.get(&w.sprite, "0"));
                let orient = sprite.map(|a| orient_of(atlas, a, w.spin != 0.0)).unwrap_or(Orient::Fixed);
                let beam = w.beam.as_ref().map(|b| {
                    let a = atlas.get(&b.sprite, "0");
                    (a, orient_of(atlas, a, false))
                });
                WeaponVis {
                    icon: atlas.get(&w.icon, "0"),
                    sprite,
                    orient,
                    beam,
                    tint: (id == "silver_bow").then_some([0.8, 0.9, 1.0]),
                    chain: w.chain,
                    beam_glow: if w.kind == sim::defs::WeaponKind::Somaria { [1.0, 0.55, 0.25] } else { [0.6, 0.85, 1.0] },
                    scale: w.scale,
                }
            })
            .collect();
        let shots = content_shots(atlas, content);
        // personnages secrets a part : la surprise reste entiere
        let (mut cast, others): (Vec<_>, Vec<_>) = content.characters.values().filter(|c| map.cast && !c.hidden).partition(|c| c.weapon == "bow");
        let cast_bows = cast.len();
        cast.extend(others);
        let chomp = map.role("chain_chomp");
        Vis {
            player,
            enemies,
            shadow_size: content.enemies.iter().map(|e| e.shadow).collect(),
            cast: cast.iter().map(|c| CharVis::new(atlas, c)).collect(),
            cast_bows,
            enemy_scale: content.enemies.iter().map(|e| e.scale.max(1.0).round()).collect(),
            weapons,
            passives: content.passives.iter().map(|p| atlas.get(&p.icon, "0")).collect(),
            shots,
            rupees: [atlas.get("rupee_green", "0"), atlas.get("rupee_blue", "0"), atlas.get("rupee_red", "0")],
            heart_small: atlas.get("heart_small", "0"),
            chest: [atlas.get("chest_small", "closed"), atlas.get("chest_big", "closed")],
            chest_open: [atlas.get("chest_small", "open"), atlas.get("chest_big", "open")],
            mc_chest: ["closed", "lid", "open"].map(|a| atlas.get("mc_chest_big", a)),
            mc_small: ["closed", "open"].map(|a| atlas.get("mc_chest_small", a)),
            shadow: atlas.get("shadow", "0"),
            poof: atlas.get("fx_poof", "0"),
            spark: atlas.get("fx_spark", "0"),
            dust: atlas.get("fx_dust", "0"),
            explosion: atlas.get("fx_explosion", "0"),
            flame: atlas.get("fx_flame", "0"),
            flame_fade: atlas.get("fx_flame_fade", "0"),
            ice_shatter: atlas.get("fx_ice_shatter", "0"),
            specials: [atlas.get("pickup_net", "0"), atlas.get("fairy", "0"), atlas.get("pickup_ice_arrow", "0"), atlas.get("pickup_star", "0"), atlas.get("pickup_hammer", "0"), atlas.get("pickup_arrows", "0"), atlas.get("pickup_shield", "0"), atlas.get("pickup_puffshroom", "0")],
            fairy_small: atlas.get("fairy_small", "0"),
            hyu_spark: atlas.get("hyu", "spark"),
            kammy: crate::kammy::Look::new(atlas),
            guests: crate::guests::Look::new(atlas, content.enemies.iter().zip(&content.enemy_ids).find(|(e, id)| **id == map.guest && atlas.find(&e.sprite, "hurt_down").is_some()).map(|(e, _)| e.sprite.as_str()), CharVis::new(atlas, &content.characters["zspr_pridelink"])),
            cucco: [atlas.get("fx_cucco", "0"), atlas.get("fx_cucco_fly", "0")],
            prop_break: map.props.iter().map(|p| (!p.break_fx.is_empty()).then(|| atlas.get(&p.break_fx, "0"))).collect(),
            bomb_red: atlas.find("bobomb", "red"),
            strike: content.enemies.iter().map(|e| Some([atlas.find(&e.sprite, "strike_down")?, atlas.find(&e.sprite, "strike_side")?, atlas.find(&e.sprite, "strike_up")?])).collect(),
            split: content.enemies.iter().map(|e| atlas.find(&e.sprite, "split")).collect(),
            rest: content.enemies.iter().map(|e| atlas.find(&e.sprite, "rest").filter(|_| e.boss)).collect(),
            shock: content.enemies.iter().map(|e| atlas.find(&e.sprite, "shock")).collect(),
            arm: content.enemy_ids.iter().position(|e| e == "mc_vaati_claw").and_then(|k| Some((k, atlas.find("mc_vaati_arm", "big")?, atlas.find("mc_vaati_arm", "small")?))),
            ui_arrow: atlas.get("ui_arrow", "0"),
            npc_fortune: atlas.get("npc_fortune", "0"),
            npc_witch: atlas.get(map.role("npc_witch"), "0"),
            npc_merchant: atlas.get("npc_merchant", "0"),
            npc_morshu: atlas.get("npc_morshu", "0"),
            fortune_chest: ["green", "blue", "gold"].map(|c| ["closed", "open"].map(|a| atlas.get(&format!("fortune_chest_{c}"), a))),
            potions: [atlas.get("icon_red_potion", "0"), atlas.get("icon_green_potion", "0"), atlas.get("icon_blue_potion", "0"), atlas.get("icon_bottle", "0")],
            cursor: atlas.get("cursor_sword", "0"),
            icon_heart: atlas.get("icon_heart", "0"),
            icon_rupees: atlas.get("icon_rupees", "0"),
            hud_heart: [atlas.get("hud_heart", "full"), atlas.get("hud_heart", "half"), atlas.get("hud_heart", "empty")],
            cave_hole: match map.den() {
                Den::Batter => [atlas.get("cave_hole", "0"); 2],
                d => ["closed", "open"].map(|a| atlas.get(if d == Den::Crypt { "mc_trapdoor" } else { "nest_hole" }, a)),
            },
            cave_room: atlas.get(match map.den() {
                Den::Batter => "cave_room",
                Den::Crypt => "mc_crypt",
                Den::Nest => "nest_room",
            }, "0"),
            asleep: (map.den() != Den::Batter).then(|| atlas.get(chomp, "sleep")),
            brazier: (map.den() == Den::Crypt).then(|| atlas.get("mc_brazier", "0")),
            chomp: ["walk_down", "spin"].map(|a| atlas.get(chomp, a)),
            chained: chomp == "chain_chomp",
            roles: map.roles.clone(),
            chain_link: atlas.get("chain_link", "0"),
            fx_appear: atlas.get("fx_appear", "0"),
            hud_rupee: [atlas.get("hud_rupee", "green"), atlas.get("hud_rupee", "red")],
            ground: atlas.tiles(&map.ground).to_vec(),
            props: map.props.iter().map(|p| atlas.get(&p.sprite, "0")).collect(),
            white: atlas.white,
            bosses: crate::bossvis::build(atlas, &content.enemy_ids),
            trinexx: content.enemy_ids.iter().position(|e| e == "trinexx").zip(crate::trinexx::TrinexxVis::new(atlas)),
        }
    }
}

/// Images des tirs ennemis, dans l'ordre de `World::shot_sprites`.
fn content_shots(atlas: &Atlas, content: &Content) -> Vec<(AnimId, Orient)> {
    sim::enemies::collect_shot_sprites(content)
        .iter()
        .map(|s| {
            let a = atlas.get(s, "0");
            (a, orient_of(atlas, a, false))
        })
        .collect()
}

/// 1.5.1 : tir ennemi : son image, ses couleurs, et un contour qui ne change jamais. `style` : 0 blanc, 1 blanc et
/// rouge, 2 blanc epais (Options), toujours borde de sombre : lisible sur un fond clair comme sur un fond sombre.
pub fn draw_shot(list: &mut DrawList, f: &assetkit::meta::Frame, pos: Vec2, prm: &Params, style: u8) {
    const DARK: Color = rgb(16, 8, 24);
    const RED: Color = rgb(255, 40, 32);
    // silhouettes decalees, du bord vers l'image
    const NEAR: [(f32, f32); 4] = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
    const MID: [(f32, f32); 8] = [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
    const FAR: [(f32, f32); 12] =
        [(3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0), (2.0, 1.0), (-2.0, 1.0), (2.0, -1.0), (-2.0, -1.0), (1.0, 2.0), (-1.0, 2.0), (1.0, -2.0), (-1.0, -2.0)];
    let mut ring = |at: &[(f32, f32)], c: Color| {
        let edge = prm.flash([c[0], c[1], c[2]], 1.0);
        for &(x, y) in at {
            list.frame(f, pos + Vec2::new(x, y), &edge);
        }
    };
    if style == 0 {
        ring(&MID, DARK);
    } else {
        ring(&FAR, DARK);
        ring(&MID, if style == 1 { RED } else { WHITE });
    }
    ring(&NEAR, WHITE);
    list.frame(f, pos, prm);
}
