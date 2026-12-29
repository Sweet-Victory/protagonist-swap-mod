//! Runtime view of independently validated VVPK files. Only metadata is combined.
//! The audio stays in its original mapping and all work to merge indexes happens at startup.

use super::pack::{Line, Pack, Probe, Range};
use super::splice;

pub(crate) const CUSTOM: u8 = 1;
pub(crate) const VICKI: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Lucia,
    Jason,
    Vicki,
}

impl Role {
    fn mask(self) -> u8 {
        if self == Self::Vicki { VICKI } else { CUSTOM }
    }
}

struct Source {
    role: Role,
    blob: &'static [u8],
}

pub struct Tracks {
    pub lines: Vec<Line>,
    pub ranges: Vec<Range>,
    pub probes: Vec<Probe>,
    probe_lens: [u64; 20],
    last_end: u64,
    pub available: u8,
    first: Source,
    // Global line numbers for the second file start here, regardless of archive order.
    second: Option<(u32, Source)>,
}

impl Tracks {
    pub fn single(role: Role, p: Pack) -> Self {
        Self {
            lines: p.lines,
            ranges: p.ranges,
            probes: p.probes,
            probe_lens: p.probe_lens,
            last_end: p.last_end,
            available: role.mask(),
            first: Source { role, blob: p.blob },
            second: None,
        }
    }

    /// The female slot is either a custom pack or Vicki. The male slot is always custom.
    pub fn join(female: Option<(Role, Pack)>, male: Option<Pack>) -> Result<Option<Self>, String> {
        let Some((role, p)) = female else {
            return Ok(male.map(|p| Self::single(Role::Jason, p)));
        };
        let mut tracks = Self::single(role, p);
        let Some(mut q) = male else { return Ok(Some(tracks)) };
        if tracks.lines.len() + q.lines.len() > u32::MAX as usize || tracks.ranges.len() + q.ranges.len() > u32::MAX as usize {
            return Err("combined index exceeds 32 bits".into());
        }
        let base = tracks.lines.len() as u32;
        tracks.second = Some((base, Source { role: Role::Jason, blob: q.blob }));
        tracks.available |= CUSTOM;
        tracks.lines.append(&mut q.lines);
        for r in &mut q.ranges {
            r.line += base;
        }
        tracks.ranges.append(&mut q.ranges);
        tracks.ranges.sort_unstable_by_key(|r| r.abs);
        if let Some(pair) = tracks.ranges.windows(2).find(|w| w[0].end() > w[1].abs) {
            return Err(format!("overlapping speaker packs at 0x{:x}, both disabled", pair[1].abs));
        }
        tracks.last_end = tracks.last_end.max(q.last_end);
        for probe in &mut q.probes {
            probe.line += base;
        }
        tracks.probes.append(&mut q.probes);
        tracks.probes.sort_unstable_by_key(|p| (p.hash, p.kind, p.line));
        for (a, b) in tracks.probe_lens.iter_mut().zip(q.probe_lens) {
            *a |= b;
        }
        Ok(Some(tracks))
    }

    fn source(&self, line: u32) -> &Source {
        match &self.second {
            Some((start, s)) if line >= *start => s,
            _ => &self.first,
        }
    }

    pub fn role(&self, line: u32) -> Role {
        self.source(line).role
    }

    #[inline]
    pub fn blob(&self, line: u32, mask: u8) -> Option<&'static [u8]> {
        let s = self.source(line);
        (mask & s.role.mask() != 0).then_some(s.blob)
    }

    #[inline]
    pub fn first_overlap(&self, o: u64, n: u64, mask: u8) -> Option<usize> {
        let first = splice::first_overlap(&self.ranges, self.last_end, o, n)?;
        let end = o.saturating_add(n);
        (first..self.ranges.len())
            .take_while(|&i| self.ranges[i].abs < end)
            .find(|&i| self.blob(self.ranges[i].line, mask).is_some())
    }

    pub fn probe_len_known(&self, len: usize) -> bool {
        len <= 1275 && self.probe_lens[len / 64] & (1 << (len % 64)) != 0
    }

    pub fn probes_for(&self, hash: u64) -> &[Probe] {
        let a = self.probes.partition_point(|p| p.hash < hash);
        let b = a + self.probes[a..].partition_point(|p| p.hash == hash);
        &self.probes[a..b]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::{crc::crc32, pack::build::{leak, pack, RangeIn}};
    use std::{fs, path::Path};

    fn sample(at: u64, replacement: u8, id: u32) -> Vec<u8> {
        let r = RangeIn { abs: at, orig: vec![0; 8], repl: vec![replacement; 8], line_id: id };
        pack(64, &[(0, 4, crc32(&[0; 4]))], &[r], &[(id as u64, 0, id as u16, 1)])
    }

    fn parsed(at: u64, replacement: u8, id: u32) -> Pack {
        Pack::parse(leak(sample(at, replacement, id))).unwrap()
    }

    fn read(p: &Tracks, o: u64, n: usize, mask: u8, state: u8) -> (Vec<u8>, Vec<u32>) {
        let mut b = vec![0; n];
        let mut heard = Vec::new();
        if let Some(i) = p.first_overlap(o, n as u64, mask) {
            let cfg = splice::Cfg { verify: true, partial: true };
            splice::apply_with(&p.ranges, |line| p.blob(line, mask), i, o, &mut b, state, cfg, |e| {
                let splice::Event::Splice { range, .. } = e else { panic!("unexpected miss {e:?}") };
                heard.push(p.lines[p.ranges[range].line as usize].line_id);
            });
        }
        (b, heard)
    }

    #[test]
    fn both_custom_in_one_read_or_two_partial_reads() {
        // Jason comes first in the archive and both offsets within their own blobs are zero.
        let p = Tracks::join(Some((Role::Lucia, parsed(16, 11, 40))), Some(parsed(8, 22, 20))).unwrap().unwrap();
        let both = [vec![22; 8], vec![11; 8]].concat();
        for mask in [CUSTOM, CUSTOM | VICKI] {
            assert_eq!(read(&p, 8, 16, mask, splice::ARMED), (both.clone(), vec![20, 40]));
            assert_eq!(read(&p, 13, 6, mask, splice::ARMED), (vec![22, 22, 22, 11, 11, 11], vec![20, 40]));
            assert_eq!(read(&p, 8, 16, mask, splice::DRYRUN), (vec![0; 16], vec![20, 40]));
        }
        assert_eq!(read(&p, 8, 16, 0, splice::ARMED), (vec![0; 16], vec![]));
        for id in [20, 40] {
            assert!(p.probe_len_known(id));
            let hit = p.probes_for(id as u64)[0];
            assert_eq!(p.lines[hit.line as usize].line_id, id as u32);
        }
    }

    #[test]
    fn vicki_toggle_never_turns_off_jason() {
        let p = Tracks::join(Some((Role::Vicki, parsed(8, 3, 10))), Some(parsed(16, 4, 20))).unwrap().unwrap();
        assert_eq!(p.first_overlap(8, 8, CUSTOM), None);
        assert_eq!(read(&p, 8, 16, CUSTOM, splice::ARMED), ([vec![0; 8], vec![4; 8]].concat(), vec![20]));
        assert_eq!(read(&p, 8, 16, CUSTOM | VICKI, splice::ARMED), ([vec![3; 8], vec![4; 8]].concat(), vec![10, 20]));
        // An inactive range also has to be skipped *after* an active range.
        let q = Tracks::join(Some((Role::Vicki, parsed(16, 3, 10))), Some(parsed(8, 4, 20))).unwrap().unwrap();
        assert_eq!(read(&q, 8, 16, CUSTOM, splice::ARMED), ([vec![4; 8], vec![0; 8]].concat(), vec![20]));
    }

    #[test]
    fn overlapping_packs_never_write() {
        for role in [Role::Vicki, Role::Lucia] {
            let error = Tracks::join(Some((role, parsed(8, 1, 10))), Some(parsed(15, 2, 20))).err().unwrap();
            assert!(error.contains("overlapping"));
        }
    }

    fn load(dir: &Path) -> Option<Tracks> {
        let (file, size, _) = crate::voice::open_archive(&dir.join("test.rpf")).unwrap();
        let cfg = crate::voice::ini::Cfg { pack_ram: true, ..Default::default() };
        let dll = dir.join("test.dll");
        crate::voice::load_tracks(
            &cfg, &file, size, &dir.join(crate::voice::FEMALE), &dir.join(crate::voice::MALE),
            &dir.join("vicki-voice.pack"), dll.is_file().then_some(dll.as_path()),
        ).unwrap()
    }

    #[test]
    fn full_selection_and_archive_validation() {
        use crate::voice::{FEMALE, MALE, win::TAIL_MAGIC};
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let temp = std::env::temp_dir().join(format!("vv-roles-{}-{stamp}", std::process::id()));
        fs::create_dir(&temp).unwrap();
        fs::write(temp.join("test.rpf"), [0; 64]).unwrap();
        assert!(load(&temp).is_none());
        fs::write(temp.join(MALE), sample(24, 4, 20)).unwrap();
        assert_eq!(load(&temp).unwrap().role(0), Role::Jason);

        // Simulate an intact upstream release with an embedded pack. Map as data only.
        let mut bundled = vec![0; 64];
        bundled.extend(sample(8, 3, 10));
        bundled.extend(64u64.to_le_bytes());
        bundled.extend(TAIL_MAGIC);
        fs::write(temp.join("test.dll"), &bundled).unwrap();
        let p = load(&temp).unwrap();
        assert_eq!(p.role(0), Role::Vicki);
        assert_eq!(p.role(1), Role::Jason);
        assert_eq!(read(&p, 8, 8, CUSTOM | VICKI, splice::ARMED).0, [3; 8]);

        fs::write(temp.join("vicki-voice.pack"), sample(8, 5, 10)).unwrap();
        assert_eq!(read(&load(&temp).unwrap(), 8, 8, CUSTOM | VICKI, splice::ARMED).0, [5; 8]);
        fs::write(temp.join(FEMALE), sample(8, 7, 10)).unwrap();
        let p = load(&temp).unwrap();
        assert_eq!(p.role(0), Role::Lucia);
        assert_eq!(read(&p, 8, 8, CUSTOM | VICKI, splice::ARMED).0, [7; 8]);

        // Missing lines remain original. Corrupt and wrong-build files never arm.
        let mut bad = sample(8, 7, 10);
        *bad.last_mut().unwrap() ^= 1;
        fs::write(temp.join(FEMALE), bad).unwrap();
        let p = load(&temp).unwrap();
        assert_eq!(p.role(0), Role::Jason);
        assert_eq!(read(&p, 8, 8, CUSTOM | VICKI, splice::ARMED).0, [0; 8]);
        fs::write(temp.join(FEMALE), sample(8, 7, 10)).unwrap();
        let mut archive = [0; 64];
        archive[24] = 33;
        fs::write(temp.join("test.rpf"), archive).unwrap();
        let p = load(&temp).unwrap();
        assert_eq!((p.role(0), p.lines.len()), (Role::Lucia, 1));
        archive[0] = 1;
        fs::write(temp.join("test.rpf"), archive).unwrap();
        assert!(load(&temp).is_none());
        // Embedded test data is mapped for the lifetime of the test process on Windows.
        let _ = fs::remove_dir_all(temp);
    }
}
