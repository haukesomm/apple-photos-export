use crate::export::task::AssetMapping;
use crate::export::task::mapping::MapAsset;
use crate::model::album::Album;
use std::collections::HashMap;
use std::path::PathBuf;

/// A mapper that groups assets by album.
pub struct ByAlbum {
    albums: HashMap<i32, Album>,
    max_depth: usize,
}

impl ByAlbum {
    pub fn new(albums: HashMap<i32, Album>, max_depth: usize) -> Self {
        Self {
            albums,
            max_depth: std::cmp::min(max_depth, 255),
        }
    }

    fn build_album_path_recursively(&self, id: i32, depth: usize) -> PathBuf {
        let album_optional = self.albums.get(&id);

        if depth == 0 || album_optional.is_none() || album_optional.unwrap().parent_id.is_none() {
            return PathBuf::new();
        }

        let album = album_optional.unwrap();
        let parent = self.build_album_path_recursively(album.parent_id.unwrap(), depth - 1);

        parent.join(sanitize_path_component(
            album.name.as_deref().unwrap_or("_unknown_"),
        ))
    }
}

/// Makes sure that the given album name can be used as a single directory name, i.e. it neither
/// creates subdirectories nor points outside its parent directory.
fn sanitize_path_component(name: &str) -> String {
    match name.replace('/', "_").as_str() {
        "." => "_".to_string(),
        ".." => "__".to_string(),
        sanitized => sanitized.to_string(),
    }
}

impl<'a> MapAsset for ByAlbum {
    fn map_asset(&self, mapping: AssetMapping) -> AssetMapping {
        if let Some(album_id) = mapping.album_id {
            let album_path = self.build_album_path_recursively(album_id, self.max_depth);
            AssetMapping {
                destination_dir: PathBuf::from(album_path).join(&mapping.destination_dir),
                ..mapping
            }
        } else {
            mapping
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn album(id: i32, name: &str, parent_id: Option<i32>) -> Album {
        Album {
            id,
            name: Some(name.to_string()),
            parent_id,
            start_date: None,
        }
    }

    #[test]
    fn sanitizes_path_components() {
        assert_eq!(sanitize_path_component("Holidays 2024"), "Holidays 2024");
        assert_eq!(sanitize_path_component("2023/24"), "2023_24");
        assert_eq!(sanitize_path_component("/Users"), "_Users");
        assert_eq!(sanitize_path_component("."), "_");
        assert_eq!(sanitize_path_component(".."), "__");
        assert_eq!(sanitize_path_component("..."), "...");
    }

    #[test]
    fn album_path_stays_inside_output_dir() {
        let albums = HashMap::from([
            (1, album(1, "<root>", None)),
            (2, album(2, "..", Some(1))),
            (3, album(3, "/etc/passwd", Some(2))),
        ]);

        let path = ByAlbum::new(albums, 255).build_album_path_recursively(3, 255);

        assert_eq!(path, PathBuf::from("__/_etc_passwd"));
    }
}
