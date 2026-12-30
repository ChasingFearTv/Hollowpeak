use crate::{
    bag::{ARMOR, Bag, Rules, TOOL, tool_id},
    stream::Stream,
    world::{World, index, key},
};
use glam::{IVec3, Vec2, Vec3};
use std::io;
// Original Player look reach in survival. Camera offsets/perk semantics still
// need their own parity pass; use the same limit in interaction and HUD.
pub(crate) const REACH: f64 = 5.2;

pub struct Survival {
    pub worn: [crate::bag::Stack; 6],
    armor: bool,
    armor_choice: [u16; 2],
    pub screen: u8,
    pub respawning: bool,
    pub audio: crate::audio::Audio,
    tread: f32,
    wet: bool,
    pub travel: crate::travel::Travel,
    pub notice: f32,
    tree_fall:f32,
    pub containers: std::collections::HashMap<IVec3, crate::storage::Container>,
    opened: Option<IVec3>,
    ovens: std::collections::HashSet<IVec3>,
    elapsed: f32,
    forge: bool,
    parts: [u16; 4],
    mend: f32,
    rules: Rules,
    bag: Bag,
    rng: u64,
    hp: f32,
    stamina: f32,
    breath: f32,
    ep: f32,
    since_hit: f32,
    regen: f32,
    walk: f32,
    last: Option<Vec3>,
    pub mining: bool,
    pub using: bool,
    target: Option<IVec3>,
    progress: f32,
    eat: f32,
    pub bench: bool,
    pub page: usize,
    source: Option<usize>,
    pub message: String,
    pub dirty: bool,
}
impl Survival {
    pub fn new(seed: i32) -> Self {
        let rules = Rules::load();
        Self {
            travel: Default::default(),
            notice: 0.,
            tree_fall:0.,
            screen: 0,
            respawning: false,
            audio: Default::default(),
            tread: 0.,
            wet: false,
            worn: rules.starter,
            armor: false,
            armor_choice: [0; 2],
            bag: rules.kit,
            containers: Default::default(),
            opened: None,
            ovens: Default::default(),
            elapsed: 0.,
            forge: false,
            parts: [0; 4],
            mend: 0.,
            rules,
            rng: (seed as u64 ^ 0x5deece66d) & ((1 << 48) - 1),
            hp: 20.,
            stamina: 100.,
            breath: 20.,
            ep: 0.,
            since_hit: 0.,
            regen: 0.,
            walk: 0.,
            last: None,
            mining: false,
            using: false,
            target: None,
            progress: 0.,
            eat: 0.,
            bench: false,
            page: 0,
            source: None,
            message: String::new(),
            dirty: false,
        }
    }
    pub fn encode(&self) -> [u8; 168] {
        let mut b = [0; 168];
        for (i, &(id, n)) in self.bag.iter().enumerate() {
            b[i * 4..i * 4 + 2].copy_from_slice(&id.to_le_bytes());
            b[i * 4 + 2..i * 4 + 4].copy_from_slice(&n.to_le_bytes());
        }
        b[144..152].copy_from_slice(&self.rng.to_le_bytes());
        for (chunk, x) in b[152..].as_chunks_mut::<4>().0.iter_mut().zip([
            self.hp,
            self.stamina,
            self.breath,
            self.ep,
        ]) {
            chunk.copy_from_slice(&x.to_le_bytes())
        }
        b
    }
    pub fn restore(&mut self, b: [u8; 168]) -> io::Result<()> {
        let bag: Bag = std::array::from_fn(|i| {
            let c = &b[i*4..i*4+4];
            (u16::from_le_bytes([c[0], c[1]]), u16::from_le_bytes([c[2], c[3]]))
        });
        let rng = u64::from_le_bytes(b[144..152].try_into().unwrap());
        let [hp, stamina, breath, ep] = std::array::from_fn(|i| {
            f32::from_le_bytes(b[152+i*4..156+i*4].try_into().unwrap())
        });
        if !bag.iter().all(|&v| self.rules.valid_stack(v)) || rng >= (1 << 48)
            || !(0. ..=20.).contains(&hp) || !(0. ..=100.).contains(&stamina)
            || !(0. ..=20.).contains(&breath) || !ep.is_finite() || ep < 0.
        { return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid survival inventory or player stats")); }
        self.bag = bag;
        self.rng = rng;
        self.hp = hp;
        self.stamina = stamina;
        self.breath = breath;
        self.ep = ep;
        Ok(())
    }
    pub fn validate_equipment_and_containers(&self) -> io::Result<()> {
        if self.worn.iter().enumerate().any(|(i, &stack)| {
            !self.rules.valid_stack(stack) || (stack.0 != 0 && (!self.rules.armor.contains_key(&stack.0)
                || usize::from((stack.0 - ARMOR) / 64) != i))
        }) || self.containers.values().any(|c| c.slots.iter().any(|&v| !self.rules.valid_stack(v))) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid equipment or container inventory"));
        }
        Ok(())
    }
    pub fn held(&self, i: usize) -> u8 {
        u8::try_from(self.bag[i].0).unwrap_or(0)
    }
    pub fn pick(&mut self, id: u8, slot: &mut usize) {
        let id = if (32..=36).contains(&id) { id + 53 } else { id };
        if let Some(i) = self.bag.iter().position(|x| x.0 == id as u16) {
            if i < 9 {
                *slot = i
            } else {
                self.bag.swap(*slot, i);
                self.dirty = true
            }
        }
    }
    pub fn save(&mut self, stream: &mut Stream) -> io::Result<()> {
        if self.dirty {
            let mutation = match self.opened {
                Some(p) => crate::journal::Mutation::Container(p, &self.containers[&p]),
                None => crate::journal::Mutation::Player,
            };
            stream.log.transaction(self.encode(), self.worn, mutation)?;
            self.dirty = false;
        }
        Ok(())
    }
    fn spend(&mut self, i: usize) {
        self.bag[i].1 -= 1;
        if self.bag[i].1 == 0 {
            self.bag[i] = (0, 0)
        }
        self.dirty = true;
    }
    pub fn place(
        &mut self,
        i: usize,
        plan: &crate::doors::Plan,
        w: &mut World,
        s: &mut Stream,
    ) -> io::Result<()> {
        let v = plan.edits()[0].1;
        if self.held(i) == 0 || self.held(i) != v as u8 || !self.clear_storage_for(plan) { return Ok(()); }
        let before = self.bag;
        let dirty = self.dirty;
        self.spend(i);
        if let Err(e) = s.edit_plan(w, plan, Some((self.encode(), self.worn))) {
            self.bag = before;
            self.dirty = dirty;
            return Err(e);
        }
        for &(p, _) in plan.edits() {
            self.containers.remove(&p);
            self.ovens.remove(&p);
        }
        self.audio.at(crate::audio::Cue::Named("place"), 0.65, plan.edits()[0].0.as_vec3() + Vec3::splat(0.5));
        self.dirty = false;
        Ok(())
    }
    fn clear_storage_for(&self, plan: &crate::doors::Plan) -> bool {
        self.clear_storage_cells(plan.edits())
    }
    fn clear_storage_cells(&self, edits: &[crate::journal::Edit]) -> bool {
        edits.iter().all(|(p, _)| self.containers.get(p).is_none_or(|c| !c.occupied() && c.burn == 0.))
    }
    #[cfg(test)]
    pub(crate) fn toggle_door(&mut self, w: &mut World, stream: &mut Stream, p: IVec3) -> io::Result<bool> {
        let Some((plan, open)) = crate::doors::toggle(w, p) else { return Ok(false); };
        self.commit_door(w, stream, &plan, open)
    }
    pub(crate) fn commit_door(&mut self, w: &mut World, stream: &mut Stream, plan: &crate::doors::Plan, open: bool) -> io::Result<bool> {
        if !self.clear_storage_for(plan) { return Ok(false); }
        stream.edit_plan(w, plan, Some((self.encode(), self.worn)))?;
        for &(q, _) in plan.edits() {
            self.containers.remove(&q);
            self.ovens.remove(&q);
        }
        self.dirty = false;
        self.using = false;
        self.audio.at(crate::audio::Cue::Named(if open { "door_open" } else { "door" }), 0.65, plan.edits()[0].0.as_vec3() + Vec3::splat(0.5));
        Ok(true)
    }
    pub fn cancel(&mut self) {
        self.mining = false;
        self.using = false;
        self.target = None;
        self.progress = 0.;
        self.eat = 0.;
        self.screen = 0;
        self.opened = None;
        self.bench = false;
        self.armor = false;
        self.forge = false;
        self.source = None;
    }
    pub fn dead(&self) -> bool {
        self.hp <= 0.
    }
    pub fn travel(&mut self, dt: f32, wants_sprint: bool, player: &mut crate::player::Player) {
        player.sprint = wants_sprint && self.stamina > 1.;
        let load: f32 = self
            .worn
            .iter()
            .filter_map(|s| self.rules.armor.get(&s.0))
            .map(|a| a.load)
            .sum();
        player.pace =
            (1. - (0.8 * load).min(0.3)) * if self.travel.rested > 0. { 1.08 } else { 1. };
        player.eating = self.eat > 0.;
        self.stamina = (self.stamina + dt * if player.sprint { -6. } else { 26. }).clamp(0., 100.);
    }
    pub fn sleep(&mut self, p: IVec3) {
        self.cancel();
        self.message = if self.travel.sleep(p) {
            self.hp = 20.;
            format!("Day {}  Well rested", self.travel.day)
        } else {
            "Spawn set. Sleep when it is dark".into()
        };
        self.audio.sound("wake");
        self.notice = 4.;
    }
    pub fn checkpoint(
        &mut self,
        log: &mut crate::journal::Journal,
        eye: Vec3,
        yaw: f32,
        pitch: f32,
        slot: usize,
    ) -> io::Result<()> {
        self.travel.muted = self.audio.mute;
        self.travel.eye = eye;
        self.travel.yaw = yaw;
        self.travel.pitch = pitch;
        self.travel.slot = slot;
        // A travel-only record still contains a player snapshot. Commit any
        // outstanding inventory/equipment/container changes before it.
        let state = self.encode();
        if self.dirty || log.worn != Some(self.worn) {
            let mutation = match self.opened {
                Some(p) => crate::journal::Mutation::Container(p, &self.containers[&p]),
                None => crate::journal::Mutation::Player,
            };
            log.transaction(state, self.worn, mutation)?;
            self.dirty = false;
        }
        log.checkpoint_state(state, &self.travel)
    }
    /// The existing travel record can carry the new player snapshot and
    /// position together. If equipment needs a record, persist it while the
    /// player is still dead. Never acknowledge a revived player at the old
    /// death position if the travel write fails.
    pub fn finish_respawn(&mut self, log: &mut crate::journal::Journal, eye: Vec3, yaw: f32, pitch: f32, slot: usize) -> io::Result<()> {
        if !self.dead() || !eye.is_finite() || slot >= 9 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        if log.worn != Some(self.worn) {
            log.transaction(self.encode(), self.worn, crate::journal::Mutation::Player)?;
        }
        let mut travel = self.travel;
        travel.eye = eye;
        travel.yaw = yaw;
        travel.pitch = pitch;
        travel.slot = slot;
        travel.muted = self.audio.mute;
        let mut state = self.encode();
        for (bytes, v) in state[152..164].as_chunks_mut::<4>().0.iter_mut().zip([20f32, 100., 20.]) {
            bytes.copy_from_slice(&v.to_le_bytes());
        }
        log.checkpoint_state(state, &travel)?;
        self.hp = 20.;
        self.breath = 20.;
        self.stamina = 100.;
        self.travel = travel;
        self.last = None;
        self.tread = 0.;
        self.wet = false;
        self.since_hit = 0.;
        self.regen = 0.;
        self.respawning = false;
        self.cancel();
        self.dirty = false;
        Ok(())
    }
    pub fn weapon(&self, slot: usize) -> [f32; 5] {
        self.rules
            .tools
            .get(&self.bag[slot].0)
            .map_or(self.rules.fists, |t| t.weapon)
    }
    pub fn attack(&mut self, cost: f32) -> bool {
        if self.stamina < cost {
            return false;
        }
        self.audio.sound("swing");
        self.stamina -= cost;
        self.dirty = true;
        true
    }
    pub fn hit(&mut self, slot: usize, id: u16, notice: String) {
        if (TOOL..ARMOR).contains(&id) && self.bag[slot].0 == id {
            self.spend(slot);
        }
        self.audio.sound("hit");
        self.message = notice;
        self.notice = 1.2;
        self.dirty = true;
    }
    pub fn weapon_id(&self, slot: usize) -> u16 {
        self.bag[slot].0
    }
    pub fn loot(&mut self, item: u16, n: u16) -> bool {
        let added = self.rules.add(&mut self.bag, (item, n));
        self.dirty |= added && n != 0;
        added
    }
    pub fn outfit(&self) -> ([u16; 6], u16) {
        (
            self.worn.map(|s| s.0),
            self.worn
                .iter()
                .filter_map(|s| self.rules.armor.get(&s.0))
                .fold(0, |mask, a| mask | a.hide),
        )
    }
    pub fn put_on(&mut self, i: usize) -> bool {
        let id = self.bag[i].0;
        if id < ARMOR {
            return false;
        }
        std::mem::swap(
            &mut self.worn[((id - ARMOR) / 64) as usize],
            &mut self.bag[i],
        );
        self.source = None;
        self.dirty = true;
        self.audio.sound("pickup");
        true
    }
    pub fn struck(&mut self, n: f32) {
        let mut stop = 0.;
        for s in &mut self.worn {
            if let Some(a) = self.rules.armor.get(&s.0) {
                stop += a.stop;
                s.1 -= 1;
                if s.1 == 0 {
                    *s = (0, 0);
                    self.audio.sound("break")
                }
            }
        }
        self.hurt(n * (1. - stop.min(0.85)));
    }
    pub fn hurt(&mut self, n: f32) {
        self.hp = (self.hp - n).max(0.);
        self.audio.sound("hit");
        self.since_hit = 0.;
        self.regen = 0.;
        self.dirty = true
    }
    pub fn tick(&mut self, w: &mut World, s: &mut Stream, frame: Frame) -> io::Result<()> {
        let Frame {
            dt,
            eye,
            dir,
            slot,
            impact,
        } = frame;
        self.audio.listener(eye, dir);
        self.mend += dt;
        if self.mend > 5. {
            self.mend = 0.;
            for (id, n) in &mut self.bag {
                if let Some(_t) = self
                    .rules
                    .tools
                    .get(id)
                    .filter(|t| t.mends && *n < t.recipe.output.1)
                {
                    *n += 1;
                    self.dirty = true;
                }
            }
        }
        self.travel.advance(dt);
        if self.tree_fall>0.{
            self.tree_fall-=dt;
            if self.tree_fall<=0.{self.audio.sound("fall")}
        }
        self.notice = (self.notice - dt).max(0.);
        if self.travel.rested > 0. && !self.dead() {
            self.hp = (self.hp + dt * 0.25).min(20.)
        }
        if impact > 14. {
            self.hurt((impact - 14.) * 1.1)
        }
        if w.get(eye.floor().as_ivec3()) == 30 {
            self.breath -= dt;
            if self.breath < 0. {
                self.breath = 1.;
                self.hurt(2.)
            }
        } else {
            self.breath = (self.breath + dt * 8.).min(20.)
        }
        if self.dead() {
            self.cancel();
            return self.save(s);
        }
        if let Some(prev) = self.last {
            let d = eye.distance(prev);
            let feet = (eye - Vec3::Y * 1.55).floor().as_ivec3();
            let wet = w.get(feet) == 30;
            if wet != self.wet {
                self.wet = wet;
                self.audio.sound("splash")
            }
            let under = (eye - Vec3::Y * 1.72).floor().as_ivec3();
            if w.solid_at((eye - Vec3::Y * 1.74).as_dvec3()) && dt > 0. {
                let dist = (eye - prev).with_y(0.).length();
                let speed = dist / dt;
                let u = ((speed - 0.8) / 5.2).clamp(0., 1.);
                self.tread += dist * 2. / (1.05 + 2. * u * u * (3. - 2. * u));
                if self.tread >= 1. {
                    self.tread = self.tread.fract();
                    self.audio.emit(
                        if wet {
                            crate::audio::Cue::Named("step_water")
                        } else {
                            crate::audio::Cue::Step(w.get(under))
                        },
                        if speed > 3. { 0.24 } else { 0.13 },
                    );
                }
            }
            if d < 40. * dt + 0.5 {
                self.walk += d
            }
            if self.walk > 100. {
                self.walk -= 100.;
                self.ep += if self.travel.rested > 0. { 0.264 } else { 0.22 };
                self.dirty = true
            }
        }
        self.last = Some(eye);
        self.since_hit += dt;
        if self.since_hit > 7. {
            self.regen += dt;
            if self.hp < 20. && self.regen > 3.2 {
                self.hp = (self.hp + 1.).min(20.);
                self.regen = 0.;
                self.dirty = true
            }
        }
        let food = &self.rules.items[self.bag[slot].0 as usize];
        if self.using && food.heal + food.stamina > 0. && (self.hp < 20. || self.stamina < 95.) {
            self.eat += dt;
            if self.eat > 1. {
                self.hp = (self.hp + food.heal).min(20.);
                self.stamina = (self.stamina + food.stamina).min(100.);
                self.audio.sound("eat");
                self.spend(slot);
                self.ep += if self.travel.rested > 0. { 0.132 } else { 0.11 };
                self.eat = 0.;
                self.using = false;
            }
        } else {
            self.eat = 0.
        }
        let hit = if self.mining {
            w.pick_at(eye, dir, REACH)
                .map(|v| v.0)
                .filter(|&p| w.can_edit(p) && !matches!(w.get(p), 30 | 31))
        } else {
            None
        };
        if self.target != hit {
            self.target = hit;
            self.progress = 0.;
            self.message.clear()
        }
        if let Some(p) = hit {
            if self
                .containers
                .get(&p)
                .is_some_and(|c| c.occupied() || c.burn > 0.)
            {
                self.message = "Empty storage and let fuel burn out first".into();
                self.progress = 0.001;
                return self.save(s);
            }
            let block = &self.rules.blocks[w.get(p) as usize];
            let (seconds, yields) = block.mining(self.rules.tools.get(&self.bag[slot].0));
            self.progress +=
                dt * if self.travel.rested > 0. { 1.2 } else { 1. } / seconds.max(0.05);
            if yields {
                self.message.clear()
            } else {
                self.message = format!("Requires tier {} pick for drops", block.tier)
            }
            if self.progress >= 1. {
                let v = w.chunks[&key(p)].cells[index(p)];
                let Some(plan) = crate::harvest::removal(w,p) else { return self.save(s); };
                // Check all cells before spending durability or drawing loot.
                if !self.clear_storage_cells(&plan.edits) {
                    self.message = "Empty storage and let fuel burn out first".into();
                    self.progress = 0.001;
                    return self.save(s);
                }
                let prior_rng = self.rng;
                let wet=w.get(eye.floor().as_ivec3() - IVec3::Y)==30;
                let tree=if crate::felling::natural(v){
                    let Some(tree)=crate::felling::Tree::plan(w,p) else{
                        self.message="Waiting for nearby terrain".into();
                        return self.save(s);
                    };
                    Some(tree)
                }else{None};
                if tree.as_ref().is_some_and(|t| !self.clear_storage_cells(&t.edits)) {
                    self.message = "Empty storage and let fuel burn out first".into();
                    self.progress = 0.001;
                    return self.save(s);
                }
                let next=match &tree{
                    Some(t)=>self.rules.fell(&self.bag,v,slot,wet,&mut self.rng,t),
                    None=>self.rules.harvest(&self.bag,v,slot,wet,&mut self.rng)
                        .and_then(|bag| self.rules.support_rewards(&bag, &plan.rewards, yields, &mut self.rng)),
                };
                if let Some(next) = next {
                    let before = self.bag;
                    let block_id = w.get(p);
                    self.bag = next;
                    let edits=tree.as_ref().map_or(plan.edits.as_slice(),|t|t.edits.as_slice());
                    if let Err(e) = s.edit_cells(w, edits, Some((self.encode(), self.worn))) {
                        self.bag = before;
                        self.rng = prior_rng;
                        return Err(e);
                    }
                    for &(q, _) in edits {
                        self.containers.remove(&q);
                        self.ovens.remove(&q);
                    }
                    if tree.is_some_and(|t|t.trunks>2){ self.audio.sound("tree"); self.tree_fall=0.7; }
                    self.audio.at(crate::audio::Cue::Dig(block_id), 0.75, p.as_vec3() + Vec3::splat(0.5));
                    self.dirty = false;
                } else {
                    self.rng = prior_rng;
                    self.message = "Bag full".into();
                    self.mining = false
                }
                self.progress = 0.;
            }
        }
        self.save(s)
    }
    pub fn scroll(&mut self, d: f32) {
        if d == 0. {
            return;
        }
        let pages = self.rules.recipes.len().div_ceil(12);
        self.page = (self.page as i32 - d.signum() as i32).rem_euclid(pages as i32) as usize;
    }
    pub fn click(&mut self, size: Vec2, cursor: Vec2, right: bool) {
        let p = (cursor - size * 0.5) / scale(size) + Vec2::new(600., 355.);
        if let Some(pos) = self.opened
            && p.x >= 600.
        {
            let c = self.containers.get_mut(&pos).unwrap();
            let q = p - Vec2::new(600., 110.);
            if q.min_element() >= 0. && q.x < 540. && q.y < 180. {
                let i = (q.x / 60.) as usize + 9 * (q.y / 60.) as usize;
                if c.furnace && i >= 3 {
                    return;
                }
                if let Some(src) = self.source.take() {
                    self.dirty |= c.transfer(i, &mut self.bag[src], right, &self.rules);
                } else if c.slots[i].0 != 0 {
                    let mut next = self.bag;
                    let (id, n) = c.slots[i];
                    let take = if right && id < TOOL { 1 } else { n };
                    if self.rules.add(&mut next, (id, take)) {
                        self.bag = next;
                        c.slots[i] = if n == take { (0, 0) } else { (id, n - take) };
                        self.dirty = true
                    }
                }
                if c.furnace {
                    self.ovens.insert(pos);
                }
            }
            return;
        }
        if self.bench && p.x >= 600. && p.x < 1180. {
            if p.y >= 15. && p.y < 65. {
                if p.x > 995. {
                    self.armor = !self.armor;
                    self.forge = true
                } else {
                    self.forge = !self.forge;
                    self.armor = false
                }
                self.message.clear();
                return;
            }
            if self.forge {
                if (100. ..340.).contains(&p.y) {
                    let i = ((p.y - 100.) / 60.) as usize;
                    if self.armor {
                        if i < 2 {
                            let n = [6, self.rules.materials][i];
                            self.armor_choice[i] =
                                (self.armor_choice[i] + if right { n - 1 } else { 1 }) % n;
                        }
                        return;
                    }
                    let n = self.rules.dimensions[i];
                    self.parts[i] = (self.parts[i] + if right { n - 1 } else { 1 }) % n;
                } else if (550. ..615.).contains(&p.y) {
                    let recipe = if self.armor {
                        &self.rules.armor[&self.armor_id()].recipe
                    } else {
                        &self.rules.tools[&tool_id(self.parts)].recipe
                    };
                    if let Some(next) = self.rules.craft(&self.bag, recipe, true) {
                        self.bag = next;
                        self.source = None;
                        self.dirty = true;
                        self.audio.sound("hammer");
                        self.message =
                            format!("Forged {}", self.rules.items[recipe.output.0 as usize].name)
                    } else {
                        self.message = "Check ingredients and space".into()
                    }
                }
                return;
            }
        }
        if (32. ..392.).contains(&p.x) && (435. ..495.).contains(&p.y) && self.opened.is_none() {
            let i = ((p.x - 32.) / 60.) as usize;
            if self.worn[i].0 != 0
                && let Some(slot) = self.bag.iter_mut().find(|s| s.0 == 0)
            {
                *slot = std::mem::take(&mut self.worn[i]);
                self.source = None;
                self.dirty = true;
            }
            return;
        }
        if p.x >= 32. && p.x < 572. && p.y >= 110. && p.y < 350. {
            let i = ((p.y - 110.) / 60.) as usize * 9 + ((p.x - 32.) / 60.) as usize;
            if right && self.source.is_none() && self.opened.is_none() && self.put_on(i) {
                return;
            }
            if let Some(src) = self.source.take() {
                if src == i {
                    return;
                }
                let (id, n) = self.bag[src];
                if id >= TOOL {
                    self.bag.swap(src, i)
                } else if self.bag[i].0 == 0 || self.bag[i].0 == id {
                    let k = (if right { 1 } else { n })
                        .min(self.rules.items[id as usize].max - self.bag[i].1);
                    self.bag[i] = (id, self.bag[i].1 + k);
                    self.bag[src].1 -= k;
                    if self.bag[src].1 == 0 {
                        self.bag[src] = (0, 0)
                    }
                } else {
                    self.bag.swap(src, i)
                }
                self.dirty = true;
            } else if self.bag[i].0 != 0 {
                self.source = Some(i)
            }
        } else if p.x >= 600. && p.x < 1190. && p.y >= 90. && p.y < 630. {
            let idx = self.page * 12 + ((p.y - 90.) / 45.) as usize;
            if let Some(q) = self.rules.recipes.get(idx) {
                if let Some(next) = self.rules.craft(&self.bag, q, self.bench) {
                    self.bag = next;
                    self.ep += if self.travel.rested > 0. { 0.264 } else { 0.22 };
                    self.message = format!(
                        "Made {} x{}",
                        self.rules.items[q.output.0 as usize].name, q.output.1
                    );
                    self.dirty = true;
                } else {
                    self.message = if q.bench && !self.bench {
                        "Right click a workbench"
                    } else {
                        "Check ingredients and space"
                    }
                    .into()
                }
            }
        }
    }
}
#[derive(Clone, Copy)]
pub struct Frame {
    pub dt: f32,
    pub eye: Vec3,
    pub dir: Vec3,
    pub slot: usize,
    pub impact: f32,
}
fn scale(size: Vec2) -> f32 {
    (size.x / 1220.).min(size.y / 820.)
}

type Draw = Vec<[f32; 4]>;
fn text(out: &mut Draw, p: Vec2, h: f32, s: &str) {
    for (j, c) in s.chars().take(80).enumerate() {
        if c != ' ' {
            out.push([
                p.x + j as f32 * h * 0.487,
                p.y,
                h,
                384. + if c.is_ascii() { c as u8 as f32 } else { 63. },
            ]);
        }
    }
}
fn tile(out: &mut Draw, p: Vec2, h: f32, (id, n): (u16, u16), on: bool) {
    out.push([p.x, p.y, h, if on { 257. } else { 256. }]);
    if id >= ARMOR {
        text(
            out,
            p + Vec2::splat(h * 0.06),
            h * 0.34,
            ["HEAD", "BODY", "LEGS", "FEET", "CAPE", "GUARD"][((id - ARMOR) / 64) as usize],
        );
        text(out, p + Vec2::new(0.04, 0.54) * h, h * 0.34, &n.to_string());
    } else if id >= TOOL {
        let kind = ((id - TOOL) / 2048) as usize;
        text(
            out,
            p + Vec2::splat(h * 0.06),
            h * 0.4,
            [
                "PICK", "AXE", "DIG", "HAM", "SWD", "RAP", "2HS", "DAG", "2HA", "MACE", "SPAR",
                "STAF", "SCY", "PST", "RIF", "SHOT", "HAL", "FLAL",
            ][kind],
        );
        text(out, p + Vec2::new(0.04, 0.54) * h, h * 0.36, &n.to_string());
    } else if id > 0 {
        out.push([p.x, p.y, h, if id >= 256 { id + 2 } else { id } as f32]);
        if n > 1 {
            text(out, p + Vec2::new(0.46, 0.54) * h, h * 0.44, &n.to_string())
        }
    }
}
impl Survival {
    fn armor_id(&self) -> u16 {
        ARMOR + self.armor_choice[0] * 64 + self.armor_choice[1]
    }
    pub fn interact(&mut self, p: IVec3, id: u8) -> bool {
        if self.rules.bench == id as u16 {
            self.cancel();
            self.bench = true;
            return true;
        }
        if crate::home::looks(id) {
            self.cancel();
            self.screen = 3;
            return true;
        }
        let storage = if crate::home::cook(id) { Some(true) } else { self.rules.storage.get(&id).copied() };
        if let Some(furnace) = storage {
            self.cancel();
            self.audio.at(crate::audio::Cue::Named("chest"), 0.65, p.as_vec3() + Vec3::splat(0.5));
            self.opened = Some(p);
            let c = self.containers.entry(p).or_default();
            if !c.occupied() {
                c.furnace = furnace
            }
            return true;
        }
        false
    }
    pub fn resume_ovens(&mut self) {
        self.ovens.extend(
            self.containers.iter().filter_map(|(&p, c)| {
                (c.furnace && (c.burn > 0. || c.work > 0. || (c.slots[0].0 != 0 && c.slots[1].0 != 0))).then_some(p)
            }),
        );
    }
    pub fn smelt(
        &mut self,
        dt: f32,
        log: &mut crate::journal::Journal,
        flush: bool,
    ) -> io::Result<()> {
        if self.ovens.is_empty() {
            return Ok(());
        }
        self.elapsed += dt;
        if self.elapsed < 0.1 && !flush {
            return Ok(());
        }
        let step = std::mem::take(&mut self.elapsed);
        let snapshot = self.encode();
        for p in &self.ovens {
            let c = self.containers.get_mut(p).unwrap();
            let active = c.burn > 0. || c.work > 0.;
            if c.tick(&self.rules, step) || active && (flush || c.burn == 0. && c.work == 0.) {
                log.transaction(snapshot, self.worn, crate::journal::Mutation::Container(*p, c))?;
            }
        }
        self.ovens.retain(|p| {
            let c = &self.containers[p];
            c.burn > 0. || c.work > 0.
        });
        Ok(())
    }
    pub fn layout(&self, size: Vec2, cursor: Vec2, selected: usize, open: bool, out: &mut Draw) {
        let k = scale(size);
        let base = size * 0.5 - Vec2::new(600., 355.) * k;
        let pos = |x, y| base + Vec2::new(x, y) * k;
        let held = &self.rules.items[self.bag[selected].0 as usize].name;
        if open && self.screen != 0 {
            let left = if self.screen == 3 { 30. } else { 390. };
            let start = pos(left, 95.);
            let width = 430. * k;
            for dy in [0., 245.] {
                out.push([start.x, start.y + dy * k, width, 512.]);
            }
            let heading = match self.screen {
                1 => "Paused",
                2 => "Options",
                3 => "Hero",
                _ => "Guide",
            };
            text(out, pos(left + 30., 120.), 44. * k, heading);
            let t = &self.travel;
            let lines = match self.screen {
                1 => vec![
                    "Resume".into(),
                    "Options".into(),
                    "Hero".into(),
                    "Guide".into(),
                    "Save and quit".into(),
                ],
                2 => vec![
                    format!("Sensitivity   < {:.1} >", t.sensitivity as f32 / 10.),
                    format!("Invert Y   {}", t.invert),
                    format!("Sound   {}", !self.audio.mute),
                    format!("Camera   {}", ["First", "Far", "Close"][t.camera as usize]),
                    "Back".into(),
                ],
                3 => vec![
                    format!(
                        "Body   < {} >",
                        if t.look[0] == 0 { "Woman" } else { "Man" }
                    ),
                    format!("Hair   < {} >", t.look[1] + 1),
                    format!("Skin   < {} >", t.look[2] + 1),
                    format!("Hair color   < {} >", t.look[3] + 1),
                    "Back".into(),
                ],
                _ => vec![
                    "E   Inventory / craft".into(),
                    "V   Change camera".into(),
                    "Shift   Sprint".into(),
                    "Ctrl   Crouch / dive".into(),
                    "Back".into(),
                ],
            };
            for (i, line) in lines.iter().enumerate() {
                let y = 190. + 69. * i as f32;
                let mouse = (cursor - pos(left, y)) / k;
                let on = (0. ..430.).contains(&mouse.x) && (0. ..60.).contains(&mouse.y);
                text(
                    out,
                    pos(left + 28., y + 10.),
                    31. * k,
                    &format!("{} {line}", if on { ">" } else { " " }),
                );
            }
            if matches!(self.screen, 2 | 3) {
                text(
                    out,
                    pos(left + 27., 546.),
                    21. * k,
                    "Left next / right previous",
                );
            }
            return;
        }
        if open {
            out.push([base.x, base.y, 1200. * k, 512.]);
            text(out, pos(30., 20.), 42. * k, "Inventory");
            text(
                out,
                pos(32., 71.),
                25. * k,
                "Select a stack, then left move / right one",
            );
            for (i, &stack) in self.bag.iter().enumerate() {
                let p = pos(32. + (i % 9) as f32 * 60., 110. + (i / 9) as f32 * 60.);
                tile(out, p, 58. * k, stack, self.source == Some(i));
                let d = (cursor - p) / k;
                if d.min_element() >= 0. && d.max_element() < 58. {
                    text(
                        out,
                        pos(30., 370.),
                        32. * k,
                        &self.rules.items[stack.0 as usize].name,
                    )
                }
            }
            if self.opened.is_none() {
                for (i, &s) in self.worn.iter().enumerate() {
                    let p = pos(32. + 60. * i as f32, 435.);
                    tile(out, p, 58. * k, s, false);
                    let d = (cursor - p) / k;
                    if d.min_element() >= 0. && d.max_element() < 58. {
                        text(
                            out,
                            pos(32., 370.),
                            27. * k,
                            &self.rules.items[s.0 as usize].name,
                        )
                    }
                }
                text(
                    out,
                    pos(32., 510.),
                    24. * k,
                    "Right click to equip / click worn to remove",
                );
                text(
                    out,
                    pos(32., 550.),
                    23. * k,
                    "V Camera    E Close    Esc Options",
                );
            }
            text(out, pos(32., 605.), 28. * k, &self.message);
            if let Some(p) = self.opened {
                let c = &self.containers[&p];
                text(
                    out,
                    pos(600., 20.),
                    37. * k,
                    if c.furnace { "Furnace" } else { "Storage" },
                );
                for (i, &s) in c
                    .slots
                    .iter()
                    .take(if c.furnace { 3 } else { 27 })
                    .enumerate()
                {
                    tile(
                        out,
                        pos(600. + 60. * (i % 9) as f32, 110. + 60. * (i / 9) as f32),
                        58. * k,
                        s,
                        false,
                    );
                }
                if c.furnace {
                    text(out, pos(600., 78.), 21. * k, "In    Fuel  Out");
                    text(
                        out,
                        pos(600., 190.),
                        27. * k,
                        &format!("Fuel {:.1}s   Work {:.0}%", c.burn, c.work * 100.),
                    );
                }
                text(
                    out,
                    pos(600., 325.),
                    25. * k,
                    "Select in bag then click to store",
                );
                text(
                    out,
                    pos(600., 360.),
                    25. * k,
                    "Click to take / right for one",
                );
            } else if self.forge && self.bench {
                let t = &self.rules.tools[&tool_id(self.parts)];
                text(
                    out,
                    pos(600., 20.),
                    33. * k,
                    "[Crafting]   Forge       [Armor]",
                );
                let recipe = if self.armor {
                    &self.rules.armor[&self.armor_id()].recipe
                } else {
                    &t.recipe
                };
                text(out, pos(600., 65.), 22. * k, "Left next / right previous");
                if self.armor {
                    let id = self.armor_id();
                    text(
                        out,
                        pos(600., 108.),
                        32. * k,
                        &format!(
                            "Slot    < {} >",
                            ["Head", "Chest", "Legs", "Feet", "Cloak", "Shield"]
                                [self.armor_choice[0] as usize]
                        ),
                    );
                    text(
                        out,
                        pos(600., 168.),
                        29. * k,
                        &format!("Material < {} >", self.rules.items[id as usize].name),
                    );
                    text(
                        out,
                        pos(600., 275.),
                        26. * k,
                        &format!(
                            "Blunt protection {:.1}%   {} uses",
                            self.rules.armor[&id].stop * 100.,
                            recipe.output.1
                        ),
                    );
                } else {
                    for (i, label) in ["Shape", "Head", "Handle", "Gem"].iter().enumerate() {
                        text(
                            out,
                            pos(600., 108. + 60. * i as f32),
                            32. * k,
                            &format!("{label}   < {} >", t.parts[i]),
                        );
                    }
                    text(
                        out,
                        pos(600., 342.),
                        27. * k,
                        &format!("Tier {}    {} uses", t.tier, t.recipe.output.1),
                    );
                }
                for (i, (n, ids)) in recipe.needs.iter().enumerate() {
                    let have: u32 = self
                        .bag
                        .iter()
                        .filter(|s| ids.contains(&s.0))
                        .map(|s| s.1 as u32)
                        .sum();
                    let name = if ids.len() == 1 {
                        &self.rules.items[ids[0] as usize].name
                    } else if ids.contains(&80) {
                        "Any plank"
                    } else {
                        "Any stone"
                    };
                    text(
                        out,
                        pos(600., 385. + 31. * i as f32),
                        25. * k,
                        &format!("{have}/{n} {name}"),
                    );
                }
                let ready = self.rules.craft(&self.bag, recipe, true).is_some();
                text(
                    out,
                    pos(600., 559.),
                    34. * k,
                    if ready {
                        "[ Forge ]"
                    } else {
                        "Need parts or space"
                    },
                );
            } else {
                text(
                    out,
                    pos(600., 20.),
                    37. * k,
                    if self.bench {
                        "Workbench  [Forge]    [Armor]"
                    } else {
                        "Crafting"
                    },
                );
                text(
                    out,
                    pos(600., 60.),
                    23. * k,
                    &format!(
                        "Wheel {}/{}    + Ready    * Needs bench",
                        self.page + 1,
                        self.rules.recipes.len().div_ceil(12)
                    ),
                );
                for (i, r) in self
                    .rules
                    .recipes
                    .iter()
                    .skip(self.page * 12)
                    .take(12)
                    .enumerate()
                {
                    let y = 90. + 45. * i as f32;
                    let ready = self.rules.craft(&self.bag, r, self.bench).is_some();
                    tile(out, pos(600., y), 44. * k, r.output, ready);
                    let mark = if ready {
                        "+"
                    } else if r.bench && !self.bench {
                        "*"
                    } else {
                        "-"
                    };
                    let line = format!(
                        "{mark} {} x{}",
                        self.rules.items[r.output.0 as usize].name, r.output.1
                    );
                    text(out, pos(648., y), 24. * k, &line);
                    let need = r
                        .needs
                        .iter()
                        .map(|(n, ids)| {
                            format!(
                                "{n} {}",
                                match ids.first() {
                                    Some(80) if ids.len() > 1 => "Any plank",
                                    Some(85) if ids.len() > 1 => "Any log",
                                    Some(3) if ids.len() > 1 => "Any stone",
                                    Some(id) => &self.rules.items[*id as usize].name,
                                    None => "?",
                                }
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" + ");
                    text(
                        out,
                        pos(648., y + 22.),
                        (1060. / need.len().max(1) as f32).min(21.) * k,
                        &need,
                    );
                }
            }
        } else {
            text(
                out,
                Vec2::splat(14.),
                29. * k,
                &format!(
                    "HP {:.0}/20   Stamina {:.0}   Air {:.0}   EP {:.1}   E Inventory",
                    self.hp.ceil(),
                    self.stamina,
                    self.breath,
                    self.ep
                ),
            );
            let prompt = if self.respawning {
                "Preparing respawn...".into()
            } else if self.dead() {
                "You died   Enter to respawn".into()
            } else if self.notice > 0. {
                self.message.clone()
            } else if self.progress > 0. {
                format!("Mining {:.0}%  {}", self.progress * 100., self.message)
            } else if self.eat > 0. {
                format!("Eating {:.0}%", self.eat * 100.)
            } else {
                held.clone()
            };
            text(
                out,
                Vec2::new(
                    size.x * 0.5 - prompt.len() as f32 * 7. * k,
                    size.y - 123. * k,
                ),
                29. * k,
                &prompt,
            );
        }
        for (i, &stack) in self.bag.iter().take(9).enumerate() {
            let on = i == selected;
            tile(
                out,
                Vec2::new(
                    size.x * 0.5 + (69. * i as f32 - 307.) * k,
                    size.y - (86. + if on { 5. } else { 0. }) * k,
                ),
                62. * k,
                stack,
                on,
            );
        }
    }
}
#[test]
#[ignore = "requires hp.Rules"]
fn survival_loop() {
    let mut game = Survival::new(1337);
    let mut world = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let (mut stream, _) = Stream::start(5, true, crate::journal::Journal::default()).unwrap();
    let eye = world.start;
    let p = eye.floor().as_ivec3() - IVec3::Y;
    world.edit(p, 32);
    game.mining = true;
    for _ in 0..58 {
        game.tick(
            &mut world,
            &mut stream,
            Frame {
                dt: 0.05,
                eye,
                dir: Vec3::NEG_Y,
                slot: 0,
                impact: 0.,
            },
        )
        .unwrap()
    }
    assert_eq!(game.bag[2], (85, 1));
    assert_eq!(world.get(p), 0);
    game.cancel();
    let size = Vec2::new(1220., 820.);
    for row in [0., 8.] {
        game.click(size, Vec2::new(655., 160. + row * 45.), false)
    }
    assert_eq!(game.bag[2], (108, 1));
    let plan = crate::doors::placement(&world, p, 108, |_| false).unwrap();
    game.place(2, &plan, &mut world, &mut stream).unwrap();
    assert_eq!(world.get(p), 108);
    assert_eq!(game.bag[2], (0, 0));
    game.hurt(4.);
    game.using = true;
    for _ in 0..22 {
        game.tick(
            &mut world,
            &mut stream,
            Frame {
                dt: 0.05,
                eye,
                dir: Vec3::NEG_Y,
                slot: 0,
                impact: 0.,
            },
        )
        .unwrap()
    }
    assert_eq!(game.bag[0].1, 4);
    assert_eq!(game.hp, 17.);
    let mut loaded = Survival::new(1);
    loaded.restore(stream.log.state.unwrap()).unwrap();
    assert_eq!(loaded.encode(), game.encode());
}

#[test]
#[ignore = "requires hp.Rules"]
fn workbench_to_chest() {
    let mut s = Survival::new(7);
    s.bag = [(0, 0); 36];
    s.bag[0] = (80, 3);
    s.bag[1] = (256, 1);
    let size = Vec2::new(1220., 820.);
    let point = |x: f32, y: f32| Vec2::new(x + 10., y + 55.);
    assert!(s.interact(IVec3::ONE, 108));
    s.click(size, point(810., 40.), false);
    assert!(s.forge);
    s.click(size, point(680., 565.), false);
    assert_eq!(s.bag[0], (TOOL, 90));
    let chest = IVec3::new(-8, 44, -27);
    assert!(s.interact(chest, 110));
    s.click(size, point(45., 130.), false);
    s.click(size, point(620., 130.), true);
    assert_eq!(s.containers[&chest].slots[0], (TOOL, 90));
    assert_eq!(s.bag[0], (0, 0));
    s.click(size, point(620., 130.), true);
    assert_eq!(s.bag[0], (TOOL, 90));
    let mut loaded = Survival::new(7);
    loaded.restore(s.encode()).unwrap();
    assert_eq!(loaded.bag, s.bag);
}

impl Survival {
    // Returns true only for Save and quit.
    pub fn menu(&mut self, size: Vec2, cursor: Vec2, right: bool) -> bool {
        let p = (cursor - size * 0.5) / scale(size) + Vec2::new(600., 355.);
        let left = if self.screen == 3 { 30. } else { 390. };
        if !(left..left + 430.).contains(&p.x)
            || !(190. ..535.).contains(&p.y)
            || (p.y - 190.) % 69. >= 60.
        {
            return false;
        }
        let row = ((p.y - 190.) / 69.) as usize;
        let next = |n: u8, max: u8| (n + if right { max - 1 } else { 1 }) % max;
        match (self.screen, row) {
            (1, 4) => return true,
            (1, i) => self.screen = [0, 2, 3, 4][i],
            (_, 4) => self.screen = 1,
            (2, 0) => self.travel.sensitivity = next(self.travel.sensitivity - 1, 30) + 1,
            (2, 1) => self.travel.invert = !self.travel.invert,
            (2, 2) => self.audio.mute = !self.audio.mute,
            (2, 3) => self.travel.camera = next(self.travel.camera, 3),
            (3, i) => self.travel.look[i] = next(self.travel.look[i], [2, 15, 9, 13][i]),
            _ => {}
        }
        false
    }
}

#[test]
#[ignore = "requires hp.Rules"]
fn bench_armor_and_damage() {
    let mut s = Survival::new(7);
    assert_eq!(s.worn.iter().filter(|q| q.0 != 0).count(), 4);
    let size = Vec2::new(1220., 820.);
    let click =
        |s: &mut Survival, x: f32, y: f32, right| s.click(size, Vec2::new(x + 10., y + 55.), right);
    s.bag[0] = (283, 4);
    assert!(s.interact(IVec3::ONE, 108));
    click(&mut s, 1070., 35., false);
    click(&mut s, 640., 580., false);
    assert_eq!(s.bag[0], (ARMOR, 169));
    click(&mut s, 42., 130., true);
    assert_eq!(s.worn[0], (ARMOR, 169));
    assert_eq!(s.bag[0], (0, 0));
    s.struck(5.);
    assert!(s.hp > 15. && s.hp < 20.);
    assert_eq!(s.worn[0], (ARMOR, 168));
    click(&mut s, 42., 460., false);
    assert_eq!(s.worn[0], (0, 0));
    assert_eq!(s.bag[0], (ARMOR, 168));
}

#[test]
#[ignore = "requires hp.Rules"]
fn reject_invalid_survival_snapshot_without_mutation() {
    let mut s = Survival::new(5);
    let original = s.encode();
    let mut bad = original;
    bad[..2].copy_from_slice(&u16::MAX.to_le_bytes());
    assert!(s.restore(bad).is_err());
    assert_eq!(s.encode(), original);
    bad = original;
    bad[152..156].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(s.restore(bad).is_err());
    assert_eq!(s.encode(), original);
    bad = original;
    bad[144..152].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(s.restore(bad).is_err());
    assert_eq!(s.encode(), original);
    s.restore(original).unwrap();
    s.validate_equipment_and_containers().unwrap();
    s.worn[0] = (80,1);
    assert!(s.validate_equipment_and_containers().is_err());
}

#[test]
#[ignore = "requires prepared rules, reference world and live bridge"]
fn door_survival_inventory_and_pair() {
    let mut game=Survival::new(9);
    let mut w=World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let (mut stream,_)=Stream::start(5,true,crate::journal::Journal::default()).unwrap();
    let start=w.start.floor().as_ivec3();
    let p=IVec3::new(start.x,490,start.z);
    let q=p+IVec3::Y;
    assert!(w.edit(p,0));assert!(w.edit(q,0));assert!(w.edit(q+IVec3::Y,0));
    game.bag=[(0,0);36];game.bag[0]=(77,1);
    let plan=crate::doors::placement(&w,p,77,|_|false).unwrap();
    game.place(0,&plan,&mut w,&mut stream).unwrap();
    assert_eq!(game.bag[0],(0,0));
    assert_eq!(w.word(p),Some(77));assert_eq!(w.word(q),Some(77|0x0800));
    assert!(game.toggle_door(&mut w,&mut stream,q).unwrap());
    assert_eq!(w.word(p),Some(77|0x0400));assert_eq!(w.word(q),Some(77|0x0c00));
    assert!(game.toggle_door(&mut w,&mut stream,p).unwrap());
    game.mining=true;
    let eye=q.as_vec3()+Vec3::new(0.5,2.5,0.5);
    // Clear intervening air even if a future reference fixture changes height.
    assert!(w.edit(q+IVec3::Y*2,0));
    for _ in 0..600 {
        game.tick(&mut w,&mut stream,Frame{dt:0.05,eye,dir:Vec3::NEG_Y,slot:0,impact:0.}).unwrap();
        if w.get(q)==0 {break;}
    }
    assert_eq!(w.get(p),0);assert_eq!(w.get(q),0);
    assert_eq!(game.bag[0],(77,1));
    assert_eq!(stream.log.state,Some(game.encode()));
    assert_eq!(stream.log.edits[&key(p)][&index(p)],0);
    assert_eq!(stream.log.edits[&key(q)][&index(q)],0);
}

#[test]
#[ignore = "requires hp.Rules"]
fn respawn_state_and_location_are_one_durable_record() {
    let path = std::env::temp_dir().join(format!("hp-respawn-{}-{:?}.hps", std::process::id(), std::thread::current().id()));
    let mut game = Survival::new(19);
    game.hurt(20.);
    let mut journal = crate::journal::Journal::load(&path, 19, Some(game.encode())).unwrap();
    journal.transaction(game.encode(), game.worn, crate::journal::Mutation::Player).unwrap();
    let eye = Vec3::new(9.5, 140., -22.5);
    game.finish_respawn(&mut journal, eye, 0.2, -0.1, 4).unwrap();
    assert!(!game.dead());
    assert_eq!(journal.state, Some(game.encode()));
    assert_eq!(journal.travel.unwrap().eye, eye);
    let state = game.encode();
    drop(journal);
    let recovered = crate::journal::Journal::load(&path, 19, Some(Survival::new(19).encode())).unwrap();
    assert_eq!(recovered.state, Some(state));
    assert_eq!(recovered.travel.unwrap().eye, eye);
    drop(recovered);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires game packs and generator"]
fn fell_save_reopen() {
    let path=std::env::temp_dir().join(format!("hp-felling-{}.save",std::process::id()));
    let mut s=Survival::new(5);
    let before=s.encode();
    let log=crate::journal::Journal::load(&path,5,Some(before)).unwrap();
    let (mut stream,_)=Stream::start(5,true,log).unwrap();
    let mut w=World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let p=IVec3::new(95,450,95);
    for i in 0..6 {assert!(w.edit(p+IVec3::Y*i,32));}
    for x in -2..=2 {for z in -2..=2 {
        assert!(w.edit(p+IVec3::new(x,6,z),40));
    }}
    let tree=crate::felling::Tree::plan(&w,p).unwrap();
    assert_eq!(tree.edits.len(),31);
    let mut rng=s.rng;
    assert!(s.rules.fell(&[(80,99);36],32,0,false,&mut rng,&tree).is_none());
    assert_eq!(rng,s.rng);
    s.mining=true;
    for _ in 0..100{
        s.tick(&mut w,&mut stream,Frame{eye:p.as_vec3()+Vec3::new(0.5,0.5,2.5),dir:Vec3::NEG_Z,dt:0.05,impact:0.,slot:0}).unwrap();
        if w.get(p)==0 {break}
    }
    for &(q,_) in &tree.edits{assert_eq!(w.get(q),0);}
    assert!(s.bag.contains(&(85,6)));
    for id in [379,64,256]{assert!(s.bag.iter().any(|&(i,n)|i==id&&n>0));}
    drop(stream);
    let j=crate::journal::Journal::load(&path,5,Some(before)).unwrap();
    assert_eq!(j.state.unwrap(),s.encode());
    for &(q,_) in &tree.edits{assert_eq!(j.edits[&key(q)][&index(q)],0);}
    drop(j);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires prepared rules, reference world and live bridge"]
fn support_collapse_rewards_and_reopen() {
    let mut game=Survival::new(9);
    let mut w=World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let start=w.start.floor().as_ivec3();
    let p=IVec3::new(start.x,490,start.z);
    let q=p+IVec3::Y;
    assert!(w.edit(p,80)); assert!(w.edit(q,75)); assert!(w.edit(q+IVec3::Y,0));
    game.bag=[(0,0);36];
    let plan=crate::harvest::removal(&w,p).unwrap();
    assert_eq!(plan.edits,[(p,0),(q,0)]);
    assert_eq!(plan.rewards,[75]);
    let initial=game.encode();
    let before=game.rng;
    let bag=game.rules.harvest(&game.bag,80,0,false,&mut game.rng).unwrap();
    game.bag=game.rules.support_rewards(&bag,&plan.rewards,true,&mut game.rng).unwrap();
    assert!(game.bag.iter().any(|&(id,n)|id==75 && n>0));
    let full=[(80,game.rules.items[80].max);36];
    let mut rng=before;
    assert!(game.rules.support_rewards(&full,&plan.rewards,true,&mut rng).is_none());
    assert_eq!(rng,before);
    let path=std::env::temp_dir().join(format!("hp-support-{}-{:?}.hps",std::process::id(),std::thread::current().id()));
    let state=game.encode();
    let journal=crate::journal::Journal::load(&path,9,Some(initial)).unwrap();
    let (mut stream,_)=Stream::start(5,true,journal).unwrap();
    stream.edit_cells(&mut w,&plan.edits,Some((state,game.worn))).unwrap();
    assert_eq!(w.get(p),0); assert_eq!(w.get(q),0);
    drop(stream);
    let reopened=crate::journal::Journal::load(&path,9,Some(initial)).unwrap();
    assert_eq!(reopened.state,Some(state));
    assert_eq!(reopened.edits[&key(p)][&index(p)],0);
    assert_eq!(reopened.edits[&key(q)][&index(q)],0);
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires hp.Rules"]
fn home_furniture_interactions() {
    let mut game=Survival::new(5);
    for (i,id) in [199,203,243].into_iter().enumerate() {
        let p=IVec3::new(i as i32,120,0);
        assert!(game.interact(p,id));
        assert!(game.containers[&p].furnace);
        assert_eq!(game.opened,Some(p));
    }
    for id in [211,248] {
        assert!(game.interact(IVec3::ONE,id));
        assert_eq!(game.screen,3);
        assert!(game.opened.is_none());
    }
}
