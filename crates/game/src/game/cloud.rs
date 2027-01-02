//! Sauvegarde en ligne : envois, reponses et reunion avec la sauvegarde du serveur.
use super::*;

/// Changements a la suite dans un menu (achats, tenues, favoris) : envoyes ensemble, au retour a l'ecran titre ou apres ce delai.
const BATCH: f64 = 15.0;

/// ASTP_CLOUD_TEST : tests de la sauvegarde en ligne pilotes par --script (deux dossiers = deux appareils).
pub(super) fn testing() -> bool {
    static CLOUD_TEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CLOUD_TEST.get_or_init(|| std::env::var_os("ASTP_CLOUD_TEST").is_some())
}

impl Game {
    /// Remplace le joueur actif (import, sauvegarde en ligne) : meme emplacement, enregistre aussitot.
    pub(super) fn adopt_profile(&mut self, ctx: &mut Ctx, mut p: Profile) -> bool {
        p.slot = self.profile.slot;
        p.claim = self.profile.claim;
        p.keep_keys(&self.profile);
        p.recover_arms(&self.content, &ctx.root);
        // enregistre d'abord : si l'ecriture echoue, le joueur actuel reste (rien de faux a l'ecran)
        if let Err(e) = p.try_save(&ctx.root) {
            log::warn!("enregistrement du profil impossible : {e}");
            self.sfx(ctx, "error");
            self.toast("ui.save_failed");
            return false;
        }
        self.profile = p;
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        true
    }

    /// Lance une requete de sauvegarde en ligne ; false si une autre est en cours.
    pub(super) fn cloud_send(&mut self, op: CloudOp, id: &str, key: &str, data: Option<String>) -> bool {
        let sent = self.online.cloud(op, id, key, data, (&self.profile.name, &self.profile.words)).is_some();
        if sent {
            self.cloud_id = id.to_string();
        }
        sent
    }

    /// Cree la sauvegarde en ligne du joueur actif ; `auto` : sans qu'il l'ait demande (rien ne s'affiche, la fee lui en parle).
    pub(super) fn cloud_create(&mut self, auto: bool) -> bool {
        let code = self.profile.export_code();
        let sent = self.cloud_send(CloudOp::Create { auto }, "", "", Some(code.clone()));
        if sent {
            self.cloud_slot = self.profile.slot;
            self.cloud_sent = Some((code, self.profile.rupees));
        }
        sent
    }

    /// Nouveau joueur dont le code permanent est connu et que la fee n'a pas encore donne.
    pub(super) fn words_due(&self) -> bool {
        self.profile.words_new && !self.profile.words_told && self.profile.cloud.is_some() && !self.profile.words.is_empty()
    }

    /// Sauvegarde en ligne : reponses du serveur (lues hors partie), creation pour un profil qui n'en a pas (1.5.1 ; sauf s'il
    /// l'a coupee), envoi apres chaque partie, relecture au lancement (et au changement de joueur). Deux appareils joues en meme temps : le
    /// serveur refuse l'envoi parti d'une version depassee, les deux progressions sont reunies et renvoyees.
    pub(super) fn cloud_frame(&mut self, ctx: &mut Ctx) {
        if self.opts.demo || self.opts.uicheck || (self.opts.scripted && !testing()) || self.opts.bench.is_some() || self.run_open || self.watch.is_some() {
            return;
        }
        if let Some((op, r)) = self.online.take_cloud() {
            self.cloud_reply(ctx, op, r);
        }
        if self.online.cloud_busy() || ctx.real_time < self.cloud_retry {
            return;
        }
        let Some(c) = self.profile.cloud.clone() else {
            if !self.profile.cloud_off && (matches!(self.state, State::Title { .. }) || (self.profile.words_new && matches!(self.state, State::Players { .. }))) {
                self.cloud_create(true);
            }
            return;
        };
        if c.dirty {
            // fin de partie, ecran titre : tout de suite ; dans un menu, ce qui se suit part ensemble
            let first = *self.cloud_dirty.get_or_insert(ctx.real_time);
            let now = matches!(self.state, State::Title { .. } | State::DlcTitle { .. } | State::Dead { .. } | State::Victory { .. } | State::Unlocks { .. });
            if !now && ctx.real_time - first < BATCH {
                return;
            }
            self.cloud_dirty = None;
            let code = self.profile.export_code();
            if self.cloud_send(CloudOp::Push { base: c.rev }, &c.id, &c.key, Some(code.clone())) {
                // garde sur le disque ce qui part : jeu ferme avant la reponse, le prochain lancement le reconnait
                let rupees = self.profile.rupees;
                if let Some(c) = &mut self.profile.cloud {
                    c.sent = Some((profiles::code_hash(&code), rupees));
                }
                self.profile.save_synced(&ctx.root);
                self.cloud_sent = Some((code, rupees));
            }
        } else if self.cloud_checked != Some(self.profile.slot) {
            self.cloud_checked = Some(self.profile.slot);
            self.cloud_send(CloudOp::Fetch, &c.id, &c.key, None);
        } else if self.profile.words.is_empty() && !std::mem::replace(&mut self.words_tried, true) {
            // sauvegarde en ligne d'avant la 1.5.1 : son code permanent
            self.cloud_send(CloudOp::Words, &c.id, &c.key, None);
        }
    }

    /// Code permanent demande dans l'onglet Sauvegarde : sa fenetre s'il est connu, sinon demande au serveur (la sauvegarde en
    /// ligne s'active au besoin) et la fenetre s'ouvre a la reponse (`words_wanted` ; faux : une autre requete est en cours).
    pub(super) fn show_words(&mut self) -> Option<State> {
        let c = self.profile.cloud.clone();
        if c.is_some() && !self.profile.words.is_empty() {
            return Some(State::Words { sel: 0, gift: false, shown: true });
        }
        self.words_wanted = match c {
            Some(c) => self.cloud_send(CloudOp::Words, &c.id, &c.key, None),
            None => self.cloud_create(false),
        };
        None
    }

    /// Progression du serveur, plus recente que la base de celle-ci : rien n'est ecrase, les deux sont reunies puis renvoyees
    /// (reste `dirty`) sur la version du serveur.
    fn join_server(&mut self, ctx: &mut Ctx, rep: CloudReply) {
        let theirs = Profile::import_code(&rep.data);
        if let Some(o) = &theirs {
            self.profile.merge_server(o, &rep.data);
            self.profile.recover_arms(&self.content, &ctx.root);
            chars::apply_skins(&mut self.content, &self.profile, &self.meta);
            self.toast("ui.cloud.merged");
        }
        // deja identique au serveur (notre envoi sans reponse) : rien a renvoyer
        let same = self.profile.export_code() == rep.data;
        if let Some(c) = &mut self.profile.cloud {
            c.rev = rep.rev;
            c.sent = None;
            c.dirty = !same;
            // base commune desormais : la version du serveur
            c.rupees = theirs.map(|o| o.rupees).or(c.rupees);
        }
        if same {
            self.profile.save_synced(&ctx.root);
        } else {
            self.profile.save(&ctx.root);
        }
    }

    pub(super) fn cloud_reply(&mut self, ctx: &mut Ctx, op: CloudOp, r: Result<CloudReply, String>) {
        // reponse pour le joueur actif (pas un autre emplacement choisi entre-temps)
        let mine = self.profile.cloud.as_ref().is_some_and(|c| c.id == self.cloud_id);
        let create = matches!(op, CloudOp::Create { .. });
        // autre joueur choisi pendant la creation : elle est a l'autre, sur le disque
        if create && self.cloud_slot != self.profile.slot {
            if let (Ok(rep), Some(mut p)) = (r, Profile::load_slot(&ctx.root, self.cloud_slot)) {
                p.cloud = Some(profiles::CloudLink { id: rep.id, key: rep.key, rev: rep.rev, dirty: true, rupees: self.cloud_sent.take().map(|s| s.1), sent: None });
                p.words = rep.words;
                p.cloud_off = false;
                p.save_synced(&ctx.root);
            }
            return;
        }
        let wanted = (create || op == CloudOp::Words) && std::mem::take(&mut self.words_wanted);
        if let Ok(rep) = r.as_ref() {
            self.cloud_fails = 0;
            // code permanent : toujours celui du serveur
            if !rep.words.is_empty() && (create || (mine && !matches!(op, CloudOp::Join | CloudOp::Recover))) && rep.words != self.profile.words {
                self.profile.words = rep.words.clone();
                self.profile.save_synced(&ctx.root);
            }
            if wanted {
                if rep.words.is_empty() {
                    self.sfx(ctx, "error");
                    self.toast("ui.cloud.failed");
                } else if matches!(self.state, State::Records { tab: records::TAB_SAVE, .. }) {
                    self.state = State::Words { sel: 0, gift: false, shown: true };
                    self.profile.words_told = true;
                    self.hub_toast.1 = 0.0;
                    self.sfx(ctx, "save_code");
                }
            }
        }
        match (op, r) {
            (CloudOp::Create { auto }, Ok(rep)) => {
                // change pendant l'envoi (achat...) : reste a envoyer
                let sent = self.cloud_sent.take();
                let same = sent.as_ref().is_some_and(|s| s.0 == self.profile.export_code());
                let rupees = Some(sent.map_or(self.profile.rupees, |s| s.1));
                self.profile.cloud = Some(profiles::CloudLink { id: rep.id, key: rep.key, rev: rep.rev, dirty: !same, rupees, sent: None });
                self.profile.cloud_off = false;
                self.cloud_checked = Some(self.profile.slot);
                self.profile.save_synced(&ctx.root);
                // demandee par le code permanent : sa fenetre s'est ouverte
                if !wanted && !auto {
                    self.sfx(ctx, "relic");
                    self.toast("ui.cloud.enabled");
                }
            }
            // code de la sauvegarde deja liee ici : les deux progressions sont reunies, rien de cet appareil ne se perd
            (CloudOp::Join | CloudOp::Recover, Ok(rep)) if self.profile.cloud.as_ref().is_some_and(|c| c.id == rep.id) => self.join_server(ctx, rep),
            (CloudOp::Join | CloudOp::Recover, Ok(rep)) => match Profile::import_code(&rep.data) {
                Some(mut p) => {
                    // l'ancien joueur reste a cote, au cas ou
                    let _ = storage::write(&ctx.root, &format!("profile_{}.before_link.ron", self.profile.slot + 1), &self.profile.to_text());
                    p.cloud = Some(profiles::CloudLink { id: rep.id, key: rep.key, rev: rep.rev, dirty: false, rupees: Some(p.rupees), sent: None });
                    p.words = rep.words;
                    if self.adopt_profile(ctx, p) {
                        self.cloud_checked = Some(self.profile.slot);
                        self.sfx(ctx, "relic");
                        self.toast("ui.cloud.linked");
                    }
                }
                None => {
                    self.sfx(ctx, "error");
                    self.toast("ui.cloud.bad_code");
                }
            },
            // un autre appareil a envoye entre-temps
            (CloudOp::Push { .. }, Ok(rep)) if mine && rep.error.is_some() => self.join_server(ctx, rep),
            (CloudOp::Push { .. }, Ok(rep)) if mine => {
                // change pendant l'envoi (achat...) : reste a envoyer
                let sent = self.cloud_sent.take();
                let same = sent.as_ref().is_some_and(|s| s.0 == self.profile.export_code());
                if let Some(c) = &mut self.profile.cloud {
                    c.rev = rep.rev;
                    c.sent = None;
                    c.dirty = !same;
                    c.rupees = sent.map(|s| s.1).or(c.rupees);
                }
                self.profile.save_synced(&ctx.root);
            }
            (CloudOp::Fetch, Ok(rep)) if mine => {
                // plus recente sur le serveur (jouee sur un autre appareil) et rien a envoyer ici
                let c = self.profile.cloud.clone().unwrap_or_default();
                if rep.rev > c.rev && !c.dirty {
                    if let Some(mut p) = Profile::import_code(&rep.data) {
                        p.cloud = Some(profiles::CloudLink { rev: rep.rev, rupees: Some(p.rupees), ..c });
                        p.words = self.profile.words.clone();
                        if self.adopt_profile(ctx, p) {
                            self.toast("ui.cloud.synced");
                        }
                    }
                }
            }
            (CloudOp::Code, Ok(rep)) if mine => {
                self.cloud_code = Some((rep.code, ctx.real_time + 600.0, self.cloud_id.clone()));
                self.sfx(ctx, "save_code");
            }
            (CloudOp::Delete, Ok(_)) if mine => {
                self.profile.cloud = None;
                self.profile.cloud_off = true;
                self.cloud_code = None;
                self.profile.save(&ctx.root);
                self.sfx(ctx, "confirm");
                self.toast("ui.cloud.disabled");
            }
            (_, Ok(_)) => {}
            // sauvegarde effacee depuis un autre appareil : le lien est retire, le joueur reste
            (_, Err(e)) if mine && !matches!(op, CloudOp::Join | CloudOp::Recover) && (e == "not_found" || e == "HTTP 404") => {
                self.profile.cloud = None;
                self.profile.cloud_off = true;
                self.cloud_code = None;
                self.profile.save(&ctx.root);
                self.toast("ui.cloud.gone");
            }
            (CloudOp::Join | CloudOp::Recover, Err(e)) => {
                // un bon code n'est pas dit faux parce que le serveur ne repond pas
                let bad = matches!(e.as_str(), "bad_code" | "not_found" | "HTTP 404");
                self.sfx(ctx, "error");
                self.toast(if bad { "ui.cloud.bad_code" } else { "ui.cloud.failed" });
            }
            (op, Err(e)) => {
                log::warn!("sauvegarde en ligne ({op:?}) : {e}");
                // serveur injoignable : nouvel essai apres une minute, puis deux, quatre... une heure au plus
                self.cloud_retry = ctx.real_time + 60.0 * f64::from(1u32 << self.cloud_fails.min(6));
                self.cloud_fails += 1;
                // demande du joueur : il voit l'echec ; envoi ou relecture automatique : nouvel essai sans bruit
                if wanted || matches!(op, CloudOp::Create { auto: false } | CloudOp::Code | CloudOp::Delete) {
                    self.sfx(ctx, "error");
                    self.toast("ui.cloud.failed");
                }
            }
        }
    }
}
