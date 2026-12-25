use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(crate) struct Catalog {
    paths: Vec<PathBuf>,
    index: usize,
}

impl Catalog {
    pub(crate) fn around(path: PathBuf) -> Self {
        let mut paths: Vec<_> = path
            .parent()
            .and_then(|dir| fs::read_dir(dir).ok())
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|ty| ty.is_file()))
            .map(|entry| entry.path())
            .filter(|file| supports_extension(file))
            .collect();

        if !paths.contains(&path) {
            paths.push(path.clone());
        }
        paths.sort_by_cached_key(|file| (file_name(file).to_lowercase(), file.clone()));
        let index = paths.iter().position(|file| *file == path).unwrap_or(0);
        Self { paths, index }
    }

    pub(crate) fn position(&self) -> Option<(usize, usize)> {
        self.paths
            .get(self.index)
            .map(|_| (self.index + 1, self.paths.len()))
    }

    pub(crate) fn can_step(&self, by: isize) -> bool {
        self.index
            .checked_add_signed(by)
            .is_some_and(|index| index < self.paths.len())
    }

    pub(crate) fn step(&mut self, by: isize) -> Option<PathBuf> {
        let index = self.index.checked_add_signed(by)?;
        let path = self.paths.get(index)?.clone();
        self.index = index;
        Some(path)
    }

    /// Keep the current picture in the middle of the filmstrip where possible.
    pub(crate) fn neighbours(&self, count: usize) -> impl Iterator<Item = (isize, &Path)> {
        let start = self
            .index
            .saturating_sub(count / 2)
            .min(self.paths.len().saturating_sub(count));
        self.paths
            .iter()
            .enumerate()
            .skip(start)
            .take(count)
            .map(|(i, path)| (i as isize - self.index as isize, path.as_path()))
    }

    /// Drop the current entry and return the neighbour that should take its
    /// place, or `None` when the directory has no images left.
    pub(crate) fn remove_current(&mut self) -> Option<PathBuf> {
        if self.index >= self.paths.len() {
            return None;
        }
        self.paths.remove(self.index);
        if self.paths.is_empty() {
            self.index = 0;
            None
        } else {
            self.index = self.index.min(self.paths.len() - 1);
            Some(self.paths[self.index].clone())
        }
    }
}

pub(crate) fn absolute_path(path: PathBuf) -> PathBuf {
    let path = std::path::absolute(&path).unwrap_or(path);
    // Reuse the directory entry spelling when a path resolves via a different case.
    fs::canonicalize(&path).unwrap_or(path)
}

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Keep verbatim paths for I/O, but show normal drive and UNC paths in the UI.
pub(crate) fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    #[cfg(windows)]
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        if let Some(unc) = rest.strip_prefix(r"UNC\") {
            return format!(r"\\{unc}");
        }
        if rest.as_bytes().get(1) == Some(&b':') {
            return rest.to_owned();
        }
    }
    text.into_owned()
}

fn supports_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "ico"
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn display_paths_keep_share_names_and_drive_letters() {
        assert_eq!(
            display_path(Path::new(r"\\?\D:\图片\a.jpg")),
            r"D:\图片\a.jpg"
        );
        assert_eq!(
            display_path(Path::new(r"\\?\UNC\host\share\a.png")),
            r"\\host\share\a.png"
        );
        assert_eq!(
            display_path(Path::new(r"\\host\share\a.png")),
            r"\\host\share\a.png"
        );
    }

    #[test]
    fn recognizes_image_extensions_case_insensitively() {
        for name in ["A.JPG", "照片.png", "b.TiFf", "c.webp"] {
            assert!(supports_extension(Path::new(name)));
        }
        for name in ["a.txt", "a.png.exe", "no_extension"] {
            assert!(!supports_extension(Path::new(name)));
        }
    }

    #[test]
    fn navigation_does_not_wrap_or_change_position_on_failure() {
        assert!(Catalog::default().step(1).is_none());
        let mut catalog = Catalog {
            paths: vec!["a.png".into(), "b.png".into()],
            index: 0,
        };
        assert_eq!(catalog.position(), Some((1, 2)));
        assert!(!catalog.can_step(-1));
        assert_eq!(catalog.step(-1), None);
        assert_eq!(catalog.step(1), Some("b.png".into()));
        assert_eq!(catalog.step(1), None);
        assert_eq!(catalog.position(), Some((2, 2)));
    }

    #[test]
    fn filmstrip_stays_full_at_the_edges_and_uses_relative_offsets() {
        let mut catalog = Catalog {
            paths: (0..5).map(|i| format!("{i}.jpg").into()).collect(),
            index: 0,
        };
        let offsets = |c: &Catalog| c.neighbours(3).map(|(by, _)| by).collect::<Vec<_>>();
        assert_eq!(offsets(&catalog), [0, 1, 2]);
        catalog.step(2);
        assert_eq!(offsets(&catalog), [-1, 0, 1]);
        catalog.step(2);
        assert_eq!(offsets(&catalog), [-2, -1, 0]);
        assert_eq!(catalog.neighbours(8).count(), 5);
        assert_eq!(Catalog::default().neighbours(3).count(), 0);
    }

    #[test]
    fn removing_the_current_entry_falls_back_to_the_neighbour_that_slides_in() {
        let mut catalog = Catalog {
            paths: vec!["a.png".into(), "b.png".into(), "c.png".into()],
            index: 1,
        };
        assert_eq!(catalog.remove_current(), Some("c.png".into()));
        assert_eq!(catalog.position(), Some((2, 2)));
        assert_eq!(catalog.remove_current(), Some("a.png".into()));
        assert_eq!(catalog.remove_current(), None);
        assert_eq!(catalog.position(), None);
    }

    #[test]
    fn scans_only_images_in_the_selected_directory_in_name_order() {
        struct TestDir(PathBuf);
        impl Drop for TestDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("image-viewer-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let dir = TestDir(path);
        for name in ["a.PNG", "B.jpg", "c.webp", "a.txt"] {
            fs::write(dir.0.join(name), []).unwrap();
        }
        fs::create_dir(dir.0.join("folder.gif")).unwrap();

        let selected = absolute_path(dir.0.join("B.jpg"));
        let mut catalog = Catalog::around(selected.clone());
        assert_eq!(catalog.position(), Some((2, 3)));
        assert_eq!(
            catalog.step(-1).as_deref().map(file_name).as_deref(),
            Some("a.PNG")
        );
        assert_eq!(catalog.step(1), Some(selected));
        assert_eq!(
            catalog.step(1).as_deref().map(file_name).as_deref(),
            Some("c.webp")
        );
        assert!(!catalog.can_step(1));
    }
}
