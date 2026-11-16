//! [`TerrainConfig`], the `*.tc.ron` asset that describes one preprocessed dataset.
//!

use crate::{
    heightfield::MemoryTiles,
    math::{TerrainShape, TileCoordinate},
    terrain_data::{AttachmentConfig, AttachmentLabel},
};
use bevy::{ecs::entity::hash_map::EntityHashMap, platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

/// Resource that stores components that are associated to a terrain entity.
/// This is used to persist components in the render world.
#[derive(Deref, DerefMut, Resource)]
pub struct TerrainComponents<C>(EntityHashMap<C>);

impl<C> Default for TerrainComponents<C> {
    fn default() -> Self {
        Self(default())
    }
}

/// One preprocessed dataset. Load it with `asset_server.load("terrains/<name>/config.tc.ron")`.
///
/// The preprocess tool writes this file. You rarely build it by hand. To skip preprocessing for
/// a planar map, build one with [`TerrainConfig::from_heightfield`] and add it to the assets.
#[derive(Serialize, Deserialize, Asset, TypePath, Debug, Clone)]
pub struct TerrainConfig {
    /// Terrain folder inside `assets/`. Tile files are loaded relative to this.
    pub path: String,
    /// Plane, sphere, or spheroid.
    pub shape: TerrainShape,
    /// How many LOD levels the dataset contains.
    pub lod_count: u32,
    /// Lowest stored height, in the dataset's units (meters for GeoTIFF preprocess).
    pub min_height: f32,
    /// Highest stored height, in the same units as `min_height`.
    pub max_height: f32,
    /// Attachment label to its tile format. Height is required.
    pub attachments: HashMap<AttachmentLabel, AttachmentConfig>,
    /// Every tile the dataset contains. The atlas only loads the ones a view requests.
    pub tiles: Vec<TileCoordinate>,
    /// Height tiles held in memory instead of on disk, set by
    /// [`TerrainConfig::from_heightfield`].
    #[serde(skip)]
    pub(crate) memory_tiles: Option<MemoryTiles>,
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self {
            shape: TerrainShape::Plane { side_length: 1.0 },
            lod_count: 1,
            min_height: 0.0,
            max_height: 1.0,
            path: default(),
            tiles: default(),
            attachments: default(),
            memory_tiles: None,
        }
    }
}

impl TerrainConfig {
    /// Insert or replace one attachment definition.
    pub fn add_attachment(
        &mut self,
        label: AttachmentLabel,
        attachment: AttachmentConfig,
    ) -> &mut Self {
        self.attachments.insert(label, attachment);
        self
    }

    /// Read a `config.tc.ron` from a filesystem path. Prefer the asset loader at runtime.
    pub fn load_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let encoded = fs::read_to_string(path)?;
        Ok(ron::from_str(&encoded)?)
    }

    /// The tiles of an in-memory pyramid ([`TerrainConfig::from_heightfield`]): coordinate and the height
    /// attachment's texels (`texture_size`², masked texels with the low mantissa bit clear), or nothing.
    pub fn memory_tiles(&self) -> impl Iterator<Item = (&TileCoordinate, &Vec<f32>)> {
        self.memory_tiles.iter().flat_map(|m| m.0.iter())
    }

    /// Write an in-memory pyramid ([`TerrainConfig::from_heightfield`]) in the streaming layout:
    /// `dir/height/<lod>/<block>/<tile>.tif` (R32F, deflate) and `dir/config.tc.ron`, whose `path`
    /// becomes `asset_path` (the folder as the asset server sees it). The written config streams its
    /// tiles instead of holding them, so a browser loads only the tiles in view.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn write_tiles<P: AsRef<Path>>(&self, dir: P, asset_path: &str) -> Result<usize> {
        use tiff::encoder::{Compression, DeflateLevel, TiffEncoder, colortype::Gray32Float};
        let dir = dir.as_ref();
        let Some(tiles) = &self.memory_tiles else {
            return Err(std::io::Error::other("no in-memory tiles to write").into());
        };
        let size = self.attachments[&AttachmentLabel::Height].texture_size;
        for (coordinate, data) in tiles.0.iter() {
            let path = coordinate.path(&dir.join(String::from(&AttachmentLabel::Height)));
            fs::create_dir_all(path.parent().unwrap())?;
            let mut file = std::io::BufWriter::new(fs::File::create(&path)?);
            TiffEncoder::new(&mut file)?
                .with_compression(Compression::Deflate(DeflateLevel::Balanced))
                .write_image::<Gray32Float>(size, size, data)?;
        }
        let mut config = self.clone();
        config.path = asset_path.to_string();
        config.memory_tiles = None;
        config.save_file(dir.join("config.tc.ron"))?;
        Ok(tiles.0.len())
    }

    /// Write this config as pretty RON. The preprocess tool uses this.
    pub fn save_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let encoded = ron::ser::to_string_pretty(self, default())?;
        Ok(fs::write(path, encoded)?)
    }
}
