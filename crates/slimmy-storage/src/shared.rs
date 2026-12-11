//! One store holding several folders, each in its own top-level directory (a *member*), and
//! the access the transfers need to it.
//!
//! The transfers in [`crate::transfer`] work through [`Tree`]: on a [`Store`] opened by the
//! caller, or on a [`SharedStore`], the store of a running mount process that other folders are
//! being served from. A shared store is locked for one call at a time, never for a whole
//! transfer, so that moving one folder in does not stall the builds running in the others.

use crate::format::{Hash, Kind, ROOT_INO};
use crate::store::{Attr, FsError, FsResult, SetAttr, Store};
use slimmy_core::{Error, Result};
use std::sync::{Arc, Mutex, MutexGuard};

/// The store operations the transfers use.
#[allow(clippy::too_many_arguments)]
pub trait Tree {
    fn block_size(&self) -> u64;
    fn getattr(&self, ino: u64) -> FsResult<Attr>;
    fn lookup(&self, parent: u64, name: &[u8]) -> FsResult<Attr>;
    fn list(&self, ino: u64) -> FsResult<Vec<(Vec<u8>, u64, Kind)>>;
    fn readlink(&self, ino: u64) -> FsResult<Vec<u8>>;
    fn mknod(&mut self, parent: u64, name: &[u8], kind: Kind, mode: u32, uid: u32, gid: u32, rdev: u32, target: Option<&[u8]>) -> FsResult<Attr>;
    fn link(&mut self, ino: u64, parent: u64, name: &[u8]) -> FsResult<Attr>;
    fn unlink(&mut self, parent: u64, name: &[u8]) -> FsResult<()>;
    fn rmdir(&mut self, parent: u64, name: &[u8]) -> FsResult<()>;
    fn setattr(&mut self, ino: u64, set: SetAttr) -> FsResult<Attr>;
    fn setxattr(&mut self, ino: u64, name: &[u8], value: &[u8], create: bool, replace: bool) -> FsResult<()>;
    fn getxattr(&self, ino: u64, name: &[u8]) -> FsResult<Vec<u8>>;
    fn listxattr(&self, ino: u64) -> FsResult<Vec<Vec<u8>>>;
    fn read(&mut self, ino: u64, offset: u64, len: usize) -> FsResult<Vec<u8>>;
    fn write(&mut self, ino: u64, offset: u64, data: &[u8]) -> FsResult<usize>;
    fn flush_inode(&mut self, ino: u64) -> FsResult<()>;
    fn content_hash(&mut self, ino: u64) -> FsResult<Hash>;
    fn sync(&mut self) -> Result<()>;
    /// `root` and everything below it, parents first, with paths relative to `root`.
    fn entries(&self, root: u64) -> Result<Vec<(Vec<Vec<u8>>, Attr)>>;
}

impl Tree for Store {
    fn block_size(&self) -> u64 {
        Store::block_size(self)
    }
    fn getattr(&self, ino: u64) -> FsResult<Attr> {
        Store::getattr(self, ino)
    }
    fn lookup(&self, parent: u64, name: &[u8]) -> FsResult<Attr> {
        Store::lookup(self, parent, name)
    }
    fn list(&self, ino: u64) -> FsResult<Vec<(Vec<u8>, u64, Kind)>> {
        Store::list(self, ino)
    }
    fn readlink(&self, ino: u64) -> FsResult<Vec<u8>> {
        Store::readlink(self, ino)
    }
    fn mknod(&mut self, parent: u64, name: &[u8], kind: Kind, mode: u32, uid: u32, gid: u32, rdev: u32, target: Option<&[u8]>) -> FsResult<Attr> {
        Store::mknod(self, parent, name, kind, mode, uid, gid, rdev, target)
    }
    fn link(&mut self, ino: u64, parent: u64, name: &[u8]) -> FsResult<Attr> {
        Store::link(self, ino, parent, name)
    }
    fn unlink(&mut self, parent: u64, name: &[u8]) -> FsResult<()> {
        Store::unlink(self, parent, name)
    }
    fn rmdir(&mut self, parent: u64, name: &[u8]) -> FsResult<()> {
        Store::rmdir(self, parent, name)
    }
    fn setattr(&mut self, ino: u64, set: SetAttr) -> FsResult<Attr> {
        Store::setattr(self, ino, set)
    }
    fn setxattr(&mut self, ino: u64, name: &[u8], value: &[u8], create: bool, replace: bool) -> FsResult<()> {
        Store::setxattr(self, ino, name, value, create, replace)
    }
    fn getxattr(&self, ino: u64, name: &[u8]) -> FsResult<Vec<u8>> {
        Store::getxattr(self, ino, name)
    }
    fn listxattr(&self, ino: u64) -> FsResult<Vec<Vec<u8>>> {
        Store::listxattr(self, ino)
    }
    fn read(&mut self, ino: u64, offset: u64, len: usize) -> FsResult<Vec<u8>> {
        Store::read(self, ino, offset, len)
    }
    fn write(&mut self, ino: u64, offset: u64, data: &[u8]) -> FsResult<usize> {
        Store::write(self, ino, offset, data)
    }
    fn flush_inode(&mut self, ino: u64) -> FsResult<()> {
        Store::flush_inode(self, ino)
    }
    fn content_hash(&mut self, ino: u64) -> FsResult<Hash> {
        Store::content_hash(self, ino)
    }
    fn sync(&mut self) -> Result<()> {
        Store::sync(self)
    }
    fn entries(&self, root: u64) -> Result<Vec<(Vec<Vec<u8>>, Attr)>> {
        let mut out = Vec::new();
        self.walk_from(root, &mut |path, attr| {
            out.push((path.to_vec(), *attr));
            Ok(())
        })?;
        Ok(out)
    }
}

/// The store of a mount process, shared by the sessions that serve its members and by the
/// transfers that move folders in and out. `None` once it was closed.
#[derive(Clone)]
pub struct SharedStore(pub Arc<Mutex<Option<Store>>>);

impl SharedStore {
    pub fn new(store: Store) -> SharedStore {
        SharedStore(Arc::new(Mutex::new(Some(store))))
    }

    pub fn lock(&self) -> MutexGuard<'_, Option<Store>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Run `work` on the store, holding it for that call only.
    pub fn with<T>(&self, work: impl FnOnce(&mut Store) -> T) -> std::result::Result<T, Closed> {
        let mut guard = self.lock();
        guard.as_mut().map(work).ok_or(Closed)
    }
}

/// The shared store was closed while a transfer was using it.
#[derive(Debug, Clone, Copy)]
pub struct Closed;

impl From<Closed> for FsError {
    fn from(_: Closed) -> FsError {
        FsError::Other(Error::Busy("the store was closed".into()))
    }
}

impl From<Closed> for Error {
    fn from(_: Closed) -> Error {
        Error::Busy("the store was closed".into())
    }
}

impl Tree for SharedStore {
    fn block_size(&self) -> u64 {
        self.with(|s| s.block_size()).unwrap_or(128 << 10)
    }
    fn getattr(&self, ino: u64) -> FsResult<Attr> {
        self.with(|s| s.getattr(ino))?
    }
    fn lookup(&self, parent: u64, name: &[u8]) -> FsResult<Attr> {
        self.with(|s| s.lookup(parent, name))?
    }
    fn list(&self, ino: u64) -> FsResult<Vec<(Vec<u8>, u64, Kind)>> {
        self.with(|s| s.list(ino))?
    }
    fn readlink(&self, ino: u64) -> FsResult<Vec<u8>> {
        self.with(|s| s.readlink(ino))?
    }
    fn mknod(&mut self, parent: u64, name: &[u8], kind: Kind, mode: u32, uid: u32, gid: u32, rdev: u32, target: Option<&[u8]>) -> FsResult<Attr> {
        self.with(|s| s.mknod(parent, name, kind, mode, uid, gid, rdev, target))?
    }
    fn link(&mut self, ino: u64, parent: u64, name: &[u8]) -> FsResult<Attr> {
        self.with(|s| s.link(ino, parent, name))?
    }
    fn unlink(&mut self, parent: u64, name: &[u8]) -> FsResult<()> {
        self.with(|s| s.unlink(parent, name))?
    }
    fn rmdir(&mut self, parent: u64, name: &[u8]) -> FsResult<()> {
        self.with(|s| s.rmdir(parent, name))?
    }
    fn setattr(&mut self, ino: u64, set: SetAttr) -> FsResult<Attr> {
        self.with(|s| s.setattr(ino, set))?
    }
    fn setxattr(&mut self, ino: u64, name: &[u8], value: &[u8], create: bool, replace: bool) -> FsResult<()> {
        self.with(|s| s.setxattr(ino, name, value, create, replace))?
    }
    fn getxattr(&self, ino: u64, name: &[u8]) -> FsResult<Vec<u8>> {
        self.with(|s| s.getxattr(ino, name))?
    }
    fn listxattr(&self, ino: u64) -> FsResult<Vec<Vec<u8>>> {
        self.with(|s| s.listxattr(ino))?
    }
    fn read(&mut self, ino: u64, offset: u64, len: usize) -> FsResult<Vec<u8>> {
        self.with(|s| s.read(ino, offset, len))?
    }
    fn write(&mut self, ino: u64, offset: u64, data: &[u8]) -> FsResult<usize> {
        self.with(|s| s.write(ino, offset, data))?
    }
    fn flush_inode(&mut self, ino: u64) -> FsResult<()> {
        self.with(|s| s.flush_inode(ino))?
    }
    fn content_hash(&mut self, ino: u64) -> FsResult<Hash> {
        // Block by block: hashing a large file must not hold the store for its whole length.
        let size = self.getattr(ino)?.size;
        let step = (self.block_size() * 4) as usize;
        let mut hasher = blake3::Hasher::new();
        let mut offset = 0;
        while offset < size {
            let data = self.read(ino, offset, step)?;
            if data.is_empty() {
                break;
            }
            hasher.update(&data);
            offset += data.len() as u64;
        }
        Ok(*hasher.finalize().as_bytes())
    }
    fn sync(&mut self) -> Result<()> {
        self.with(|s| s.sync())?
    }
    fn entries(&self, root: u64) -> Result<Vec<(Vec<Vec<u8>>, Attr)>> {
        self.with(|s| Tree::entries(s, root))?
    }
}

/// A member's name: the identifier of the folder it holds, made of lowercase hexadecimal digits.
pub fn check_member(name: &str) -> Result<()> {
    if name.is_empty() || name.len() > 64 || !name.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err(Error::Invalid(format!("`{name}` is not a member name")));
    }
    Ok(())
}

/// The directory of a member, if the store holds it.
pub fn member_root(tree: &dyn Tree, name: &str) -> Result<Option<u64>> {
    check_member(name)?;
    match tree.lookup(ROOT_INO, name.as_bytes()) {
        Ok(attr) if attr.kind == Kind::Dir => Ok(Some(attr.ino)),
        Ok(_) => Err(Error::Integrity(format!("member {name} of the store is not a directory"))),
        Err(FsError::NotFound) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Add an empty member directory and return it. The store's root is closed to everyone but its
/// owner: members are only ever reached through their own mounts.
pub fn create_member(tree: &mut dyn Tree, name: &str, uid: u32, gid: u32) -> Result<u64> {
    if member_root(tree, name)?.is_some() {
        return Err(Error::Invalid(format!("the store already holds member {name}")));
    }
    tree.setattr(ROOT_INO, SetAttr { mode: Some(0o700), ..Default::default() })?;
    Ok(tree.mknod(ROOT_INO, name.as_bytes(), Kind::Dir, 0o700, uid, gid, 0, None)?.ino)
}

/// Delete a member and everything in it. Its blocks are reclaimed by the next compaction, once
/// no other member uses them.
pub fn remove_member(tree: &mut dyn Tree, name: &str) -> Result<()> {
    let Some(root) = member_root(tree, name)? else { return Ok(()) };
    empty_dir(tree, root)?;
    tree.rmdir(ROOT_INO, name.as_bytes())?;
    tree.sync()
}

/// Remove everything below `dir`, deepest entries first.
fn empty_dir(tree: &mut dyn Tree, dir: u64) -> Result<()> {
    for (name, ino, kind) in tree.list(dir)? {
        if kind == Kind::Dir {
            empty_dir(tree, ino)?;
            tree.rmdir(dir, &name)?;
        } else {
            tree.unlink(dir, &name)?;
        }
    }
    Ok(())
}

/// Files, directories and bytes of one member.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MemberStats {
    pub files: u64,
    pub dirs: u64,
    pub logical_bytes: u64,
}

pub fn member_stats(tree: &dyn Tree, name: &str) -> Result<MemberStats> {
    let root = member_root(tree, name)?.ok_or_else(|| Error::NotFound(format!("member {name} of the store")))?;
    let mut stats = MemberStats::default();
    for (_, attr) in tree.entries(root)? {
        match attr.kind {
            Kind::Dir => stats.dirs += 1,
            Kind::File => {
                stats.files += 1;
                stats.logical_bytes += attr.size;
            }
            _ => stats.files += 1,
        }
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::StoreOptions;

    #[test]
    fn members_are_separate_directories_that_come_and_go_whole() {
        let tmp = tempfile::tempdir().unwrap();
        let mut store = Store::create(&tmp.path().join("s"), StoreOptions::default()).unwrap();
        assert!(member_root(&store, "../x").is_err());
        let a = create_member(&mut store, "aa01", 1000, 1000).unwrap();
        let b = create_member(&mut store, "bb02", 1000, 1000).unwrap();
        assert!(create_member(&mut store, "aa01", 1000, 1000).is_err());
        let dir = store.mknod(a, b"deep", Kind::Dir, 0o755, 1000, 1000, 0, None).unwrap().ino;
        let inner = store.mknod(dir, b"er", Kind::Dir, 0o755, 1000, 1000, 0, None).unwrap().ino;
        let file = store.mknod(inner, b"f", Kind::File, 0o644, 1000, 1000, 0, None).unwrap().ino;
        store.write(file, 0, b"hello").unwrap();
        store.flush_inode(file).unwrap();
        store.link(file, a, b"again").unwrap();
        store.mknod(b, b"kept", Kind::File, 0o644, 1000, 1000, 0, None).unwrap();
        assert_eq!(member_stats(&store, "aa01").unwrap(), MemberStats { files: 2, dirs: 3, logical_bytes: 10 });

        let shared = SharedStore::new(store);
        let mut access = shared.clone();
        remove_member(&mut access, "aa01").unwrap();
        assert_eq!(member_root(&access, "aa01").unwrap(), None);
        remove_member(&mut access, "aa01").unwrap();
        assert!(member_root(&access, "bb02").unwrap().is_some());
        let store = shared.lock().take().unwrap();
        assert_eq!(store.list(ROOT_INO).unwrap().len(), 1);
        assert_eq!(store.getattr(ROOT_INO).unwrap().mode & 0o777, 0o700);
        store.close().unwrap();
    }
}
