use std::{ffi::OsString, path::Path, sync::Arc};

use clap::{
    builder::{OsStringValueParser, PathBufValueParser, TypedValueParser},
    Parser,
};

use crate::{color::Colour, comms::Comms};

#[derive(Debug, Clone, Parser)]
#[clap(name = "Dir Kill", version, author, about)]
pub struct Args {
    #[clap(
        short,
        long,
        value_parser = PathBufValueParser::new().map(Arc::<Path>::from),
        default_value = "node_modules",
        help = "The directory to remove"
    )]
    pub target: Arc<Path>,

    #[clap(
        short,
        long,
        value_parser = PathBufValueParser::new().map(Arc::<Path>::from),
        default_value = ".", help = "The directory to search"
    )]
    pub dir: Arc<Path>,

    #[clap(
        long,
        value_name = "NAME",
        value_parser = OsStringValueParser::new().try_map(parse_dir_name),
        help = "Skip directories with this exact name and their subtrees during search (repeatable)"
    )]
    pub ignore_dir: Vec<OsString>,

    #[clap(
        long,
        help = "The highlight color to use for the selected entry. Must be a hex value, or colour name",
        default_value = "yellow"
    )]
    pub color: Colour,

    #[clap(short = 'l', long, help = "Whether or not to follow symlinks")]
    pub follow_links: bool,
}

fn parse_dir_name(value: OsString) -> Result<OsString, &'static str> {
    let path = Path::new(&value);
    if path.file_name() == Some(path.as_os_str()) {
        Ok(value)
    } else {
        Err("expected a single directory name")
    }
}

impl Args {
    #[tracing::instrument(skip_all)]
    pub async fn get_files(
        &self,
        search_dir: impl AsRef<Path> + core::fmt::Debug,
        comms: &Comms,
    ) -> anyhow::Result<()> {
        let search_dir = search_dir.as_ref();
        let target_dir = self.target.clone();

        debug!("Searching for files in {:?}", search_dir);

        let cores = std::thread::available_parallelism()?;
        let ignore_dirs: Arc<[OsString]> = self.ignore_dir.clone().into();

        debug!("Getting files");

        let walk = dua_core::walk(
            search_dir,
            usize::from(cores),
            dua_core::Order::ParentFirst,
            dua_core::Options::default().skip_metadata(),
            {
                let target_dir = target_dir.clone();
                let ignore_dirs = ignore_dirs.clone();
                move |entry| {
                    // target dir
                    if entry.file_name == *target_dir {
                        return false;
                    }

                    // ignored
                    if ignore_dirs.contains(&entry.file_name) {
                        return false;
                    }

                    true
                }
            },
        );
        for entry in walk {
            match entry {
                Ok(entry) => {
                    if !entry.file_type.is_dir() {
                        continue;
                    }

                    let path = entry.path();
                    let is_target = path.file_name().is_some_and(|x| x == *target_dir);

                    if is_target {
                        debug!("Found entry");
                        comms.push_entry(entry.try_into()?).await?;
                        comms.set_changed(true);
                    }
                }
                Err(_) => break,
            }
        }

        comms.set_loading(false);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    async fn discover(root: &Path, options: &[&str]) -> Vec<PathBuf> {
        let args = Args::try_parse_from(std::iter::once("dirkill").chain(options.iter().copied()))
            .unwrap();
        let comms = Comms::default();
        args.get_files(root, &comms).await.unwrap();
        comms.push_sort_tick().await.unwrap();

        let mut paths = Vec::new();
        while let Some(entry) = comms.pop_entry().unwrap() {
            paths.push(entry.path.strip_prefix(root).unwrap().to_owned());
        }
        paths.sort();
        paths
    }

    #[test]
    fn rejects_paths_as_ignored_names() {
        for name in ["", ".", "..", "project/cache"] {
            assert!(Args::try_parse_from(["dirkill", "--ignore-dir", name]).is_err());
        }
    }

    #[tokio::test]
    async fn ignores_exact_directory_names_before_matching_targets() {
        let root = std::env::temp_dir().join(format!("dirkill-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let paths = [
            "archive/node_modules",
            "archived/node_modules",
            "project/cache/node_modules",
        ];
        for path in paths {
            fs::create_dir_all(root.join(path)).unwrap();
        }

        let all = discover(&root, &[]).await;
        let filtered = discover(&root, &["--ignore-dir", "archive", "--ignore-dir", "cache"]).await;
        let none = discover(&root, &["--ignore-dir", "node_modules"]).await;
        fs::remove_dir_all(root).unwrap();

        assert_eq!(all, paths.map(PathBuf::from));
        assert_eq!(filtered, [PathBuf::from("archived/node_modules")]);
        assert_eq!(none, Vec::<PathBuf>::new());
    }
}
