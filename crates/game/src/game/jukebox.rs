//! Juke-box : extrait d'une musique avant l'achat, et mode aleatoire (« Aleatoire », premiere ligne) dans les menus hors partie :
//! une autre musique a chaque lancement, puis la suivante en douceur a la fin de chacune.
use super::*;

/// Extrait : environ 5 s entendues (depart differe et fondu d'entree compris), puis la musique du menu revient en fondu.
const PREVIEW: f64 = 5.5;
/// Passages d'une musique a l'autre : extinction de l'ancienne ; depart de la nouvelle et son fondu d'entree (secondes).
type Blend = (f32, (f32, f32));
const TO_PREVIEW: Blend = (0.6, (0.5, 1.5));
const AT_END: Blend = (3.0, (2.0, 2.0));
pub(super) const SKIP: Blend = (0.8, (0.6, 0.6));
/// Au hasard, une musique passe en entier ; une courte reprend sa boucle jusque-la.
const AT_LEAST: f64 = 40.0;
/// Secondes avant la fin ou la suivante est tiree (navigateur : le temps de la telecharger).
const AHEAD: f64 = 12.0;

/// Mode aleatoire : musique en cours (vide : pas encore tiree), la suivante si elle l'est deja, celles deja passees.
#[derive(Default)]
pub(super) struct Shuffle {
    pub now: String,
    next: Option<String>,
    heard: Vec<String>,
}

/// Duree d'ecoute : jusqu'au bout de sa boucle, reprise tant qu'elle n'a pas dure `AT_LEAST`.
fn play_time(def: &engine::audio::MusicDef) -> f64 {
    let Some(end) = def.loop_end else { return 2.0 * AT_LEAST };
    let turn = (end - def.loop_start).max(1.0);
    end + ((AT_LEAST - end) / turn).ceil().max(0.0) * turn
}

impl Game {
    /// Musique de l'ecran titre : celle tiree au hasard, celle choisie au juke-box, sinon celle par defaut.
    pub(super) fn menu_music(&mut self) -> String {
        if self.profile.shuffle {
            if !shop::shuffle_pool(&self.meta, &self.profile).contains(&self.shuffle.now.as_str()) {
                let last = if self.shuffle.now.is_empty() { self.settings.last_track.clone() } else { self.shuffle.now.clone() };
                self.draw_track(&last);
            }
            if !self.shuffle.now.is_empty() {
                return self.shuffle.now.clone();
            }
        }
        shop::title_music(&self.meta, &self.profile).map(str::to_string).unwrap_or_else(|| self.audio_cfg.menu_music.clone())
    }

    /// Tire la musique suivante, autre que `last` ; faux s'il n'y en a pas d'autre (celle qui reste au juke-box est alors prise).
    pub(super) fn draw_track(&mut self, last: &str) -> bool {
        let pool = shop::shuffle_pool(&self.meta, &self.profile);
        let ready = self.shuffle.next.take().filter(|id| id != last && pool.contains(&id.as_str()));
        match ready.or_else(|| shop::next_track(&pool, &mut self.shuffle.heard, last, &mut self.rng)) {
            Some(id) => {
                self.shuffle.now = id;
                true
            }
            None => {
                self.shuffle.now = pool.first().map_or(String::new(), |t| t.to_string());
                false
            }
        }
    }

    /// Piste du juke-box en cours ; la musique du titre par defaut a son propre nom pour le meme fichier.
    fn track_playing(&self, ctx: &Ctx) -> String {
        let Some(id) = ctx.audio.music_id() else { return String::new() };
        let file = |id: &str| self.audio_cfg.music_def(id).map(|d| d.file);
        if self.meta.jukebox.iter().any(|t| t.id == id) {
            return id.to_string();
        }
        self.meta.jukebox.iter().find(|t| file(&t.id) == file(id)).map_or(String::new(), |t| t.id.clone())
    }

    /// Passe a une autre musique du mode aleatoire.
    pub(super) fn next_music(&mut self, ctx: &mut Ctx, how: Blend) {
        let last = self.track_playing(ctx);
        self.music_since = ctx.real_time;
        if self.draw_track(&last) {
            let id = self.shuffle.now.clone();
            self.blend(ctx, &id, how);
        }
    }

    fn blend(&mut self, ctx: &mut Ctx, id: &str, (out, start): Blend) {
        if let Some(def) = self.audio_cfg.music_def(id) {
            let root = ctx.root.clone();
            ctx.audio.blend_music(id, &def, &root, out, start);
            self.music_since = ctx.real_time;
        }
    }

    /// Mode aleatoire dans les menus hors partie : la suivante a la fin de la musique en cours, ou tout de suite (`skip`).
    pub(super) fn tick_shuffle(&mut self, ctx: &mut Ctx, skip: bool) {
        // ailleurs (partie, scene, extrait) une autre musique passe ; les menus du DLC gardent la leur
        if !self.profile.shuffle || self.dlc || !self.state.in_title() || ctx.audio.music_id() != Some(self.shuffle.now.as_str()) {
            return;
        }
        let Some(def) = self.audio_cfg.music_def(&self.shuffle.now) else { return };
        // une lettre tapee ou une touche en cours de choix n'est pas la touche « suivante »
        let skip = skip && !matches!(self.state, State::NameEntry { .. } | State::Controls { wait: Some(_), .. });
        let left = self.music_since + play_time(&def) - ctx.real_time;
        if skip {
            self.next_music(ctx, SKIP);
            self.sfx(ctx, "cursor");
            if let State::Title { .. } = self.state {
                let name = shop::localized_track(&self.lang, &self.shuffle.now);
                self.title_note = (self.lang.get("ui.jukebox.playing").replace("{t}", &name), 3.0);
            }
        } else if left <= 0.0 {
            self.next_music(ctx, AT_END);
        } else if left < AHEAD && self.shuffle.next.is_none() {
            let pool = shop::shuffle_pool(&self.meta, &self.profile);
            self.shuffle.next = shop::next_track(&pool, &mut self.shuffle.heard, &self.shuffle.now, &mut self.rng);
            if let Some(def) = self.shuffle.next.as_ref().and_then(|id| self.audio_cfg.music_def(id)) {
                ctx.audio.prefetch(&def);
            }
        }
    }

    /// « Suivante », avec sa touche (R2, M ; rien au tactile).
    pub(super) fn next_label(&self, ctx: &Ctx) -> String {
        let label = self.lang.get("ui.jukebox.next");
        match ctx.input.last_device {
            Device::Touch => label.to_string(),
            Device::Gamepad => format!("{label} (R2)"),
            _ => format!("{label} (M)"),
        }
    }

    /// Extrait d'une musique du juke-box (la musique du menu reprend ensuite, voir `tick_preview`).
    pub(super) fn preview_track(&mut self, ctx: &mut Ctx, k: usize) {
        let id = self.meta.jukebox[k].id.clone();
        self.blend(ctx, &id, TO_PREVIEW);
        self.jukebox_try = Some((k, ctx.real_time));
        self.jukebox_playing = true;
        self.sfx(ctx, "cursor");
    }

    /// Fin de l'extrait (duree ecoulee ou juke-box quitte) : la musique du menu revient en fondu.
    pub(super) fn tick_preview(&mut self, ctx: &mut Ctx) {
        let Some((_, t0)) = self.jukebox_try else { return };
        let here = matches!(self.state, State::Shop { tab: shop::TAB_JUKEBOX, .. });
        if self.jukebox_playing && (!here || ctx.real_time - t0 >= PREVIEW) {
            self.jukebox_playing = false;
            let id = self.menu_music();
            self.play_music(ctx, &id, if here { 1.2 } else { 0.5 });
        }
        if !here {
            self.jukebox_try = None;
        }
    }

    /// Captures et controle des ecrans : mode aleatoire, huit musiques d'A Link to the Past (dont une retiree) et trois de The Minish Cap.
    pub(super) fn random_music(&mut self) {
        let mc = self.meta.jukebox.iter().filter(|t| t.minish()).take(3);
        let ids: Vec<String> = self.meta.jukebox.iter().take(8).chain(mc).map(|t| t.id.clone()).collect();
        self.profile.shuffle_off = [ids[2].clone()].into();
        self.shuffle.now = ids[4].clone();
        self.profile.jukebox.extend(ids);
        self.profile.shuffle = true;
    }

    /// Juke-box : ligne validee (`k` : 0 pour « Aleatoire », puis les musiques), une fois le profil change : la musique suit.
    pub(super) fn jukebox_done(&mut self, ctx: &mut Ctx, k: usize) {
        // achetee pendant son extrait : elle continue sans repartir du debut
        let tried = self.jukebox_try.take().map(|t| t.0 + 1);
        self.jukebox_playing = false;
        if self.profile.shuffle && k == 0 {
            return self.next_music(ctx, SKIP);
        }
        if self.profile.shuffle && tried == Some(k) {
            self.shuffle.now = self.meta.jukebox[k - 1].id.clone();
        }
        let id = self.menu_music();
        self.play_music(ctx, &id, 0.4);
    }
}

#[test]
fn a_track_plays_to_its_end() {
    let def = |a, b| engine::audio::MusicDef { file: String::new(), loop_start: a, loop_end: Some(b), looping: true, volume: 1.0 };
    assert_eq!(play_time(&def(50.0, 122.0)), 122.0);
    // courte : sa boucle reprend, et la musique s'arrete au bout d'un tour
    let t = play_time(&def(9.7, 14.5));
    assert!((AT_LEAST..AT_LEAST + 4.8).contains(&t) && (((t - 14.5) / 4.8).fract() < 1e-6 || ((t - 14.5) / 4.8).fract() > 1.0 - 1e-6), "{t}");
}
