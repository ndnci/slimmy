//! In-memory file tree built by replaying the metadata log. It defines what each log operation
//! means; the SQLite index implements the same semantics and is tested against it. It is also
//! everything the rescue tool needs to extract a store without the index.

use crate::format::{Bytes, Hash, Kind, Op, ROOT_INO, hash_from_hex};
use slimmy_core::{Error, Result};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: Kind,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub rdev: u32,
    pub size: u64,
    pub nlink: u32,
    pub atime: i64,
    pub mtime: i64,
    pub ctime: i64,
    pub target: Option<Vec<u8>>,
    pub blocks: BTreeMap<u64, Hash>,
    pub xattrs: BTreeMap<Vec<u8>, Vec<u8>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemTree {
    pub block_size: u64,
    pub nodes: HashMap<u64, Node>,
    pub dirs: HashMap<u64, BTreeMap<Vec<u8>, u64>>,
}

fn missing(what: &str, id: u64) -> Error {
    Error::Integrity(format!("log refers to unknown {what} {id}"))
}

impl MemTree {
    pub fn new(block_size: u64) -> MemTree {
        MemTree { block_size, ..Default::default() }
    }

    fn node(&mut self, ino: u64) -> Result<&mut Node> {
        self.nodes.get_mut(&ino).ok_or_else(|| missing("inode", ino))
    }

    fn dir(&mut self, ino: u64) -> Result<&mut BTreeMap<Vec<u8>, u64>> {
        self.dirs.get_mut(&ino).ok_or_else(|| missing("directory", ino))
    }

    fn unref(&mut self, ino: u64) {
        if let Some(node) = self.nodes.get_mut(&ino) {
            node.nlink = node.nlink.saturating_sub(1);
        }
    }

    pub fn apply(&mut self, op: &Op) -> Result<()> {
        match op {
            Op::Cp {} | Op::Sp { .. } => {}
            Op::Mk { ino, kind, mode, uid, gid, rdev, t, target } => {
                if self.nodes.contains_key(ino) {
                    return Err(Error::Integrity(format!("inode {ino} created twice")));
                }
                let target = target.as_ref().map(|b| b.0.clone());
                let size = target.as_ref().map(|t| t.len() as u64).unwrap_or(0);
                let node = Node {
                    kind: *kind,
                    mode: *mode,
                    uid: *uid,
                    gid: *gid,
                    rdev: *rdev,
                    size,
                    nlink: 0,
                    atime: *t,
                    mtime: *t,
                    ctime: *t,
                    target,
                    blocks: BTreeMap::new(),
                    xattrs: BTreeMap::new(),
                };
                self.nodes.insert(*ino, node);
                if *kind == Kind::Dir {
                    self.dirs.insert(*ino, BTreeMap::new());
                }
            }
            Op::Ln { p, n, ino } => {
                let node = self.node(*ino)?;
                node.nlink = if node.kind == Kind::Dir { 1 } else { node.nlink + 1 };
                if self.dir(*p)?.insert(n.0.clone(), *ino).is_some() {
                    return Err(Error::Integrity("name linked twice".into()));
                }
            }
            Op::Ul { p, n } => {
                let ino = self.dir(*p)?.remove(&n.0).ok_or_else(|| Error::Integrity("unlink of a missing name".into()))?;
                self.unref(ino);
            }
            Op::Rm { ino } => {
                self.nodes.remove(ino).ok_or_else(|| missing("inode", *ino))?;
                self.dirs.remove(ino);
            }
            Op::Mv { p, n, np, nn } => {
                let ino = self.dir(*p)?.remove(&n.0).ok_or_else(|| Error::Integrity("rename of a missing name".into()))?;
                if let Some(replaced) = self.dir(*np)?.insert(nn.0.clone(), ino) {
                    self.unref(replaced);
                }
            }
            Op::Xc { p, n, np, nn } => {
                let a = *self.dir(*p)?.get(&n.0).ok_or_else(|| Error::Integrity("exchange of a missing name".into()))?;
                let b = *self.dir(*np)?.get(&nn.0).ok_or_else(|| Error::Integrity("exchange of a missing name".into()))?;
                self.dir(*p)?.insert(n.0.clone(), b);
                self.dir(*np)?.insert(nn.0.clone(), a);
            }
            Op::Sa { ino, mode, uid, gid, size, at, mt, ct } => {
                let block_size = self.block_size;
                let node = self.node(*ino)?;
                if let Some(v) = mode {
                    node.mode = *v;
                }
                if let Some(v) = uid {
                    node.uid = *v;
                }
                if let Some(v) = gid {
                    node.gid = *v;
                }
                if let Some(v) = at {
                    node.atime = *v;
                }
                if let Some(v) = mt {
                    node.mtime = *v;
                }
                if let Some(v) = ct {
                    node.ctime = *v;
                }
                if let Some(v) = size {
                    if *v < node.size {
                        let keep = v.div_ceil(block_size.max(1));
                        node.blocks.split_off(&keep);
                    }
                    node.size = *v;
                }
            }
            Op::Xs { ino, k, v } => {
                self.node(*ino)?.xattrs.insert(k.0.clone(), v.0.clone());
            }
            Op::Xr { ino, k } => {
                self.node(*ino)?.xattrs.remove(&k.0);
            }
            Op::Ex { ino, size, mt, b } => {
                let block_size = self.block_size;
                let node = self.node(*ino)?;
                for (index, hash) in b {
                    if hash.is_empty() {
                        node.blocks.remove(index);
                    } else {
                        let hash = hash_from_hex(hash).ok_or_else(|| Error::Integrity("invalid block hash in log".into()))?;
                        node.blocks.insert(*index, hash);
                    }
                }
                if *size < node.size {
                    let keep = size.div_ceil(block_size.max(1));
                    node.blocks.split_off(&keep);
                }
                node.size = *size;
                node.mtime = *mt;
                node.ctime = *mt;
            }
        }
        Ok(())
    }

    /// Operations that recreate this tree from nothing (the body of a checkpoint).
    pub fn dump(&self, emit: &mut dyn FnMut(&Op) -> Result<()>) -> Result<()> {
        let mut inos: Vec<&u64> = self.nodes.keys().collect();
        inos.sort_unstable();
        for ino in &inos {
            for op in node_ops(**ino, &self.nodes[*ino]) {
                emit(&op)?;
            }
        }
        for ino in inos {
            if let Some(entries) = self.dirs.get(ino) {
                for (name, child) in entries {
                    emit(&Op::Ln { p: *ino, n: Bytes(name.clone()), ino: *child })?;
                }
            }
        }
        Ok(())
    }

    /// Every path of the tree, depth first, with its inode.
    pub fn walk(&self) -> Vec<(Vec<Vec<u8>>, u64)> {
        let mut out = Vec::new();
        let mut stack = vec![(Vec::new(), ROOT_INO)];
        while let Some((path, ino)) = stack.pop() {
            if let Some(entries) = self.dirs.get(&ino) {
                for (name, child) in entries.iter().rev() {
                    let mut child_path: Vec<Vec<u8>> = path.clone();
                    child_path.push(name.clone());
                    stack.push((child_path, *child));
                }
            }
            out.push((path, ino));
        }
        out
    }
}

/// The operations describing one inode, excluding its names.
pub fn node_ops(ino: u64, node: &Node) -> Vec<Op> {
    let mut ops = vec![Op::Mk {
        ino,
        kind: node.kind,
        mode: node.mode,
        uid: node.uid,
        gid: node.gid,
        rdev: node.rdev,
        t: node.mtime,
        target: node.target.clone().map(Bytes),
    }];
    if node.kind == Kind::File && (node.size > 0 || !node.blocks.is_empty()) {
        let blocks: Vec<(u64, String)> = node.blocks.iter().map(|(i, h)| (*i, crate::format::hex(h))).collect();
        for part in blocks.chunks(4096) {
            ops.push(Op::Ex { ino, size: node.size, mt: node.mtime, b: part.to_vec() });
        }
        if blocks.is_empty() {
            ops.push(Op::Ex { ino, size: node.size, mt: node.mtime, b: Vec::new() });
        }
    }
    if node.atime != node.mtime || node.ctime != node.mtime {
        ops.push(Op::Sa { ino, mode: None, uid: None, gid: None, size: None, at: Some(node.atime), mt: None, ct: Some(node.ctime) });
    }
    for (k, v) in &node.xattrs {
        ops.push(Op::Xs { ino, k: Bytes(k.clone()), v: Bytes(v.clone()) });
    }
    ops
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::hex;

    fn mk(ino: u64, kind: Kind) -> Op {
        Op::Mk { ino, kind, mode: 0o644, uid: 1, gid: 1, rdev: 0, t: 10, target: None }
    }

    fn ln(p: u64, n: &str, ino: u64) -> Op {
        Op::Ln { p, n: Bytes(n.as_bytes().to_vec()), ino }
    }

    fn sample() -> MemTree {
        let mut tree = MemTree::new(4096);
        let ops = vec![
            mk(1, Kind::Dir),
            mk(2, Kind::Dir),
            ln(1, "src", 2),
            mk(3, Kind::File),
            ln(2, "a.rs", 3),
            ln(1, "hard", 3),
            Op::Ex { ino: 3, size: 10_000, mt: 20, b: vec![(0, hex(&[1; 32])), (1, hex(&[2; 32])), (2, hex(&[3; 32]))] },
            Op::Xs { ino: 3, k: Bytes(b"user.k".to_vec()), v: Bytes(vec![0, 255]) },
        ];
        for op in &ops {
            tree.apply(op).unwrap();
        }
        tree
    }

    #[test]
    fn links_truncation_and_rename_follow_posix() {
        let mut tree = sample();
        assert_eq!(tree.nodes[&3].nlink, 2);
        tree.apply(&Op::Sa { ino: 3, mode: None, uid: None, gid: None, size: Some(4097), at: None, mt: None, ct: None }).unwrap();
        assert_eq!(tree.nodes[&3].blocks.keys().copied().collect::<Vec<_>>(), vec![0, 1], "the block holding the last byte stays");
        tree.apply(&mk(4, Kind::File)).unwrap();
        tree.apply(&ln(1, "new", 4)).unwrap();
        tree.apply(&Op::Mv { p: 1, n: Bytes(b"new".to_vec()), np: 2, nn: Bytes(b"a.rs".to_vec()) }).unwrap();
        assert_eq!(tree.dirs[&2][&b"a.rs".to_vec()], 4);
        assert_eq!(tree.nodes[&3].nlink, 1, "the replaced file lost one name");
        tree.apply(&Op::Ul { p: 1, n: Bytes(b"hard".to_vec()) }).unwrap();
        assert_eq!(tree.nodes[&3].nlink, 0);
        tree.apply(&Op::Rm { ino: 3 }).unwrap();
        assert!(!tree.nodes.contains_key(&3));
    }

    #[test]
    fn inconsistent_operations_are_errors() {
        let mut tree = sample();
        assert!(tree.apply(&ln(99, "x", 3)).is_err());
        assert!(tree.apply(&ln(1, "x", 99)).is_err());
        assert!(tree.apply(&mk(3, Kind::File)).is_err());
        assert!(tree.apply(&Op::Ul { p: 1, n: Bytes(b"nope".to_vec()) }).is_err());
        assert!(tree.apply(&Op::Ex { ino: 3, size: 1, mt: 1, b: vec![(0, "zz".into())] }).is_err());
    }

    #[test]
    fn dump_recreates_the_same_tree() {
        let tree = sample();
        let mut copy = MemTree::new(4096);
        tree.dump(&mut |op| copy.apply(op)).unwrap();
        assert_eq!(copy, tree);
        let paths: Vec<String> =
            tree.walk().iter().map(|(p, _)| p.iter().map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("/")).collect();
        assert_eq!(paths, vec!["", "hard", "src", "src/a.rs"]);
    }
}
