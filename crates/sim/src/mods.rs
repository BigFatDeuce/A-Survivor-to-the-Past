//! Modificateurs d'une partie, venus de la progression du joueur : achats de la boutique,
//! reliques et benedictions (bonus), difficulte et Sceaux de Ganon (malus).
use crate::defs::Stat;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RunMods {
    /// Bonus permanents ajoutes aux statistiques de depart.
    pub stats: Vec<(Stat, f32)>,
    /// Multiplicateurs appliques aux ennemis.
    pub enemy_hp: f32,
    pub enemy_damage: f32,
    pub enemy_speed: f32,
    /// Multiplicateur des boss (en plus de `enemy_hp`).
    pub boss_hp: f32,
    /// Multiplicateur du flux d'apparition et des vagues.
    pub spawn_rate: f32,
    /// Soin des coeurs ramasses (0 = aucun soin).
    pub heal: f32,
    /// Fees en bouteille : Link se releve avec la moitie de sa vie.
    pub revives: u32,
    /// Montee de niveau : relances (nouveaux choix) et passes (niveau sans recompense) restantes.
    pub rerolls: u32,
    pub skips: u32,
    /// Sorciere achetee a la Grande Fee : elle passe une fois par partie.
    pub witch: bool,
    /// 1.4.1 : rythme d'attaque des boss selon la difficulte (absent des replays d'avant : 1).
    #[serde(default = "one")]
    pub boss_tempo: f32,
    /// 1.5.0 : gain d'experience de la partie (difficulte), le meme pour toute l'equipe.
    #[serde(default = "one")]
    pub xp_rate: f32,
    /// 1.5.1 : Croissance retiree par les Sceaux (-0.3 = -30 % d'experience), a toute l'equipe : elle s'ajoute aux bonus de
    /// chacun, qui peuvent la rattraper.
    #[serde(default)]
    pub seal_growth: f32,
    /// 1.5.0 : apparitions en plus par minute de partie (0.02 = +2 % par minute), selon la difficulte.
    #[serde(default)]
    pub spawn_ramp: f32,
    /// 1.5.0 : la caverne du Mad Batter s'ouvre une fois par partie (benediction de la Grande Fee).
    #[serde(default)]
    pub cave: bool,
    /// 1.5.0 : armes et objets en moins (Sceau de la negativite), les memes pour toute l'equipe.
    #[serde(default)]
    pub slots_off: u32,
    /// 1.5.2 : benediction d'harmonie : chance, a chaque choix, qu'un partenaire de fusion de l'equipement soit propose d'office
    /// (`World::draw_offers`).
    #[serde(default)]
    pub kin: f32,
    /// 1.5.1 : personnage modifie par son joueur (menu Personnalisation) : ces caracteristiques et cette arme de depart
    /// remplacent les siennes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_stats: Option<Vec<(Stat, f32)>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_weapon: Option<String>,
    /// Master Quest : numero de la partie et heros garde (`quest.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<Box<crate::quest::Quest>>,
}

fn one() -> f32 {
    1.0
}

impl Default for RunMods {
    fn default() -> Self {
        RunMods {
            stats: Vec::new(),
            enemy_hp: 1.0,
            enemy_damage: 1.0,
            enemy_speed: 1.0,
            boss_hp: 1.0,
            spawn_rate: 1.0,
            heal: 1.0,
            revives: 0,
            // 2 de chaque par partie, plus la boutique et les reliques
            rerolls: 2,
            skips: 2,
            witch: false,
            boss_tempo: 1.0,
            xp_rate: 1.0,
            seal_growth: 0.0,
            spawn_ramp: 0.0,
            cave: false,
            slots_off: 0,
            kin: 0.0,
            own_stats: None,
            own_weapon: None,
            quest: None,
        }
    }
}
