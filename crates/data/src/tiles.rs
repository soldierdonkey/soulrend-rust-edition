use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum TileType {
    Empty,
    Solid(String), // String is the namespace and ID of the image
    Fluid,
}

#[derive(Debug, Deserialize, Clone)]
pub struct TileRegistryData {
    pub name: String,
    pub tile_type: TileType,
}
