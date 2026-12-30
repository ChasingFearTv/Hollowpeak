use crate::world::{Key, index, key};
use glam::IVec3;
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{self, BufReader, ErrorKind::InvalidData, Read, Seek, Write},
    path::Path,
};

// HPS1 tag 4: one checksummed survival transaction. Older clients must not
// open saves written by this version. Legacy records remain readable.
const TX_SIZE: usize = 332;
const TX_PLAYER: u8 = 0;
const TX_BLOCK: u8 = 1;
const TX_CONTAINER: u8 = 2;
// CP11: shared bounded atomic block batch for doors and future structures.
// HPE1 recognizes the otherwise invalid Y=0x8000 marker; HPS1 uses tag 4.
// Older clients cannot read these records. Existing records remain readable.
const TX_BATCH: u8 = 3;
pub(crate) const MAX_BATCH: usize = 10;
// Multi-cell removals and water fills use a bounded variable-length record. The header
// checksum protects the count before recovery decides a torn tail is safe.
const TIMER_MARKER:[u8;4]=[0,128,6,0];
const MIXED:u16=u16::MAX;
const FILL_MARKER: [u8;4] = [0,128,5,0];
const MAX_FILL:usize=5712; // 700 trunks + 5000 leaves plus final neighbours
const BATCH_MARKER: [u8; 4] = [0, 128, 4, 0];
pub(crate) type Edit = (IVec3, u16);
pub(crate) type Snapshot = ([u8; 168], [crate::bag::Stack; 6]);
pub(crate) fn valid_batch(edits: &[Edit]) -> bool {
    (2..=MAX_BATCH).contains(&edits.len()) && edits.iter().enumerate().all(|(i, (p, _))| {
        (1..512).contains(&p.y) && !edits[..i].iter().any(|(q, _)| p == q)
    })
}


fn valid_fill(edits:&[Edit])->bool {
    if !(MAX_BATCH+1..=MAX_FILL).contains(&edits.len()) {return false}
    let mut seen=std::collections::HashSet::with_capacity(edits.len());
    let word=edits[0].1;
    edits.iter().all(|&(p,id)|((matches!(word,0|30)&&id==word)||matches!(id,32..=36|40..=44)) && (1..512).contains(&p.y) && seen.insert(p))
}
pub enum Mutation<'a> {
    Player,
    Block(IVec3, u16),
    Container(IVec3, &'a crate::storage::Container),
}

#[derive(Default)]
pub struct Journal {
    file: Option<File>,
    // A failed write or durability barrier may leave an ambiguous tail.
    // Never append again until a fresh replay has resolved it.
    poisoned: bool,
    durability: crate::profile::Samples,
    pub worn: Option<[crate::bag::Stack; 6]>,
    pub travel: Option<crate::travel::Travel>,
    pub containers: HashMap<IVec3, crate::storage::Container>,
    pub state: Option<[u8; 168]>,
    pub edits: HashMap<Key, HashMap<usize, u16>>,
    pub(crate) garden:crate::garden::Garden,
}

impl Journal {
    pub fn open(path: &Path, seed: i32) -> io::Result<Self> {
        Self::load(path, seed, None)
    }
    pub fn load(path: &Path, seed: i32, state: Option<[u8; 168]>) -> io::Result<Self> {
        let mut f = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(path)?;
        f.try_lock().map_err(io::Error::other)?;
        let header = crate::world_id::encode(seed, state.is_some());
        let mut head = [0; crate::world_id::HEADER];
        let got = read_prefix(&mut f, &mut head)?;
        // Finish a new or interrupted creation. No record can follow a short
        // header, so nothing is lost. Any other content is left untouched.
        let start = if got < header.len() && header.starts_with(&head[..got]) {
            f.rewind()?;
            f.write_all(&header)?;
            f.sync_all()?;
            header.len()
        } else {
            crate::world_id::check(&head[..got], seed, state.is_some())?
        } as u64;
        f.seek(io::SeekFrom::Start(start))?;
        let mut log = Self {
            garden:crate::garden::Garden::new(seed),
            state,
            ..Default::default()
        };
        let base = if state.is_some() { 184 } else { 16 };
        let mut valid_end = start;
        let incomplete;
        {
            // Bound replay scratch space independently of historical journal size.
            let mut reader = BufReader::new(&mut f);
            let mut record = [0; TX_SIZE];
            loop {
                let got = read_prefix(&mut reader, &mut record[..base])?;
                if got < base {
                    incomplete = got != 0;
                    break;
                }
                if record[8..12] == FILL_MARKER {
                    let count = u32::from_le_bytes(record[..4].try_into().unwrap()) as usize;
                    let word=u16::from_le_bytes([record[4],record[5]]);
                    if !(11..=MAX_FILL).contains(&count) || !matches!(word,0|30|MIXED) || record[6..8] != [0;2]
                        || checksum(&record[..12]) != record[12..16] {
                        return Err(InvalidData.into());
                    }
                    let start = if state.is_some() {208} else {16};
                    let stride=if word==MIXED{12}else{10};
                    let n = start + count * stride + 4;
                    let mut buf=vec![0;n];
                    buf[..base].copy_from_slice(&record[..base]);
                    if read_prefix(&mut reader,&mut buf[base..])? != n-base {
                        incomplete=true;
                        break;
                    }
                    if checksum(&buf[..n-4]) != buf[n-4..] {return Err(InvalidData.into());}
                    let mut edits=Vec::with_capacity(count);
                    for b in buf[start..n-4].chunks_exact(stride) {
                        let p=IVec3::new(i32::from_le_bytes(b[..4].try_into().unwrap()),
                            u16::from_le_bytes([b[8],b[9]]) as i32,
                            i32::from_le_bytes(b[4..8].try_into().unwrap()));
                        edits.push((p,if word==MIXED{u16::from_le_bytes([b[10],b[11]])}else{word}));
                    }
                    if !valid_fill(&edits) {return Err(InvalidData.into());}
                    let snapshot=state.map(|_|(buf[16..184].try_into().unwrap(),decode_worn(&buf[184..208])));
                    log.publish_batch(&edits,snapshot);
                    valid_end+=n as u64;
                    continue;
                }
                let extended = state.is_some() && record[9] & 128 != 0;
                let batch_marker = record[8..12] == BATCH_MARKER || record[8..12]==TIMER_MARKER;
                let n = if batch_marker || extended && record[10..12] == [4, 0] {
                    TX_SIZE
                } else if extended { 304 } else { base };
                if n > base && read_prefix(&mut reader, &mut record[base..n])? != n - base {
                    incomplete = true;
                    break;
                }
                log.replay(&record[..n], extended)?;
                valid_end += n as u64;
            }
        }
        // Only a short final record is repairable. A bad complete record or an
        // actual read error returns above, without changing any file bytes.
        if incomplete {
            f.set_len(valid_end)?;
            f.sync_all()?;
        }
        f.seek(io::SeekFrom::End(0))?;
        log.file = Some(f);
        Ok(log)
    }
    fn replay(&mut self, r: &[u8], extended: bool) -> io::Result<()> {
        let n = r.len();
        if checksum(&r[..n - 4]) != r[n - 4..] {
            return Err(InvalidData.into());
        }
        let p = IVec3::new(
            i32::from_le_bytes(r[..4].try_into().unwrap()),
            u16::from_le_bytes([r[8], r[9]]) as i32,
            i32::from_le_bytes(r[4..8].try_into().unwrap()),
        );
        if n==TX_SIZE && r[8..12]==TIMER_MARKER {
            let count=r[0] as usize;
            if !(1..=26).contains(&count)||r[1..8]!=[0;7]{return Err(InvalidData.into());}
            for bytes in r[12..12+count*12].as_chunks::<12>().0{
                let pos=IVec3::new(i32::from_le_bytes(bytes[..4].try_into().unwrap()),
                    u16::from_le_bytes([bytes[8],bytes[9]]) as i32,
                    i32::from_le_bytes(bytes[4..8].try_into().unwrap()));
                let t=u16::from_le_bytes([bytes[10],bytes[11]]);
                if !self.garden.restore(pos,t){return Err(InvalidData.into());}
            }
            return Ok(());
        }
        if n == TX_SIZE && r[326] == TX_BATCH {
            return self.replay_batch(r);
        }
        if extended && r[10..12] == [4, 0] {
            if n != TX_SIZE || self.state.is_none() || r[327] != 0 {
                return Err(InvalidData.into());
            }
            let pos = IVec3::new(p.x, p.y & 32767, p.z);
            let word = u16::from_le_bytes([r[324], r[325]]);
            match r[326] {
                TX_PLAYER if pos == IVec3::ZERO && word == 0 => (),
                TX_BLOCK if (1..512).contains(&pos.y) => {
                    self.insert(pos, word);
                    self.containers.remove(&pos);
                }
                TX_CONTAINER if (1..512).contains(&pos.y) && word == 0 => {
                    let c = crate::storage::Container::decode(&r[180..300])?;
                    self.containers.insert(pos, c);
                }
                _ => return Err(InvalidData.into()),
            }
            self.state = Some(r[12..180].try_into().unwrap());
            self.worn = Some(decode_worn(&r[300..324]));
            return Ok(());
        }
        if let Some(snapshot) = &mut self.state {
            snapshot.copy_from_slice(&r[12..180]);
            if extended {
                match r[10..12] {
                    [3, 0] if p.x == 0 && p.y == 32768 && p.z == 0 => {
                        self.worn = Some(decode_worn(&r[180..204]));
                    }
                    [2, 0] if p.x == 0 && p.y == 32768 && p.z == 0 => {
                        self.travel = Some(crate::travel::Travel::decode(&r[180..300])?);
                    }
                    [1, 0] if (1..512).contains(&(p.y & 32767)) => {
                        let pos = IVec3::new(p.x, p.y & 32767, p.z);
                        self.containers.insert(pos, crate::storage::Container::decode(&r[180..300])?);
                    }
                    _ => return Err(InvalidData.into()),
                }
                return Ok(());
            }
            if p == IVec3::ZERO && r[10..12] == [0, 0] {
                return Ok(());
            }
        }
        if !(1..512).contains(&p.y) {
            return Err(InvalidData.into());
        }
        // Old HPE1 records stored just the id and implied PLACED.
        let word = u16::from_le_bytes([r[10], r[11]]);
        self.insert(p, if word == 0 { 0 } else { word ^ 0x8000 });
        if self.state.is_some() {
            self.containers.remove(&p);
        }
        Ok(())
    }
    fn replay_batch(&mut self, r: &[u8]) -> io::Result<()> {
        let count = usize::from(r[327]);
        if r[..8] != [0; 8] || r[8..12] != BATCH_MARKER || r[324..326] != [0; 2]
            || !(2..=MAX_BATCH).contains(&count)
            || r[180+count*12..300].iter().any(|&v| v != 0)
            || self.state.is_none() && (r[12..180].iter().chain(&r[300..324]).any(|&v| v != 0))
        { return Err(InvalidData.into()); }
        let mut edits = [(IVec3::ZERO, 0); MAX_BATCH];
        for (e, b) in edits[..count].iter_mut().zip(r[180..180+count*12].as_chunks::<12>().0) {
            *e = (IVec3::new(i32::from_le_bytes(b[..4].try_into().unwrap()),
                i32::from(u16::from_le_bytes([b[8], b[9]])),
                i32::from_le_bytes(b[4..8].try_into().unwrap())), u16::from_le_bytes([b[10],b[11]]));
        }
        if !valid_batch(&edits[..count]) { return Err(InvalidData.into()); }
        let snapshot = self.state.map(|_| (r[12..180].try_into().unwrap(), decode_worn(&r[300..324])));
        self.publish_batch(&edits[..count], snapshot);
        Ok(())
    }
    fn publish_batch(&mut self, edits: &[Edit], snapshot: Option<Snapshot>) {
        if let Some((state, worn)) = snapshot {
            self.state = Some(state);
            self.worn = Some(worn);
        }
        for &(p, word) in edits {
            self.insert(p, word);
            self.containers.remove(&p);
        }
    }
    pub(crate) fn batch(&mut self, edits: &[Edit], snapshot: Option<Snapshot>) -> io::Result<()> {
        if !valid_batch(edits) && !valid_fill(edits) { return Err(io::ErrorKind::InvalidInput.into()); }
        match (self.state.is_some(), snapshot.is_some()) {
            (true, false) => return Err(io::ErrorKind::InvalidInput.into()),
            (false, true) if self.file.is_some() => return Err(io::ErrorKind::InvalidInput.into()),
            _ => (),
        }
        if edits.len()>MAX_BATCH {
            let word=if edits.iter().all(|e|e.1==edits[0].1)&&matches!(edits[0].1,0|30){edits[0].1}else{MIXED};
            let mut bytes=Vec::with_capacity(212+edits.len()*12);
            bytes.extend((edits.len() as u32).to_le_bytes());
            bytes.extend(u32::from(word).to_le_bytes());
            bytes.extend(FILL_MARKER);
            bytes.extend(checksum(&bytes));
            if let Some((state,worn))=snapshot {
                bytes.extend(state);
                bytes.extend([0;24]);
                encode_worn(&mut bytes[184..208],worn);
            }
            for &(p,id) in edits{
                bytes.extend(p.x.to_le_bytes());
                bytes.extend(p.z.to_le_bytes());
                bytes.extend((p.y as u16).to_le_bytes());
                if word==MIXED{bytes.extend(id.to_le_bytes());}
            }
            bytes.extend(checksum(&bytes));
            self.durable_record(&bytes)?;
            self.publish_batch(edits,snapshot);
            return Ok(());
        }
        let mut r = [0; TX_SIZE];
        r[8..12].copy_from_slice(&BATCH_MARKER);
        if let Some((state, worn)) = snapshot {
            r[12..180].copy_from_slice(&state);
            encode_worn(&mut r[300..324], worn);
        }
        for (&(p, word), b) in edits.iter().zip(r[180..300].as_chunks_mut::<12>().0) {
            b[..4].copy_from_slice(&p.x.to_le_bytes());
            b[4..8].copy_from_slice(&p.z.to_le_bytes());
            b[8..10].copy_from_slice(&(p.y as u16).to_le_bytes());
            b[10..12].copy_from_slice(&word.to_le_bytes());
        }
        r[326] = TX_BATCH;
        r[327] = edits.len() as u8;
        let sum = checksum(&r[..328]);
        r[328..].copy_from_slice(&sum);
        self.durable_record(&r)?;
        self.publish_batch(edits, snapshot);
        Ok(())
    }
    pub(crate) fn save_garden(&mut self)->io::Result<()>{
        let timers=self.garden.pending();
        if timers.is_empty(){return Ok(())}
        let mut batch=Vec::with_capacity(timers.len().div_ceil(26)*TX_SIZE);
        for chunk in timers.chunks(26){
            let mut r=[0;TX_SIZE];
            r[0]=chunk.len() as u8;
            r[8..12].copy_from_slice(&TIMER_MARKER);
            for (&(p,t),b) in chunk.iter().zip(r[12..324].as_chunks_mut::<12>().0){
                b[..4].copy_from_slice(&p.x.to_le_bytes());
                b[4..8].copy_from_slice(&p.z.to_le_bytes());
                b[8..10].copy_from_slice(&(p.y as u16).to_le_bytes());
                b[10..].copy_from_slice(&t.to_le_bytes());
            }
            let sum=checksum(&r[..328]);
            r[328..].copy_from_slice(&sum);
            batch.extend(r);
        }
        self.durable_record(&batch)?;
        self.garden.saved();
        Ok(())
    }
    fn durable_record(&mut self, bytes: &[u8]) -> io::Result<()> {
        if self.poisoned {
            return Err(io::Error::other("Journal write failed; close and recover before saving again"));
        }
        if let Some(f) = &mut self.file {
            let start = std::time::Instant::now();
            let result = f.write_all(bytes).and_then(|_| f.sync_data());
            self.durability.add(start.elapsed());
            if let Err(error) = result {
                self.poisoned = true;
                return Err(error);
            }
        }
        Ok(())
    }
    pub fn durability_report(&self) -> String { self.durability.report("Journal write + sync_data (attempts)") }
    #[cfg(test)]
    pub fn store(&mut self, p: IVec3, c: &crate::storage::Container) -> io::Result<()> {
        if !(1..512).contains(&p.y) { return Err(io::ErrorKind::InvalidInput.into()); }
        self.extended(p, 1, |b| c.encode(b))
    }
    #[cfg(test)]
    pub fn equipment(&mut self, worn: [crate::bag::Stack; 6]) -> io::Result<()> {
        self.extended(IVec3::ZERO, 3, |b| {
            for (slot, (id, n)) in b.as_chunks_mut::<4>().0.iter_mut().zip(worn) {
                slot[..2].copy_from_slice(&id.to_le_bytes());
                slot[2..].copy_from_slice(&n.to_le_bytes());
            }
        })?;
        self.worn = Some(worn);
        Ok(())
    }
    // Publish the new inventory/equipment snapshot only after the same record
    // as the block/container change crosses the durability barrier.
    pub fn transaction(&mut self, state: [u8; 168], worn: [crate::bag::Stack; 6], mutation: Mutation<'_>) -> io::Result<()> {
        if self.file.is_some() && self.state.is_none() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let (pos, kind) = match &mutation {
            Mutation::Player => (IVec3::ZERO, TX_PLAYER),
            Mutation::Block(p, _) => (*p, TX_BLOCK),
            Mutation::Container(p, _) => (*p, TX_CONTAINER),
        };
        if kind != TX_PLAYER && !(1..512).contains(&pos.y) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut r = [0; TX_SIZE];
        r[..4].copy_from_slice(&pos.x.to_le_bytes());
        r[4..8].copy_from_slice(&pos.z.to_le_bytes());
        r[8..10].copy_from_slice(&(pos.y as u16 | 0x8000).to_le_bytes());
        r[10] = 4;
        r[12..180].copy_from_slice(&state);
        encode_worn(&mut r[300..324], worn);
        match &mutation {
            Mutation::Player => (),
            Mutation::Block(_, word) => r[324..326].copy_from_slice(&word.to_le_bytes()),
            Mutation::Container(_, container) => container.encode(&mut r[180..300]),
        }
        r[326] = kind;
        let sum = checksum(&r[..328]);
        r[328..].copy_from_slice(&sum);
        self.durable_record(&r)?;
        self.state = Some(state);
        self.worn = Some(worn);
        if let Mutation::Block(p, word) = mutation {
            self.insert(p, word);
            self.containers.remove(&p);
        }
        Ok(())
    }
    #[cfg(test)]
    pub fn checkpoint(&mut self, t: &crate::travel::Travel) -> io::Result<()> {
        let state = self.state.ok_or(io::ErrorKind::InvalidInput)?;
        self.checkpoint_state(state, t)
    }
    pub fn checkpoint_state(&mut self, state: [u8; 168], t: &crate::travel::Travel) -> io::Result<()> {
        if self.file.is_some() && self.state.is_none() { return Err(io::ErrorKind::InvalidInput.into()); }
        self.extended_state(IVec3::ZERO, 2, state, |b| t.encode(b))?;
        self.state = Some(state);
        self.travel = Some(*t);
        Ok(())
    }
    #[cfg(test)]
    fn extended(&mut self, p: IVec3, tag: u8, write: impl FnOnce(&mut [u8])) -> io::Result<()> {
        let state = self.state.ok_or(io::ErrorKind::InvalidInput)?;
        self.extended_state(p, tag, state, write)
    }
    fn extended_state(&mut self, p: IVec3, tag: u8, state: [u8; 168], write: impl FnOnce(&mut [u8])) -> io::Result<()> {
        let mut r = [0; 304];
        r[..4].copy_from_slice(&p.x.to_le_bytes());
        r[4..8].copy_from_slice(&p.z.to_le_bytes());
        r[8..10].copy_from_slice(&(p.y as u16 | 0x8000).to_le_bytes());
        r[10] = tag;
        r[12..180].copy_from_slice(&state);
        write(&mut r[180..300]);
        let sum = checksum(&r[..300]);
        r[300..].copy_from_slice(&sum);
        self.durable_record(&r)
    }
    fn insert(&mut self, p: IVec3, id: u16) {
        self.garden.changed(p,id);
        self.edits.entry(key(p)).or_default().insert(index(p), id);
    }
    pub fn append(&mut self, p: IVec3, id: u16) -> io::Result<()> {
        let snapshot_only = self.state.is_some() && p == IVec3::ZERO && id == 0;
        if !snapshot_only && !(1..512).contains(&p.y) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut bytes = [0; 184];
        let r = if let Some(snapshot) = self.state {
            bytes[12..180].copy_from_slice(&snapshot);
            &mut bytes[..]
        } else {
            &mut bytes[..16]
        };
        let n = r.len() - 4;
        r[..4].copy_from_slice(&p.x.to_le_bytes());
        r[4..8].copy_from_slice(&p.z.to_le_bytes());
        r[8..10].copy_from_slice(&(p.y as u16).to_le_bytes());
        r[10..12].copy_from_slice(&(if id == 0 { 0 } else { id ^ 0x8000 }).to_le_bytes());
        let sum = checksum(&r[..n]);
        r[n..].copy_from_slice(&sum);
        self.durable_record(r)?;
        if p.y != 0 {
            self.insert(p, id);
        }
        Ok(())
    }
}
fn encode_worn(out: &mut [u8], worn: [crate::bag::Stack; 6]) {
    for (slot, (id, n)) in out.as_chunks_mut::<4>().0.iter_mut().zip(worn) {
        slot[..2].copy_from_slice(&id.to_le_bytes());
        slot[2..].copy_from_slice(&n.to_le_bytes());
    }
}
fn decode_worn(bytes: &[u8]) -> [crate::bag::Stack; 6] {
    std::array::from_fn(|i| {
        let b = &bytes[4*i..4*i+4];
        (u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]]))
    })
}
// read_exact does not expose the count at EOF. Count only a genuine short
// tail, and propagate all other IO errors instead of truncating valid data.
fn read_prefix(reader: &mut impl Read, mut out: &mut [u8]) -> io::Result<usize> {
    let mut count = 0;
    while !out.is_empty() {
        match reader.read(out) {
            Ok(0) => break,
            Ok(n) => { count += n; out = &mut out[n..]; }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(count)
}
pub(crate) fn checksum(data: &[u8]) -> [u8; 4] {
    data.iter()
        .fold(2166136261u32, |a, b| {
            (a ^ u32::from(*b)).wrapping_mul(16777619)
        })
        .to_le_bytes()
}
#[cfg(test)]
use crate::world_id::HEADER;

#[test]
fn worlds_keep_their_version_and_refusals_change_nothing() {
    let path = std::env::temp_dir().join(format!("hp-world-id-{}-{}.hps", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let open = || Journal::load(&path, 21, Some([0; 168]));
    let mut j = open().unwrap();
    j.append(IVec3::ONE, 80).unwrap();
    drop(j);
    let new = std::fs::read(&path).unwrap();
    assert_eq!(new[..HEADER], crate::world_id::encode(21, true));
    // A CP47 world opens, keeps its header and accepts further records.
    let old = [&b"HPS1"[..], &21i32.to_le_bytes(), &new[HEADER..]].concat();
    std::fs::write(&path, &old).unwrap();
    let mut j = open().unwrap();
    assert_eq!(j.edits[&Key::ZERO][&index(IVec3::ONE)], 80);
    j.append(IVec3::ONE, 0).unwrap();
    drop(j);
    assert!(std::fs::read(&path).unwrap().starts_with(&old));
    assert_eq!(open().unwrap().edits[&Key::ZERO][&index(IVec3::ONE)], 0);
    // Creation interrupted at any byte of the header is completed.
    for n in 0..HEADER {
        std::fs::write(&path, &new[..n]).unwrap();
        drop(open().unwrap());
        assert_eq!(std::fs::read(&path).unwrap(), new[..HEADER]);
    }
    // A world from another terrain version is refused, even with a torn tail.
    let mut other = new.clone();
    other[8] ^= 2;
    let sum = checksum(&other[..28]);
    other[28..32].copy_from_slice(&sum);
    other.extend([1, 2, 3]);
    std::fs::write(&path, &other).unwrap();
    assert_eq!(open().err().unwrap().kind(), io::ErrorKind::Unsupported);
    assert_eq!(std::fs::read(&path).unwrap(), other);
    std::fs::remove_file(path).unwrap();
}
#[test]
fn recover() {
    let path = std::env::temp_dir().join(format!(
        "hollowpeak-{}-{}.hpe",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let p = IVec3::new(-1, 120, -65);
    let mut j = Journal::open(&path, 5).unwrap();
    j.append(p, 0x8050).unwrap();
    drop(j);
    let mut j = Journal::open(&path, 5).unwrap();
    assert_eq!(j.edits[&key(p)][&index(p)], 0x8050);
    j.append(p, 0).unwrap();
    assert!(Journal::open(&path, 5).is_err());
    drop(j);
    OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(&[1, 2, 3])
        .unwrap();
    assert!(Journal::open(&path, 6).is_err());
    let mut j = Journal::open(&path, 5).unwrap();
    assert_eq!(j.edits[&key(p)][&index(p)], 0);
    j.append(p, 0x0350).unwrap();
    drop(j);
    assert_eq!(
        Journal::open(&path, 5).unwrap().edits[&key(p)][&index(p)],
        0x0350
    );
    std::fs::remove_file(path).unwrap();
}
#[test]
fn survival_replay() {
    let p = std::env::temp_dir().join(format!(
        "hp-{}-{}.hps",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut j = Journal::load(&p, 1, Some([0; 168])).unwrap();
    j.state = Some([4; 168]);
    j.append(IVec3::ONE, 0x3050).unwrap();
    let pos = IVec3::new(-17, 511, 3);
    let mut c = crate::storage::Container::default();
    c.slots[22] = (1024, 81);
    j.store(pos, &c).unwrap();
    let t = crate::travel::Travel {
        eye: pos.as_vec3(),
        slot: 8,
        ..Default::default()
    };
    j.checkpoint(&t).unwrap();
    j.equipment([(40000, 168); 6]).unwrap();
    j.append(IVec3::ZERO, 0).unwrap();
    j.store(pos, &Default::default()).unwrap();
    let f = j.file.as_ref().unwrap();
    f.set_len(f.metadata().unwrap().len() - 1).unwrap();
    drop(j);
    let j = Journal::load(&p, 1, Some([0; 168])).unwrap();
    assert_eq!(j.containers[&pos], c);
    assert_eq!(j.travel, Some(t));
    assert_eq!(j.worn, Some([(40000, 168); 6]));
    assert_eq!(j.state, Some([4; 168]));
    assert_eq!(j.edits[&Key::ZERO][&index(IVec3::ONE)], 0x3050);
    drop(j);
    std::fs::remove_file(p).unwrap();
}

#[test]
fn journal_replay_is_bounded_and_corruption_is_not_repaired() {
    let path = std::env::temp_dir().join(format!("hp-cp04-{}-{}.hpe", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let pos = IVec3::new(-1, 100, 3);
    let mut log = Journal::open(&path, 8).unwrap();
    log.append(pos, 80).unwrap();
    assert!(log.append(IVec3::ZERO, 0).is_err());
    assert!(log.append(IVec3::new(0, 512, 0), 80).is_err());
    assert!(log.checkpoint(&Default::default()).is_err());
    log.poisoned = true;
    assert!(log.append(pos, 81).is_err());
    drop(log);
    let valid = std::fs::read(&path).unwrap();
    let record = &valid[HEADER..];
    // Replay many historical overwrites but retain a single live edit.
    let mut history = valid[..HEADER].to_vec();
    for _ in 0..4096 { history.extend_from_slice(record); }
    std::fs::write(&path, &history).unwrap();
    let log = Journal::open(&path, 8).unwrap();
    assert_eq!(log.edits[&key(pos)].len(), 1);
    assert_eq!(log.edits[&key(pos)][&index(pos)], 80);
    drop(log);
    // Every possible short final creative record is repaired.
    for n in 1..16 {
        let mut tail = valid.clone();
        tail.extend_from_slice(&record[..n]);
        std::fs::write(&path, tail).unwrap();
        drop(Journal::open(&path, 8).unwrap());
        assert_eq!(std::fs::read(&path).unwrap(), valid);
    }
    let mut bad = valid.clone();
    bad[HEADER + 4] ^= 1;
    std::fs::write(&path, &bad).unwrap();
    assert!(Journal::open(&path, 8).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bad);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn journal_short_extended_records_recover() {
    let path = std::env::temp_dir().join(format!("hp-cp04-survival-{}-{}.hps", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let mut j = Journal::load(&path, 2, Some([0; 168])).unwrap();
    j.append(IVec3::ZERO, 0).unwrap();
    j.equipment([(0, 0); 6]).unwrap();
    drop(j);
    let all = std::fs::read(&path).unwrap();
    let end = HEADER + 184;
    for n in [1, 9, 10, 183, 184, 185, 303] {
        std::fs::write(&path, &all[..end+n]).unwrap();
        let recovered = Journal::load(&path, 2, Some([0; 168])).unwrap();
        assert!(recovered.worn.is_none());
        drop(recovered);
        assert_eq!(std::fs::read(&path).unwrap(), all[..end]);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn survival_transactions_recover_without_split_inventory() {
    let path = std::env::temp_dir().join(format!("hp-cp06-{}-{}.hps", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let p = IVec3::new(-19, 81, 33);
    let before = [1; 168];
    let after = [2; 168];
    let worn = [(40000, 30); 6];
    let mut c = crate::storage::Container::default();
    c.slots[3] = (80, 4);
    let mut j = Journal::load(&path, 12, Some([0;168])).unwrap();
    j.state = Some(before);
    j.append(p, 110).unwrap(); // legacy block record
    j.transaction(before, [(0,0);6], Mutation::Container(p, &c)).unwrap();
    // Windows exclusive byte-range locks also exclude a second file handle
    // in this process. Close before inspecting disk bytes; keep the actual
    // lock/durability semantics, and explicitly validate replay before continuing.
    drop(j);
    let prefix = std::fs::read(&path).unwrap();
    let mut j = Journal::load(&path, 12, Some([0;168])).unwrap();
    assert_eq!(j.state, Some(before));
    assert_eq!(j.containers[&p], c);
    j.transaction(after, worn, Mutation::Block(p, 0)).unwrap();
    assert_eq!(j.state, Some(after));
    assert_eq!(j.worn, Some(worn));
    assert_eq!(j.edits[&key(p)][&index(p)], 0);
    drop(j);
    let all = std::fs::read(&path).unwrap();
    assert_eq!(all.len() - prefix.len(), TX_SIZE);
    // Every possible short record must preserve the prior complete state.
    for n in 1..TX_SIZE {
        std::fs::write(&path, &all[..prefix.len()+n]).unwrap();
        let recovered = Journal::load(&path, 12, Some([0;168])).unwrap();
        assert_eq!(recovered.state, Some(before));
        assert_eq!(recovered.worn, Some([(0,0);6]));
        assert_eq!(recovered.containers[&p], c);
        assert_eq!(recovered.edits[&key(p)][&index(p)], 110);
        drop(recovered);
        assert_eq!(std::fs::read(&path).unwrap(), prefix);
    }
    std::fs::write(&path, &all).unwrap();
    let mut j = Journal::load(&path, 12, Some([0;168])).unwrap();
    assert_eq!(j.state, Some(after));
    assert_eq!(j.worn, Some(worn));
    assert!(!j.containers.contains_key(&p));
    assert_eq!(j.edits[&key(p)][&index(p)], 0);
    j.poisoned = true;
    assert!(j.transaction(before, [(0,0);6], Mutation::Block(p, 110)).is_err());
    assert_eq!(j.state, Some(after));
    assert_eq!(j.edits[&key(p)][&index(p)], 0);
    drop(j);
    let mut corrupt = all;
    corrupt[prefix.len()+300] ^= 1;
    std::fs::write(&path, &corrupt).unwrap();
    assert!(Journal::load(&path, 12, Some([0;168])).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), corrupt);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn travel_snapshot_publishes_only_after_durability() {
    let path = std::env::temp_dir().join(format!("hp-cp08-{}-{}.hps", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let mut j = Journal::load(&path, 8, Some([0;168])).unwrap();
    let first = crate::travel::Travel { day: 2, ..Default::default() };
    let second = crate::travel::Travel { day: 3, ..first };
    j.checkpoint_state([1;168], &first).unwrap();
    assert_eq!(j.state, Some([1;168]));
    assert_eq!(j.travel, Some(first));
    drop(j);
    let bytes = std::fs::read(&path).unwrap();
    let mut j = Journal::load(&path, 8, Some([0;168])).unwrap();
    j.poisoned = true;
    assert!(j.checkpoint_state([2;168], &second).is_err());
    assert_eq!(j.state, Some([1;168]));
    assert_eq!(j.travel, Some(first));
    drop(j);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let j = Journal::load(&path, 8, Some([0;168])).unwrap();
    assert_eq!(j.state, Some([1;168]));
    assert_eq!(j.travel, Some(first));
    drop(j);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn atomic_batch_recovery_in_both_save_modes() {
    let path = std::env::temp_dir().join(format!("hp-cp11-{}-{}.save", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let p = IVec3::new(-1,120,-65);
    let q = p+IVec3::Y;
    // The general batch supports different chunks too, not just one door.
    let other = p+IVec3::X;
    let edits = [(p,77),(q,77|0x0800),(other,80)];
    for survival in [false,true] {
        let before=survival.then_some([1;168]);
        let after=survival.then_some(([2;168],[(0,0);6]));
        let mut j=Journal::load(&path,31,before).unwrap();
        j.append(p,80).unwrap();
        if let Some(state)=before { j.transaction(state,[(0,0);6],Mutation::Player).unwrap(); }
        drop(j);
        let prefix=std::fs::read(&path).unwrap();
        let mut j=Journal::load(&path,31,before).unwrap();
        j.batch(&edits,after).unwrap();
        drop(j);
        let all=std::fs::read(&path).unwrap();
        assert_eq!(all.len()-prefix.len(),TX_SIZE);
        for n in 1..TX_SIZE {
            std::fs::write(&path,&all[..prefix.len()+n]).unwrap();
            let j=Journal::load(&path,31,before).unwrap();
            assert_eq!(j.state,before);
            assert_eq!(j.edits[&key(p)][&index(p)],80);
            assert!(!j.edits[&key(p)].contains_key(&index(q)));
            assert!(!j.edits.contains_key(&key(other)));
            drop(j);
            assert_eq!(std::fs::read(&path).unwrap(),prefix);
        }
        std::fs::write(&path,&all).unwrap();
        let mut j=Journal::load(&path,31,before).unwrap();
        assert_eq!(j.state,after.map(|(s,_)|s));
        for (p,word) in edits { assert_eq!(j.edits[&key(p)][&index(p)],word); }
        assert!(j.batch(&[(p,0),(p,77)],after).is_err());
        j.poisoned=true;
        assert!(j.batch(&[(p,0),(q,0)],after).is_err());
        assert_eq!(j.edits[&key(p)][&index(p)],77);
        drop(j);
        assert_eq!(std::fs::read(&path).unwrap(),all);
        // A complete record with valid checksum but invalid duplicate cell
        // must fail without modifying any historical bytes.
        let mut corrupt=all;
        let r=&mut corrupt[prefix.len()..];
        let first: [u8;12]=r[180..192].try_into().unwrap();
        r[192..204].copy_from_slice(&first);
        let sum=checksum(&r[..328]);r[328..].copy_from_slice(&sum);
        std::fs::write(&path,&corrupt).unwrap();
        assert!(Journal::load(&path,31,before).is_err());
        assert_eq!(std::fs::read(&path).unwrap(),corrupt);
        std::fs::remove_file(&path).unwrap();
    }
}

#[test]
fn tree_recovery_and_corruption() {
    let path = std::env::temp_dir().join(format!("hp-tree-{}.save",std::process::id()));
    for (survival,block) in [(false,0),(true,0),(false,30),(true,30)] {
        let edits: Vec<_> = (-60..=60).map(|x|(IVec3::new(x,314,-33),block)).collect();
        let before=survival.then_some([1;168]);
        let after=survival.then_some(([2;168],[(4096,1);6]));
        let mut j=Journal::load(&path,31,before).unwrap();
        j.batch(&edits,after).unwrap();
        drop(j);
        let all=std::fs::read(&path).unwrap();
        for n in [1,15,16,17,183,184,207,all.len()-1-HEADER].map(|n|n+HEADER) {
            std::fs::write(&path,&all[..n]).unwrap();
            let j=Journal::load(&path,31,before).unwrap();
            assert!(j.edits.is_empty());
            assert_eq!(j.state,before);
            assert_eq!(std::fs::metadata(&path).unwrap().len(),HEADER as u64);
        }
        for at in [0,4,13,217,all.len()-1-HEADER].map(|n|n+HEADER) {
            let mut damaged=all.clone();
            damaged[at]^=1;
            std::fs::write(&path,&damaged).unwrap();
            assert!(Journal::load(&path,31,before).is_err());
            assert_eq!(std::fs::read(&path).unwrap(),damaged);
        }
        std::fs::write(&path,&all).unwrap();
        let j=Journal::load(&path,31,before).unwrap();
        for &(p,_) in &edits {assert_eq!(j.edits[&key(p)][&index(p)],block);}
        assert_eq!(j.state,after.map(|s|s.0));
        assert_eq!(j.worn,after.map(|s|s.1));
        drop(j);
        std::fs::remove_file(&path).unwrap();
    }
}
