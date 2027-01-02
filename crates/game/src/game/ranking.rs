//! Classements, defi du jour et publication des parties.
use super::*;

impl Game {
    /// Publie une partie (`name` : pseudo ; coop : les pseudos de l'equipe sont dans la partie).
    /// `text` : son replay s'il est encore en memoire, sinon son fichier.
    pub(super) fn publish(&mut self, ctx: &mut Ctx, map: String, rec: ScoreRecord, name: String, text: Option<String>) {
        let text = text.or_else(|| rec.replay.as_ref().and_then(|k| storage::read(&ctx.root, &replay::file(k))));
        self.publish_slot = self.profile.slot;
        self.online.submit(self.submission(map.clone(), &rec, name, text));
        self.publishing = Some((map, rec));
        self.sfx(ctx, "confirm");
        self.hub_toast = (self.lang.get("ui.publishing").to_string(), 30.0);
    }

    /// Lance le defi du jour (personnage, stage et graine du serveur) ; faux si ce jeu ne les connait pas.
    pub(super) fn start_daily(&mut self, ctx: &mut Ctx, d: &online::Daily) -> bool {
        if !self.content.characters.contains_key(&d.character) || !self.content.maps.contains_key(&d.map) {
            return false;
        }
        // 1.4.2 : difficulte du jour (Difficile ou Heros), inconnue de ce jeu : pas de defi
        if d.difficulty >= self.meta.difficulties.len() {
            return false;
        }
        let mut rules = Profile::new();
        rules.difficulty = d.difficulty;
        // le serveur ne tire jamais le Sceau du hasard ; un Sceau inconnu de ce jeu ferait refuser l'envoi
        rules.seals = d.seals.iter().filter(|id| self.meta.seals.iter().any(|s| s.id == **id)).cloned().collect();
        rules.equipped = self.meta.daily_relics(d.seed);
        rules.relics = rules.equipped.iter().cloned().collect();
        // 1.5.2 : toute la boutique et toutes les benedictions pour tous, a la place de celles du joueur (rien ne se
        // cumule) ; 1.4.2 : toutes les armes a debloquer le sont aussi
        let all = self.meta.all_bought();
        (rules.shop, rules.blessings) = (all.shop, all.blessings);
        rules.weapons = self.content.weapon_ids.iter().zip(&self.content.weapons).filter(|(_, w)| w.unlock.is_some()).map(|(id, _)| id.clone()).collect();
        self.opts.character = d.character.clone();
        self.set_map(ctx, &d.map);
        self.opts.seed = d.seed;
        self.daily = Some(DailyRun { day: d.day, rules });
        self.restart(ctx);
        // partie prete et figee derriere le resume des regles ; 1.3.0 : apres l'arrivee du heros
        let intro = State::DailyIntro { t: 0.0, sel: 0, held: 0.0 };
        if matches!(self.state, State::Arrival { .. }) {
            self.after_arrival = Some(intro);
        } else {
            self.state = intro;
        }
        true
    }

    /// 1.1.2 : le defi du jour s'ouvre une fois le 5e stage gagne.
    pub(super) fn daily_open(&self) -> bool {
        // un prestige ne le referme pas : il fait partie de ce que le joueur garde
        self.profile.prestige > 0 || self.stage_ids.get(DAILY_UNLOCK_STAGE).is_some_and(|id| self.profile.won(id))
    }

    pub(super) fn dlc_open(&self) -> bool {
        stages::dlc_open(&self.stage_ids, &self.profile)
    }

    /// Quatre premiers stages gagnes, pas encore le cinquieme, ni difficulte au-dessus du Normal ni Sceau.
    pub(super) fn proud_due(&self) -> bool {
        let p = &self.profile;
        p.difficulty <= 1 && p.seals.is_empty() && !self.daily_open() && self.stage_ids.len() > 4 && self.stage_ids[..4].iter().all(|s| p.won(s))
    }

    /// Nom du stage qui ouvre le defi du jour.
    pub(super) fn daily_stage_name(&self) -> String {
        self.stage_ids.get(DAILY_UNLOCK_STAGE).map_or_else(String::new, |id| self.lang.get(&format!("map.{id}.name")).to_string())
    }

    /// Defi du jour lu sur le serveur, pret a jouer ; sinon le texte a afficher (aucun : lecture en cours).
    fn daily_ready(&mut self, ctx: &mut Ctx) -> Result<online::Daily, Option<&'static str>> {
        if !self.daily_open() {
            self.sfx(ctx, "error");
            return Err(Some("ui.daily_locked"));
        }
        let d = match self.online.daily.get() {
            NetStatus::Done(d) => d,
            NetStatus::Failed(_) => {
                // nouvel essai de lecture
                self.online.fetch_daily(true);
                self.sfx(ctx, "error");
                return Err(Some("ui.daily_offline"));
            }
            _ => return Err(None),
        };
        // defi ferme depuis la lecture : relu d'abord
        if d.day != crate::profile::today() {
            self.online.fetch_daily(true);
            self.sfx(ctx, "error");
            return Err(Some("ui.daily_over"));
        }
        Ok(d)
    }

    /// « Defi du jour » a l'ecran titre : la garde-robe du personnage du jour s'il a plusieurs tenues ou le joueur des auras, sinon la partie.
    pub(super) fn open_daily(&mut self, ctx: &mut Ctx) -> State {
        match self.daily_ready(ctx) {
            Ok(d) if self.content.characters.get(&d.character).is_some_and(|c| c.skins.len() > 1 || crate::aura::owned(&self.profile, &self.stage_ids) > 0) && self.content.maps.contains_key(&d.map) => {
                self.sfx(ctx, "confirm");
                let pick = chars::skin(&self.content.characters[&d.character], &self.profile, &d.character, &self.meta);
                State::DailyDress { t: 0.0, who: d.character, pick, since: 9.0, got: None, ask: None }
            }
            Ok(d) => self.go_daily(ctx, &d),
            Err(key) => self.daily_note(key),
        }
    }

    fn daily_note(&mut self, key: Option<&'static str>) -> State {
        self.title_note = (self.lang.get(key.unwrap_or("ui.daily_loading")).to_string(), 4.0);
        State::Title { sel: TITLE_DAILY }
    }

    fn go_daily(&mut self, ctx: &mut Ctx, d: &online::Daily) -> State {
        if self.start_daily(ctx, d) {
            self.sfx(ctx, "confirm");
            return std::mem::replace(&mut self.state, State::Playing);
        }
        self.sfx(ctx, "error");
        self.daily_note(Some("ui.daily_update"))
    }

    /// Les tenues du personnage du jour et celles que le joueur possede.
    pub(super) fn dress(&self, who: &str) -> present::Dress {
        let def = &self.content.characters[who];
        let outfits = chars::looks(def).into_iter().map(|(sprite, color)| present::Outfit {
            name: if color.is_empty() { chars::name(&self.lang, who) } else { self.lang.get(&format!("skin.{color}")).to_string() },
            price: chars::skin_price(&self.meta, &self.profile, &sprite),
            sprite,
        });
        present::Dress {
            name: chars::name(&self.lang, who),
            look: present::Look { sprite: def.sprite.clone(), side_left: def.side_faces_left, aura: crate::custom::aura(&self.profile, who) },
            outfits: outfits.collect(),
            auras: crate::aura::owned(&self.profile, &self.stage_ids) > 0,
            rupees: self.profile.rupees,
        }
    }

    /// La garde-robe avant le defi : choisir une tenue, l'acheter, partir. Le personnage du jour est prete a tous : ses tenues
    /// s'achetent meme s'il n'est pas encore debloque.
    #[allow(clippy::type_complexity)]
    pub(super) fn update_dress(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, (t, who, mut pick, since, got, ask): (f32, String, usize, f32, Option<f32>, Option<usize>)) -> State {
        let (t, mut since, mut got) = (t + dt, since + dt, got.map(|g| g + dt));
        let looks = chars::looks(&self.content.characters[&who]);
        let (n, sprite) = (looks.len(), looks[pick].0.clone());
        if let Some(mut ans) = ask {
            let (answer, moved) = fairy_tip::question(ctx, &self.skin_question(&who, pick)).input(nav, &mut ans);
            if moved {
                self.sfx(ctx, "cursor");
            }
            match answer {
                Some(1) => match chars::skin_price(&self.meta, &self.profile, &sprite) {
                    Some(p) if p <= self.profile.rupees => {
                        self.profile.rupees -= p;
                        self.profile.wardrobe.insert(sprite);
                        self.wear(ctx, &who, pick);
                        self.sfx(ctx, "buy");
                        self.sfx(ctx, "reward_twinkle");
                        got = Some(0.0);
                    }
                    _ => self.sfx(ctx, "error"),
                },
                Some(_) => self.sfx(ctx, "dialog_close"),
                None => return State::DailyDress { t, who, pick, since, got, ask: Some(ans) },
            }
            return State::DailyDress { t, who, pick, since, got, ask: None };
        }
        match present::dress_input(nav, ctx.view, n, pick, crate::aura::owned(&self.profile, &self.stage_ids) > 0) {
            present::DressAct::None => {}
            present::DressAct::Pick(k) => {
                self.sfx(ctx, "cursor");
                (pick, since, got) = (k, 0.0, None);
            }
            present::DressAct::Aura(next) => {
                self.sfx(ctx, "cursor");
                crate::custom::next_aura(&mut self.profile, &self.stage_ids, &who, next);
            }
            present::DressAct::Back => {
                // l'aura choisie reste
                self.profile.save(&ctx.root);
                self.sfx(ctx, "dialog_close");
                return State::Title { sel: TITLE_DAILY };
            }
            present::DressAct::Go => match chars::skin_price(&self.meta, &self.profile, &sprite) {
                None => {
                    self.wear(ctx, &who, pick);
                    return match self.daily_ready(ctx) {
                        Ok(d) => self.go_daily(ctx, &d),
                        Err(key) => self.daily_note(key),
                    };
                }
                Some(p) if p <= self.profile.rupees => {
                    self.sfx(ctx, "dialog_open");
                    return State::DailyDress { t, who, pick, since, got, ask: Some(0) };
                }
                Some(_) => self.sfx(ctx, "error"),
            },
        }
        State::DailyDress { t, who, pick, since, got, ask: None }
    }

    /// Tenue portee (deja a lui), enregistree si elle change.
    fn wear(&mut self, ctx: &Ctx, who: &str, pick: usize) {
        self.profile.skins.insert(who.to_string(), pick);
        self.profile.save(&ctx.root);
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
    }

    /// Reponse du serveur a un envoi du joueur de l'emplacement `slot` : lui, ou, s'il a laisse sa place entre-temps, son profil sur
    /// le disque.
    fn for_player(&mut self, root: &std::path::Path, slot: usize, f: impl FnOnce(&mut Profile)) {
        if slot == self.profile.slot {
            f(&mut self.profile);
            self.profile.save(root);
        } else if let Some(mut p) = Profile::load_slot(root, slot) {
            f(&mut p);
            p.save(root);
            self.slots = profiles::all_slots(root);
        }
    }

    /// Cle du joueur creee par le serveur a son premier envoi (fait sous le nom du profil).
    fn adopt_key(&mut self, root: &std::path::Path, slot: usize, key: Option<String>) {
        let Some(key) = key else { return };
        self.for_player(root, slot, |p| {
            if p.player_key.is_empty() {
                p.player_key = key;
                p.named_online = p.name.clone();
            }
        });
    }

    /// Profil renomme depuis son dernier envoi, effet du pseudo change, ou cles d'autres appareils a rattacher : ses parties en
    /// ligne prennent le nom du profil. Refus (hors ligne, trop d'envois) : nouvel essai une minute apres.
    pub(super) fn sync_name(&mut self, ctx: &Ctx, dt: f32) {
        self.rename_wait -= dt;
        let p = &self.profile;
        let due = p.named_online != p.name || !p.old_keys.is_empty() || p.title_due;
        if self.rename_wait <= 0.0 && matches!(self.state, State::Title { .. }) && !p.player_key.is_empty() && due {
            self.rename_wait = f32::INFINITY;
            self.online.rename(&p.player_key, &p.name, &p.old_keys, p.badge());
            self.rename_title = p.badge();
            self.rename_name = p.name.clone();
            self.rename_old = p.old_keys.clone();
        }
        if let Some(r) = self.online.renamed.take() {
            match r {
                // le profil a pu changer entre-temps : seuls le nom et les cles envoyes sont confirmes
                Ok(rep) if rep.ok => {
                    self.profile.named_online = std::mem::take(&mut self.rename_name);
                    let sent = std::mem::take(&mut self.rename_old);
                    self.profile.old_keys.retain(|k| !sent.contains(k));
                    if self.rename_title == self.profile.badge() {
                        self.profile.title_due = false;
                    }
                    // les classements deja lus montrent l'ancien nom ou effet
                    self.online.refresh();
                    self.profile.save(&ctx.root);
                    self.rename_wait = 0.0;
                }
                other => {
                    log::info!("renommage en ligne refuse : {other:?}");
                    if matches!(&other, Ok(rep) if rep.error.as_deref() == Some("name_taken")) {
                        self.title_note = (self.lang.get("ui.net.name_taken").to_string(), 8.0);
                    } else {
                        self.rename_wait = 60.0;
                    }
                }
            }
        }
    }

    /// Reponses du serveur du defi du jour : place d'une partie envoyee, recompenses reclamees. Au premier
    /// passage, demande les recompenses des defis termines auxquels ce joueur a participe.
    pub(super) fn poll_daily(&mut self, ctx: &mut Ctx) {
        let today = crate::profile::today();
        // le menu titre affiche le personnage du defi (relu seulement a la demande apres un echec)
        if matches!(self.state, State::Title { .. }) && matches!(self.online.daily.get(), NetStatus::Idle) {
            self.online.fetch_daily(false);
        }
        // une demande par joueur et par lancement, refaite plus tard apres un echec ou tant que des parties sont a verifier
        let key = self.profile.player_key.clone();
        let due = (self.claim_asked != key || ctx.real_time >= self.claim_at) && !key.is_empty() && self.profile.daily_days.iter().any(|&d| d < today);
        if due && !matches!(self.online.claim.get(), NetStatus::Busy) {
            // reponse d'un autre joueur du meme jeu : oubliee, la meme demande la lui redonnera
            self.online.claim.take();
            let token = self.profile.daily_claim();
            self.profile.save_synced(&ctx.root);
            self.online.claim_daily(&key, token);
            (self.claim_asked, self.claim_at) = (key.clone(), f64::INFINITY);
        }
        if let Some(r) = self.online.daily_sent.take() {
            let msg = match r {
                Ok(rep) => {
                    if let (Some((map, score)), true) = (self.daily_run.take(), rep.record && self.daily_slot == self.profile.slot) {
                        self.world_rec.push_back(self.world_record(&map, score, self.profile.shown_name(), true));
                    }
                    self.adopt_key(&ctx.root, self.daily_slot, rep.key);
                    self.online.fetch_daily(true);
                    self.lang.get("ui.daily_rank").replace("{n}", &rep.rank.unwrap_or(0).to_string())
                }
                Err(e) => {
                    log::info!("defi du jour refuse : {e}");
                    let key = match e.as_str() {
                        "daily_over" => "ui.daily_over",
                        "bad_name" => "ui.net.bad_name",
                        "name_taken" => "ui.net.name_taken",
                        "rate_limited" => "ui.net.rate_limited",
                        "old_version" => "ui.net.old_version",
                        _ => "ui.daily_failed",
                    };
                    self.lang.get(key).to_string()
                }
            };
            self.title_note = (msg.clone(), 8.0);
            self.hub_toast = (msg, 5.0);
        }
        // les rubis vont au joueur qui les a demandes : s'il a laisse sa place, il les redemandera a son retour
        let reply = if self.claim_asked == key { self.online.claim.take() } else { None };
        if reply.as_ref().is_some_and(|r| !r.as_ref().is_ok_and(|c| c.ok)) {
            self.claim_at = ctx.real_time + 300.0;
        } else if let Some(Ok(c)) = reply {
            if !c.pending.is_empty() {
                // le serveur verifie les parties toutes les 15 min
                self.claim_at = ctx.real_time + 900.0;
            }
            let total = self.profile.daily_paid(&c, today);
            if total > 0 {
                // podium : jours payes plus que la participation
                let podium = c.rewards.iter().filter(|r| r.rupees > crate::online::PARTICIPATION).map(|r| r.rank).min();
                let who = c.rewards.iter().rev().find_map(|r| r.character.clone()).unwrap_or_else(|| self.opts.character.clone());
                let party = self.party(ctx, total, podium, &who);
                self.daily_party = Some((party, ctx.real_time));
            }
            self.profile.save(&ctx.root);
        }
    }

    /// Records du monde tenus a la sortie de la 1.6.1 : demandes une fois par cle, puis payes.
    pub(super) fn ask_champions(&mut self, ctx: &mut Ctx) {
        let key = self.profile.player_key.clone();
        if self.champ_asked != key {
            // reponse d'un autre joueur du meme jeu : oubliee, elle sera redemandee
            if matches!(self.online.champions.get(), NetStatus::Busy) {
                return;
            }
            self.online.champions.take();
            self.online.champions(&key, false);
            self.champ_asked = key;
            return;
        }
        let Some(Ok(c)) = self.online.champions.take().filter(|r| r.as_ref().is_ok_and(|c| c.ok)) else { return };
        let (n, total) = (c.records.len() as u64, c.records.iter().map(|r| r.amount).sum());
        self.profile.champ_paid(total);
        if n == 0 {
            self.profile.save(&ctx.root);
            return;
        }
        // pas enregistres (disque plein) : le serveur ne les raye pas, ils seront redonnes au prochain lancement
        if self.profile.try_save(&ctx.root).is_ok() {
            self.online.champions(&key, true);
        }
    }

    /// Ceremonie des recompenses du defi : le personnage `who`, et trois ennemis volants (pas des boss) au hasard a ses trousses.
    pub(super) fn party(&self, ctx: &Ctx, rupees: u64, podium: Option<u32>, who: &str) -> crate::dailyparty::Party {
        use sim::horde::FACE_RIGHT;
        let hero = self.content.characters.get(who).map(|d| crate::visuals::CharVis::new(&ctx.atlas, d));
        let runner = hero.as_ref().map(|v| v.pick(FACE_RIGHT, true));
        let face = hero.map(|v| v.pick(sim::horde::FACE_DOWN, true).0);
        let fliers: Vec<usize> = (0..self.content.enemies.len()).filter(|&k| self.content.enemies[k].flying && !self.content.enemies[k].boss).collect();
        let seed = (ctx.real_time * 1000.0) as u32 ^ rupees as u32;
        let chasers = (0..3usize.min(fliers.len()))
            .map(|i| fliers[(seed.wrapping_mul(2654435761).wrapping_add(i as u32 * 7919) >> 8) as usize % fliers.len()])
            .map(|k| self.vis.enemies[k].pick(FACE_RIGHT, 0.0, false))
            .collect();
        crate::dailyparty::Party { rupees, podium, runner, face, chasers, seed }
    }

    /// Partie telle qu'envoyee au classement (`name` : pseudo ; coop : les pseudos sont dans la partie).
    pub(super) fn submission(&self, map: String, rec: &ScoreRecord, name: String, replay: Option<String>) -> Submission {
        Submission {
            map,
            version: rec.version.clone(),
            name,
            score: rec.score,
            time: rec.time,
            kills: rec.kills,
            level: rec.level,
            bosses: rec.bosses,
            won: rec.won,
            character: rec.character.clone(),
            difficulty: rec.difficulty,
            mult: rec.mult,
            kw: rec.kw,
            bk: rec.boss.map(|b| b.0),
            bt: rec.boss.map(|b| b.1),
            fast: rec.boss.map(|b| b.2),
            falls: rec.falls,
            rupees: rec.rupees,
            fusions: rec.fusions,
            combo: rec.combo,
            mid: rec.mid,
            guest: rec.guest.is_some(),
            down: rec.down,
            marks: rec.marks.clone(),
            title: if rec.team.is_empty() { self.profile.badge() } else { 0 },
            players: rec.team.len().max(1),
            team: rec.team.clone(),
            key: if rec.team.is_empty() { self.profile.player_key.clone() } else { String::new() },
            seals: rec.seals.clone(),
            build: rec.build.clone(),
            replay,
        }
    }

    /// Textes de la scene d'un record du monde.
    pub(super) fn world_record(&self, map: &str, score: u64, who: String, daily: bool) -> crate::worldrec::Rec {
        let stage = stages::stage_name(&self.lang, map);
        crate::worldrec::Rec {
            value: crate::rush::points(map, score),
            place: if daily { format!("{} - {stage}", self.lang.get("ui.daily")) } else { stage },
            who,
            wtf: map == stages::WTF,
            rupees: 0,
        }
    }

    /// Reponse du serveur a une publication.
    pub(super) fn poll_publish(&mut self, ctx: &mut Ctx) {
        if self.publishing.is_none() {
            if let Some((map, rec, name, text)) = self.auto_publish.take() {
                self.publish(ctx, map, rec, name, text);
            }
            return;
        }
        let slot = self.publish_slot;
        let (ok, msg) = match self.online.submit_status() {
            NetStatus::Done(rep) => {
                if let (Some((map, r)), true) = (&self.publishing, rep.record) {
                    if slot == self.profile.slot {
                        let who = if r.team.is_empty() { self.profile.shown_name() } else { r.team.join(", ") };
                        self.world_rec.push_back(crate::worldrec::Rec { rupees: rep.prize, ..self.world_record(map, r.score, who, false) });
                    }
                    // 1.6.1 : le record d'un autre est battu : les rubis sont a lui tout de suite, la scene les montre
                    if rep.prize > 0 {
                        self.for_player(&ctx.root, slot, |p| p.rupees += rep.prize);
                    }
                }
                self.adopt_key(&ctx.root, slot, rep.key.clone());
                let msg = match rep.rank {
                    Some(n) => self.lang.get("ui.published_rank").replace("{n}", &n.to_string()),
                    None => self.lang.get("ui.published_ok").to_string(),
                };
                (true, msg)
            }
            NetStatus::Failed(e) => {
                let key = match e.as_str() {
                    "bad_name" => "ui.net.bad_name",
                    "name_taken" => "ui.net.name_taken",
                    "implausible" => "ui.net.implausible",
                    "rate_limited" => "ui.net.rate_limited",
                    "duplicate" => "ui.already_published",
                    "old_version" => "ui.net.old_version",
                    _ => "ui.net.offline",
                };
                log::info!("publication refusee : {e}");
                (e == "duplicate", self.lang.get(key).to_string())
            }
            _ => return,
        };
        if let Some((map, rec)) = self.publishing.take() {
            if ok {
                let root = &ctx.root;
                self.for_player(root, slot, |p| {
                    let same = |r: &&mut ScoreRecord| r.score == rec.score && r.time == rec.time && r.kills == rec.kills;
                    let found = match rec.daily {
                        Some(_) => p.daily_runs.iter_mut().find(same),
                        None => p.score_list_mut(&map, rec.team.len().max(1)).and_then(|l| l.iter_mut().find(same)),
                    };
                    if let Some(r) = found {
                        r.published = true;
                    }
                    crate::runs::published(root, p, &map, &rec);
                });
                self.runs = None;
                self.online.refresh();
            }
        }
        self.online.clear_submit();
        self.sfx(ctx, if ok { "reward" } else { "error" });
        self.hub_toast = (msg, 4.0);
    }

    /// Master Quest : la meilleure quete du joueur va au classement (`push_quest`), et la reponse du serveur est lue ici. Un envoi manque
    /// est refait plus tard, ou par le bouton Publier.
    pub(super) fn poll_quest(&mut self, ctx: &mut Ctx) {
        if let Some((slot, seed)) = self.quest_sending {
            let Some(r) = self.online.quest_sent.take() else { return };
            self.quest_sending = None;
            let msg = match r {
                Ok(rep) => {
                    self.for_player(&ctx.root, slot, |p| {
                        p.rupees += rep.prize;
                        p.quests.iter_mut().filter(|q| q.seed == seed).for_each(|q| q.sent = true);
                    });
                    self.adopt_key(&ctx.root, slot, rep.key);
                    if self.opts.demo {
                        log::info!("quete publiee : rang {:?}, {} rubis", rep.rank, rep.prize);
                        ctx.quit();
                    }
                    if let Some(q) = self.profile.quests.iter().find(|q| rep.record && slot == self.profile.slot && q.seed == seed) {
                        let value = crate::glade::wins_line(&self.lang, q.wins);
                        self.world_rec.push_back(crate::worldrec::Rec { value, place: self.lang.get("ui.master_quest").into(), who: self.profile.shown_name(), wtf: false, rupees: rep.prize });
                    }
                    self.sfx(ctx, "reward");
                    self.lang.get("ui.published_rank").replace("{n}", &rep.rank.unwrap_or(0).to_string())
                }
                Err(e) => {
                    log::info!("quete refusee : {e}");
                    if self.opts.demo {
                        ctx.quit();
                    }
                    // refusee pour de bon : plus d'essai tout seul avant le prochain lancement
                    let (key, wait) = match e.as_str() {
                        "bad_name" => ("ui.net.bad_name", f64::INFINITY),
                        "name_taken" => ("ui.net.name_taken", f64::INFINITY),
                        "implausible" | "bad_request" => ("ui.net.implausible", f64::INFINITY),
                        "old_version" => ("ui.net.old_version", f64::INFINITY),
                        "rate_limited" => ("ui.net.rate_limited", 1800.0),
                        _ => ("ui.net.offline", 120.0),
                    };
                    self.quest_retry = ctx.real_time + wait;
                    self.lang.get(key).to_string()
                }
            };
            self.hub_toast = (msg, 4.0);
            return;
        }
        let real = !self.opts.uicheck && (!self.opts.demo && !self.opts.scripted || std::env::var_os("ASTP_SERVER").is_some());
        if real && !self.profile.auto_publish_off && ctx.real_time >= self.quest_retry {
            self.push_quest(ctx);
        }
    }

    fn push_quest(&mut self, ctx: &Ctx) {
        let p = &self.profile;
        let Some(q) = p.quests.first().filter(|q| q.publishable() && !p.name.is_empty() && self.quest_sending.is_none()) else { return };
        let Some(text) = q.replay.as_ref().and_then(|r| storage::read(&ctx.root, &replay::file(&r.0))) else {
            // jouee sur un autre appareil : c'est lui qui l'envoie
            self.quest_retry = f64::INFINITY;
            if matches!(self.state, State::Scores { .. }) {
                self.hub_toast = (self.lang.get("ui.replay_missing").to_string(), 4.0);
            }
            return;
        };
        self.quest_sending = Some((p.slot, q.seed));
        self.quest_retry = ctx.real_time + 120.0;
        self.online.submit_quest(q, &text, &p.name, &p.player_key, p.badge());
        if matches!(self.state, State::Scores { .. }) {
            self.hub_toast = (self.lang.get("ui.publishing").to_string(), 30.0);
        }
    }

    /// Lignes de l'ecran Classements.
    pub(super) fn score_rows(&self, ctx: &Ctx, tab: usize, stage: usize, players: usize) -> (Vec<hub::Row>, Vec<String>) {
        self.with_scores_view(ctx, tab, stage, players, |v| scores::rows(v, tab))
    }

    /// Vue des Classements (stage, joueurs, listes locales et en ligne) passee a `f`.
    pub(super) fn with_scores_view<R>(&self, ctx: &Ctx, tab: usize, stage: usize, players: usize, f: impl FnOnce(&scores::View) -> R) -> R {
        let lang = &self.lang;
        let stage_id = match self.score_ids.get(stage) {
            Some(s) => s.as_str(),
            None if tab == scores::MINE && stage == self.score_ids.len() => scores::DAILY_STAGE,
            None if tab == scores::MINE => scores::ALL_STAGE,
            None => "",
        };
        let board = self.online.board();
        let diffs: Vec<String> = self.meta.difficulties.iter().map(|d| lang.get(&format!("difficulty.{}.name", d.id)).to_string()).collect();
        let titles: Vec<String> = self.meta.titles.iter().map(|t| lang.get(&format!("title.{}", t.id)).to_string()).collect();
        let v = scores::View {
            lang,
            content: &self.content,
            meta: &self.meta,
            atlas: &ctx.atlas,
            stage: stage_id,
            profile: &self.profile,
            near: if let State::Scores { sel, .. } = self.state { sel } else { 0 },
            runs: self.runs.as_ref().filter(|r| r.0 == self.profile.slot).map_or(&[], |r| &r.1),
            difficulties: &diffs,
            titles: &titles,
            board: &board,
            players: if scores::has_mode(tab) { players } else { 1 },
            daily: &self.online.daily.get(),
            quests: &self.online.quests.get(),
            medals: &self.online.medals.get(),
            legends: &self.online.legends.get(),
            cols: self.hub_cols(ctx.view),
            history: &self.online.history.get(),
            today: crate::profile::today(),
        };
        f(&v)
    }

    /// Clic sur les fleches « ◀ x ▶ » d'une ligne des classements : -1 (gauche) ou 1 (droite).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn score_click_side(&self, ctx: &Ctx, nav: &NavIn, tab: usize, sel: usize, stage: usize, players: usize, k: usize) -> i32 {
        let rows = self.score_rows(ctx, tab, stage, players).0;
        let l = hub::layout(ctx.view, scores::TABS.len(), rows.len(), sel, false, None);
        rows.get(k).map_or(1, |r| hub::value_side(&l, k, &r.value, ctx.atlas.font("main"), nav.mouse))
    }

    /// 1.3.0 : roulette du Sceau du hasard (partie prete, figee) : jouer avec ce tirage ou le relancer (prix
    /// double a chaque fois).
    pub(super) fn update_chance(&mut self, ctx: &mut Ctx, nav: &NavIn, t: f32, mut sel: usize, dt: f32) -> State {
        use crate::chance_roll as cr;
        let Some(roll) = self.chance_roll.as_mut() else { return State::Playing };
        roll.poor = (roll.poor - dt).max(0.0);
        let (spin, price) = (roll.spins, roll.price());
        let t2 = t + dt;
        // le prix de la relance en cours (deja payee) pour le drame
        for (s, pitch) in cr::sounds(spin, if spin == 0 { 0 } else { price / 2 }, t, t2) {
            self.sfx_scene(ctx, s, 1.0, pitch);
        }
        if !cr::ready(spin, t2) {
            return State::Chance { t: t2, sel };
        }
        let (pick, moved) = cr::input(nav, ctx.view, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            Some(cr::PLAY) => {
                self.chance_roll = None;
                self.sfx(ctx, "confirm");
                return State::Playing;
            }
            Some(cr::SPIN) if self.profile.rupees >= price => {
                let Some((seal, _)) = self.chance() else { return State::Chance { t: t2, sel } };
                let seal = seal.clone();
                let roll = self.chance_roll.as_mut().expect("roulette");
                self.profile.rupees -= price;
                self.profile.chance_seed = cr::reroll(&seal, self.profile.chance_seed, &roll.seen);
                roll.seen.extend(crate::meta::chance_draw(&seal, self.profile.chance_seed));
                roll.spins += 1;
                self.profile.chance_spins = roll.paid + roll.spins;
                self.profile.save(&ctx.root);
                self.sfx(ctx, "buy");
                // partie pas encore commencee : refaite avec le nouveau tirage, sans compter comme jouee
                self.run_open = false;
                self.restart(ctx);
                // de retour sur la roulette (restart ne la montre pas dans les tournages scriptes)
                self.state = State::Playing;
                return State::Chance { t: 0.0, sel };
            }
            Some(cr::SPIN) => {
                self.sfx(ctx, "error");
                if let Some(r) = self.chance_roll.as_mut() {
                    r.poor = 2.5;
                }
            }
            _ => {}
        }
        State::Chance { t: t2, sel }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn update_scores(&mut self, ctx: &mut Ctx, nav: &NavIn, (mut tab, mut sel, mut stage): (usize, usize, usize), mut players: usize) -> State {
        let ns = self.score_ids.len().max(1);
        // 1.4.2 : « Mes parties » a deux entrees de plus apres les stages : les defis du jour, et (1.5.3) toutes les parties
        let ns = if tab == scores::MINE { ns + 2 } else { ns };
        if tab == scores::MINE && self.runs.as_ref().is_none_or(|r| r.0 != self.profile.slot) {
            self.runs = Some((self.profile.slot, crate::runs::load(&ctx.root, &self.profile)));
        }
        stage = stage.min(ns - 1);
        if scores::is_board(tab) {
            stage = self.board_stage(tab, stage);
        }
        let stage_id = self.score_ids.get(stage).cloned().unwrap_or_default();
        // appele a chaque image : la requete ne part que si la reponse manque ou a vieilli
        let now = ctx.real_time;
        match tab {
            scores::WORLD | scores::DLC if !self.world_open => self.online.fetch_tops(players, now),
            scores::WORLD | scores::DLC | scores::TREE => self.online.fetch(&stage_id, players, now),
            scores::DAILY => self.online.refresh_daily(now),
            scores::QUEST => {
                self.saw(ctx, "scores.quest");
                self.online.fetch_quests(now);
            }
            scores::MEDALS => {
                self.online.fetch_medals(now);
                self.online.fetch_legends(now);
            }
            scores::HISTORY => self.online.fetch_history(now),
            _ => {}
        }
        // fenetre d'une partie ouverte : elle prend toutes les commandes
        if let Some((mut v, k)) = self.build_view.take() {
            match crate::buildview::input(nav, ctx.view, &mut v) {
                crate::buildview::Action::Close => {
                    // replay demande au serveur : abandonne avec la fenetre
                    self.replay_wait = None;
                    self.hub_toast.1 = 0.0;
                    self.sfx(ctx, "confirm");
                }
                crate::buildview::Action::Publish if tab == scores::QUEST => {
                    self.quest_retry = ctx.real_time;
                    self.push_quest(ctx);
                }
                crate::buildview::Action::Publish => {
                    // defi du jour ou historique : dans le classement du stage de la partie
                    let run = self.with_scores_view(ctx, tab, stage, players, |v| scores::mine_run(v, k).map(|(m, r)| (m.to_string(), r.clone())));
                    if let Some((map, rec)) = run {
                        self.publish_record(ctx, &map, Some(rec));
                    }
                }
                crate::buildview::Action::Moved => {
                    self.sfx(ctx, "cursor");
                    self.build_view = Some((v, k));
                }
                crate::buildview::Action::Replay => {
                    let back = (tab, sel, stage, players);
                    match v.replay.clone() {
                        Some(replay::Source::Local(key)) => {
                            match storage::read(&ctx.root, &replay::file(&key)).and_then(|t| Replay::from_text(&t)) {
                                Some(rep) => self.start_replay(ctx, rep, v.name.clone(), back),
                                None => {
                                    self.sfx(ctx, "error");
                                    self.toast("ui.replay_missing");
                                    self.build_view = Some((v, k));
                                }
                            }
                        }
                        Some(replay::Source::Online(id)) => {
                            self.sfx(ctx, "confirm");
                            self.online.fetch_replay(&id);
                            self.replay_wait = Some((v.name.clone(), back));
                            self.toast("ui.replay_loading");
                            self.build_view = Some((v, k));
                        }
                        None => self.build_view = Some((v, k)),
                    }
                    if self.watch.is_some() {
                        return std::mem::replace(&mut self.state, State::Playing);
                    }
                }
                crate::buildview::Action::None => self.build_view = Some((v, k)),
            }
            self.poll_replay(ctx);
            if self.watch.is_some() {
                return std::mem::replace(&mut self.state, State::Playing);
            }
            return State::Scores { tab, sel, stage, players };
        }
        if scores::is_board(tab) {
            return self.update_world(ctx, nav, tab, sel, stage, players);
        }
        let n = self.score_rows(ctx, tab, stage, players).0.len();
        // solo, puis coop a 2, 3 ou 4
        let step_players = |p: usize, d: i32| (p as i32 - 1 + d).rem_euclid(scores::MAX_PLAYERS as i32) as usize + 1;
        let input = hub::input(nav, ctx.view, scores::TABS.len(), scores::shown_tab(tab), n, &mut sel, false, None);
        let head = scores::head(tab);
        let all = tab == scores::MINE && stage + 1 == ns;
        match input {
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                // classement ouvert a la fin d'une partie du DLC : retour a son ecran titre
                return if self.dlc { self.home() } else { State::Title { sel: if matches!(tab, scores::DAILY | scores::HISTORY | scores::MEDALS) { TITLE_DAILY } else { TITLE_SCORES } } };
            }
            hub::Input::Moved => self.sfx(ctx, "cursor"),
            hub::Input::Tab(k) => {
                if k != scores::shown_tab(tab) {
                    tab = k;
                    if sel != hub::TABS_ROW {
                        sel = 0;
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Left(k) | hub::Input::Right(k) | hub::Input::Pick(k) if tab == scores::MINE && k == scores::AUTO_ROW => {
                self.profile.auto_publish_off = !self.profile.auto_publish_off;
                self.profile.save(&ctx.root);
                self.sfx(ctx, "cursor");
            }
            // 1.4.1 : Defi du jour <-> son Historique (premiere ligne)
            hub::Input::Pick(scores::HISTORY_ROW) | hub::Input::Right(scores::HISTORY_ROW) if tab == scores::DAILY => {
                tab = scores::HISTORY;
                sel = scores::HISTORY_ROW;
                self.sfx(ctx, "confirm");
            }
            hub::Input::Pick(scores::HISTORY_ROW) | hub::Input::Left(scores::HISTORY_ROW) if tab == scores::HISTORY => {
                tab = scores::DAILY;
                sel = scores::HISTORY_ROW;
                self.sfx(ctx, "confirm");
            }
            // 1.7.0 : Master Quest : le classement de son premier stage
            hub::Input::Pick(scores::TREE_ROW) | hub::Input::Right(scores::TREE_ROW) if tab == scores::QUEST => {
                self.sfx(ctx, "confirm");
                self.world_top = 0;
                return State::Scores { tab: scores::TREE, sel: crate::worldboard::FIRST, stage: self.board_stage(scores::TREE, stage), players };
            }
            hub::Input::Left(k) | hub::Input::Right(k) => {
                let d = if matches!(input, hub::Input::Left(_)) { -1 } else { 1 };
                if scores::has_stage(tab) && k == scores::STAGE_ROW {
                    stage = (stage as i32 + d).rem_euclid(ns as i32) as usize;
                } else if scores::has_mode(tab) && k == scores::MODE_ROW {
                    // l'historique melange solo et coop : rien a choisir
                    if !all {
                        players = step_players(players, d);
                    }
                } else {
                    tab = (scores::shown_tab(tab) as i32 + d).rem_euclid(scores::TABS.len() as i32) as usize;
                    sel = 0;
                }
                self.sfx(ctx, "cursor");
            }
            hub::Input::Pick(k) if scores::has_stage(tab) && k == scores::STAGE_ROW => {
                let d = self.score_click_side(ctx, nav, tab, sel, stage, players, k);
                stage = (stage as i32 + d).rem_euclid(ns as i32) as usize;
                self.sfx(ctx, "cursor");
            }
            hub::Input::Pick(k) if scores::has_mode(tab) && k == scores::MODE_ROW => {
                if !all {
                    let d = self.score_click_side(ctx, nav, tab, sel, stage, players, k);
                    players = step_players(players, d);
                    self.sfx(ctx, "cursor");
                }
            }
            // 1.2.1 : une partie (toutes les listes) : sa fenetre ; « Mes parties » : Publier y est propose
            hub::Input::Pick(k) if k >= head && tab != scores::MEDALS => {
                if let Some(v) = self.score_view(ctx, tab, stage, players, k) {
                    self.sfx(ctx, "dialog_open");
                    self.build_view = Some((v, k));
                }
            }
            hub::Input::Pick(_) | hub::Input::None | hub::Input::Go | hub::Input::Luck | hub::Input::Stats | hub::Input::Side(_) => {}
        }
        State::Scores { tab, sel, stage, players }
    }

    /// 1.4.1 : boss final de chaque stage (image de face, en morceaux), pour les cartes de l'onglet Monde.
    pub(super) fn world_bosses(&self, atlas: &engine::assets::Atlas, ids: &[String]) -> Vec<Vec<(engine::assets::AnimId, Vec2)>> {
        let one = |sprite: &str, clip: &str| atlas.find(sprite, clip).map(|a| vec![(a, Vec2::ZERO)]).unwrap_or_default();
        ids.iter()
            .map(|id| match id.as_str() {
                // 1.5.0 : stages caches : Gay Link, la Triforce
                stages::WTF => one("zspr_pridelink", "walk_down"),
                stages::RUSH => one("icon_triforce_full", "0"),
                _ => self.content.maps.get(id).and_then(|m| m.final_boss.as_ref()).map(|b| self.boss_parts(atlas, &b.enemy)).unwrap_or_default(),
            })
            .collect()
    }

    /// Image de face d'un boss, en morceaux.
    pub(super) fn boss_parts(&self, atlas: &engine::assets::Atlas, boss: &str) -> Vec<(engine::assets::AnimId, Vec2)> {
        // Lanmola n'a qu'une tete : son corps sort du sable en arc jusqu'a elle
        if boss == "lanmola" {
            if let (Some(body), Some(head)) = (atlas.find("lanmola_body", "0"), atlas.find("lanmola", "head")) {
                let arc = [(-22.0, 0.0), (-18.0, -9.0), (-12.0, -17.0), (-4.0, -22.0), (5.0, -24.0), (13.0, -21.0)];
                let mut parts: Vec<_> = arc.iter().map(|&(x, y)| (body, Vec2::new(x, y))).collect();
                parts.push((head, Vec2::new(19.0, -14.0)));
                return parts;
            }
        }
        let k = self.content.enemy_ids.iter().position(|e| e == boss);
        k.and_then(|k| self.vis.enemies.get(k)).map(|v| vec![(v.pick(sim::horde::FACE_DOWN, 0.0, false).0, Vec2::ZERO)]).unwrap_or_default()
    }

    /// Stages d'un onglet a cartes (Monde, DLC), en rangs dans `score_ids` ; l'arbre Mojo est le dernier.
    pub(super) fn board_range(&self, tab: usize) -> std::ops::Range<usize> {
        let n = self.stage_ids.len();
        let last = self.score_ids.len() - 1;
        match tab {
            scores::DLC => n..last,
            scores::TREE => last..last + 1,
            _ => 0..n,
        }
    }

    /// `stage` s'il est de cet onglet, sinon son premier stage.
    fn board_stage(&self, tab: usize, stage: usize) -> usize {
        let r = self.board_range(tab);
        if r.contains(&stage) { stage } else { r.start }
    }

    /// 1.4.1 : onglet Monde (1.6.0 : et celui du DLC) : grille des stages, ou classement du stage ouvert (podium, places).
    pub(super) fn update_world(&mut self, ctx: &mut Ctx, nav: &NavIn, tab: usize, mut sel: usize, mut stage: usize, mut players: usize) -> State {
        use crate::worldboard::{self as wb, Act};
        if tab == scores::STORY {
            match wb::input_story(nav, ctx.view, tab, &mut sel) {
                Act::Moved => self.sfx(ctx, "cursor"),
                Act::Tab(k) => {
                    self.sfx(ctx, "cursor");
                    return State::Scores { tab: k, sel: if sel == hub::TABS_ROW || nav.click { hub::TABS_ROW } else { 0 }, stage, players };
                }
                Act::Open(k) => {
                    self.sfx(ctx, "confirm");
                    (self.world_open, self.world_top) = (false, 0);
                    return State::Scores { tab: [scores::WORLD, scores::DLC][k], sel: wb::FIRST, stage, players };
                }
                Act::Exit => {
                    self.sfx(ctx, "confirm");
                    return if self.dlc { self.home() } else { State::Title { sel: TITLE_SCORES } };
                }
                _ => {}
            }
            return State::Scores { tab, sel, stage, players };
        }
        let ids = self.board_range(tab);
        let open = (self.world_open || tab == scores::TREE).then(|| self.with_scores_view(ctx, tab, stage, players, |v| scores::world_places(v).0.len()));
        let mut top = self.world_top;
        let act = wb::input(nav, ctx.view, (ids.len(), open), scores::shown_tab(tab), &mut sel, &mut top);
        self.world_top = top;
        let step = |v: usize, d: i32, n: usize| (v as i32 + d).rem_euclid(n as i32) as usize;
        match act {
            Act::None => {}
            Act::Moved => self.sfx(ctx, "cursor"),
            Act::Tab(k) => {
                self.sfx(ctx, "cursor");
                // en revenant sur Monde : la grille
                self.world_open = false;
                self.world_top = 0;
                let sel = if sel == hub::TABS_ROW || nav.click { hub::TABS_ROW } else { 0 };
                return State::Scores { tab: k, sel, stage, players };
            }
            Act::Players(d) => {
                players = step(players - 1, d, scores::MAX_PLAYERS) + 1;
                self.world_top = 0;
                self.sfx(ctx, "cursor");
            }
            Act::Open(k) => {
                stage = (ids.start + k).min(ids.end.max(1) - 1);
                self.world_open = true;
                self.world_top = 0;
                sel = wb::FIRST;
                self.sfx(ctx, "confirm");
            }
            Act::Close if tab == scores::TREE => {
                self.sfx(ctx, "confirm");
                return State::Scores { tab: scores::QUEST, sel: scores::TREE_ROW, stage, players };
            }
            Act::Close => {
                self.world_open = false;
                // borne par worldboard::input a la derniere page
                self.world_top = (stage - ids.start) / 3;
                sel = wb::FIRST + stage - ids.start;
                self.sfx(ctx, "confirm");
            }
            Act::Pick(i) => {
                let key = self.with_scores_view(ctx, tab, stage, players, |v| scores::world_places(v).0.get(i).map(|p| p.key));
                if let Some(v) = key.and_then(|k| self.score_view(ctx, tab, stage, players, scores::head(tab) + k)) {
                    self.sfx(ctx, "dialog_open");
                    self.build_view = Some((v, sel));
                }
            }
            Act::Exit => {
                // des stages d'un jeu aux deux logos
                self.world_open = false;
                self.sfx(ctx, "confirm");
                return State::Scores { tab: scores::STORY, sel: wb::FIRST + usize::from(tab == scores::DLC), stage, players };
            }
        }
        State::Scores { tab, sel, stage, players }
    }

    /// Publication d'une de « Mes parties » (deja publiee, envoi en cours : refus).
    pub(super) fn publish_record(&mut self, ctx: &mut Ctx, stage_id: &str, rec: Option<ScoreRecord>) {
        let stage_id = stage_id.to_string();
        {
            {
                match rec {
                    Some(r) if r.published => {
                        self.sfx(ctx, "error");
                        self.toast("ui.already_published");
                    }
                    Some(_) if self.publishing.is_some() => {
                        self.sfx(ctx, "error");
                        self.toast("ui.publishing");
                    }
                    // coop : publiee sous les pseudos de l'equipe (ceux de la partie)
                    Some(r) if !r.team.is_empty() => {
                        let name = r.team[0].clone();
                        self.publish(ctx, stage_id.clone(), r, name, None);
                    }
                    // solo : sous le nom du profil
                    Some(r) => {
                        let name = self.profile.name.clone();
                        self.publish(ctx, stage_id.clone(), r, name, None);
                    }
                    None => {}
                }
            }
        }
    }

    /// Fenetre de la partie de la ligne `k` des Classements.
    pub(super) fn score_view(&self, ctx: &Ctx, tab: usize, stage: usize, players: usize, k: usize) -> Option<crate::buildview::BuildView> {
        self.with_scores_view(ctx, tab, stage, players, |v| scores::build_view(v, tab, k))
    }
}
