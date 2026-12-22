//! Sauvegarde en ligne : envois, reponses et reunion avec la sauvegarde du serveur.
use super::*;

impl Game {
    /// Remplace le joueur actif (import, sauvegarde en ligne) : meme emplacement, enregistre aussitot.
    pub(super) fn adopt_profile(&mut self, ctx: &mut Ctx, mut p: Profile) -> bool {
        p.slot = self.profile.slot;
        p.keep_keys(&self.profile);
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
        let sent = self.online.cloud(op, id, key, data).is_some();
        if sent {
            self.cloud_id = id.to_string();
        }
        sent
    }

    /// Sauvegarde en ligne : reponses du serveur (lues hors partie), envoi apres chaque partie,
    /// relecture au lancement (et au changement de joueur). Deux appareils joues en meme temps : le
    /// serveur refuse l'envoi parti d'une version depassee, les deux progressions sont reunies et renvoyees.
    pub(super) fn cloud_frame(&mut self, ctx: &mut Ctx) {
        // ASTP_CLOUD_TEST : tests de la sauvegarde en ligne pilotes par --script (deux dossiers = deux appareils)
        static CLOUD_TEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let test = *CLOUD_TEST.get_or_init(|| std::env::var_os("ASTP_CLOUD_TEST").is_some());
        if self.opts.demo || (self.opts.scripted && !test) || self.opts.bench.is_some() || self.run_open {
            return;
        }
        if let Some((op, r)) = self.online.take_cloud() {
            self.cloud_reply(ctx, op, r);
        }
        let Some(c) = self.profile.cloud.clone() else { return };
        if self.online.cloud_busy() || ctx.real_time < self.cloud_retry {
            return;
        }
        if c.dirty {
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
        }
    }

    pub(super) fn cloud_reply(&mut self, ctx: &mut Ctx, op: CloudOp, r: Result<CloudReply, String>) {
        // reponse pour le joueur actif (pas un autre emplacement choisi entre-temps)
        let mine = self.profile.cloud.as_ref().is_some_and(|c| c.id == self.cloud_id);
        match (op, r) {
            (CloudOp::Create, Ok(rep)) => {
                self.profile.cloud = Some(profiles::CloudLink { id: rep.id, key: rep.key, rev: rep.rev, dirty: false, rupees: Some(self.profile.rupees), sent: None });
                self.cloud_checked = Some(self.profile.slot);
                self.profile.save_synced(&ctx.root);
                self.sfx(ctx, "relic");
                self.toast("ui.cloud.enabled");
            }
            (CloudOp::Join, Ok(rep)) => match Profile::import_code(&rep.data) {
                Some(mut p) => {
                    // l'ancien joueur reste a cote, au cas ou
                    let _ = storage::write(&ctx.root, &format!("profile_{}.before_link.ron", self.profile.slot + 1), &self.profile.to_text());
                    p.cloud = Some(profiles::CloudLink { id: rep.id, key: rep.key, rev: rep.rev, dirty: false, rupees: Some(p.rupees), sent: None });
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
            (CloudOp::Push { .. }, Ok(rep)) if mine && rep.error.is_some() => {
                // un autre appareil a envoye entre-temps : rien n'est ecrase, les deux sont reunies puis
                // renvoyees (reste `dirty`) sur la version du serveur
                let theirs = Profile::import_code(&rep.data);
                if let Some(o) = &theirs {
                    self.profile.merge_server(o, &rep.data);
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
                        if self.adopt_profile(ctx, p) {
                            self.toast("ui.cloud.synced");
                        }
                    }
                }
            }
            (CloudOp::Code, Ok(rep)) if mine => {
                self.cloud_code = Some((rep.code, ctx.real_time + 600.0));
                self.sfx(ctx, "save_code");
            }
            (CloudOp::Delete, Ok(_)) if mine => {
                self.profile.cloud = None;
                self.cloud_code = None;
                self.profile.save(&ctx.root);
                self.sfx(ctx, "confirm");
                self.toast("ui.cloud.disabled");
            }
            (_, Ok(_)) => {}
            // sauvegarde effacee depuis un autre appareil : le lien est retire, le joueur reste
            (_, Err(e)) if mine && op != CloudOp::Join && (e == "not_found" || e == "HTTP 404") => {
                self.profile.cloud = None;
                self.cloud_code = None;
                self.profile.save(&ctx.root);
                self.toast("ui.cloud.gone");
            }
            (CloudOp::Join, Err(_)) => {
                self.sfx(ctx, "error");
                self.toast("ui.cloud.bad_code");
            }
            (op, Err(e)) => {
                log::warn!("sauvegarde en ligne ({op:?}) : {e}");
                self.cloud_retry = ctx.real_time + 60.0;
                // demande du joueur : il voit l'echec ; envoi ou relecture automatique : nouvel essai sans bruit
                if matches!(op, CloudOp::Create | CloudOp::Code | CloudOp::Delete) {
                    self.sfx(ctx, "error");
                    self.toast("ui.cloud.failed");
                }
            }
        }
    }
}
