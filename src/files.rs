use std::{path::Path, sync::Arc};

pub fn recursive_size(path: impl AsRef<Path>) -> std::io::Result<u64> {
    let path = path.as_ref();
    let mut size = 0;

    if path.is_dir() {
        for entry in path.read_dir()? {
            let entry = entry?;
            size += recursive_size(entry.path())?;
        }
    } else {
        size += path.metadata().map_or_default(|x| x.len());
    }

    Ok(size)
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub enum DeletionState {
    #[default]
    Ready,
    Deleting,
    Deleted,
    Error,
}

#[derive(Debug, Clone)]
pub struct DirEntry {
    pub size: u64,
    pub path: Arc<Path>,
    /// None if the entry hasn't been touched. Some(true) if the entry has been deleted, and Some(false) if it is being deleted
    pub deletion_state: DeletionState,
}

impl TryFrom<dua_core::Entry> for DirEntry {
    type Error = std::io::Error;

    fn try_from(entry: dua_core::Entry) -> std::io::Result<Self> {
        let size = recursive_size(entry.path())?;

        Ok(Self {
            size,
            path: entry.path().into(),
            deletion_state: DeletionState::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::recursive_size;

    #[test]
    fn test_recursive_size() {
        let src_size = recursive_size("src").unwrap();
        let extra_src_size = fs_extra::dir::get_size("src").unwrap();

        assert_eq!(src_size, extra_src_size);
    }
}
