use data::consts::TILE_SIZE;
use data::params::TerrainParams;
use glam::Vec2;

use crate::rect::Rect;
use crate::terrain::hills::generate_hills;
use crate::tile::Tile;

#[derive(PartialEq)]
pub struct Scene {
    pub scene_id: String,
    pub name: String,
    pub description: String,
    pub starts: Vec<(u32, u32)>,
    pub tiles: SceneMap,
}
impl Scene {
    pub fn new(
        scene_id: String,
        name: String,
        description: String,
        terrain: &TerrainParams,
    ) -> Self {
        Self {
            scene_id,
            name,
            description,
            starts: Vec::new(),
            tiles: generate_hills(terrain),
        }
    }
    pub fn add_start(&mut self, position: (u32, u32)) {
        self.starts.push(position);
    }
}
#[derive(Debug, PartialEq)]
pub struct SceneMap {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Vec<Tile>>,
}
impl SceneMap {
    pub fn new(width: u32, height: u32) -> Self {
        // Pre-allocate the memory for our rows to keep initialization fast
        let mut tiles = Vec::with_capacity(height as usize);

        for y in 0..(height as usize) {
            // Pre-allocate memory for the columns in this row
            let mut row = Vec::with_capacity(width as usize);
            for x in 0..(width as usize) {
                // Initialize each tile dynamically with its exact X and Y coordinates
                row.push(Tile::new("utility:air".to_string(), x, y, TILE_SIZE));
            }
            tiles.push(row);
        }

        Self {
            width,
            height,
            tiles,
        }
    }
}

impl SceneMap {
    /// Resolves kinematic AABB collision detection and response against static solid tiles in the scene.
    ///
    /// Collision resolution is performed per-axis (`checking_x`) using an insulated collision frame
    /// ("skin") to prevent orthogonal cross-talk (e.g., snagging on floor seams while moving sideways).
    ///
    /// # Arguments
    ///
    /// * `bounds` - A mutable reference to the entity's bounding box (`Rect`). Position coordinates (`x` or `y`) will be updated upon collision.
    /// * `before` - The bounding box before this axis's move. It tells which side of a tile the entity came from.
    /// * `velocity` - A mutable reference to the entity's velocity (`Vec2`). The corresponding axis component is zeroed upon impact, and kept if it already leads away from the face.
    /// * `checking_x` - `true` to check horizontal movement; `false` to check vertical movement.
    /// * `is_grounded` - An optional mutable reference to a grounded flag. Set to `true` when colliding downward against a solid top face.
    /// * `skin` - How far the box is inset on the other axis, in blocks (`movement.skin` in the params).
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Horizontal pass
    /// scene_map.handle_collisions(&mut entity_rect, before_x, &mut entity_vel, true, None, skin);
    ///
    /// // Vertical pass
    /// scene_map.handle_collisions(&mut entity_rect, before_y, &mut entity_vel, false, Some(&mut entity.is_grounded), skin);
    /// ```
    pub fn handle_collisions(
        &self,
        bounds: &mut Rect,
        before: Rect,
        velocity: &mut Vec2,
        checking_x: bool,
        mut is_grounded: Option<&mut bool>,
        skin: f32,
    ) {
        // What the other axis's pass compared with the tiles. A tile clear of it
        // on this axis can still overlap `before` by less than `skin`.
        let before = inset(before, !checking_x, skin);
        for tile_rect in self.solid_tiles_near(*bounds, checking_x, skin) {
            // Made again for each tile, since the last one can have moved `bounds`.
            if inset(*bounds, checking_x, skin).overlaps(&tile_rect) {
                if checking_x && velocity.x < 0.0 && before.right() < tile_rect.left() {
                    // Going left, with its right side just inside the left face:
                    // back beside it, still going left.
                    bounds.x = tile_rect.left() - bounds.w;
                } else if checking_x && velocity.x > 0.0 && before.left() > tile_rect.right() {
                    // Going right, with its left side just inside the right face:
                    // back beside it, still going right.
                    bounds.x = tile_rect.right();
                } else if checking_x {
                    if velocity.x > 0.0 {
                        // Snaps right edge of target body against the left block face
                        bounds.x = tile_rect.left() - bounds.w;
                    } else if velocity.x < 0.0 {
                        // Snaps left edge of target body against the right block face
                        bounds.x = tile_rect.right();
                    }
                    velocity.x = 0.0;
                } else if velocity.y < 0.0 && before.bottom() < tile_rect.top() {
                    // Rising, with its feet just inside the top face: back onto
                    // it, still rising.
                    bounds.y = tile_rect.top() - bounds.h;
                } else if velocity.y > 0.0 && before.top() > tile_rect.bottom() {
                    // Falling, with its head just inside the bottom face: back
                    // under it, still falling.
                    bounds.y = tile_rect.bottom();
                } else {
                    if velocity.y > 0.0 {
                        // Snaps bottom edge of target body against the top block face
                        bounds.y = tile_rect.top() - bounds.h;
                        if let Some(ref mut grounded) = is_grounded {
                            **grounded = true;
                        }
                    } else if velocity.y < 0.0 {
                        // Snaps top edge of target body against the bottom block face
                        bounds.y = tile_rect.bottom();
                    }
                    velocity.y = 0.0;
                }
            }
        }
    }

    /// Whether no solid tile is in the box. One that only touches it isn't.
    pub fn is_clear(&self, bounds: Rect) -> bool {
        // Off the map there are no tiles. `as` makes a number below 0 a 0.
        let end = |edge: f32, last: u32| (edge.ceil() as usize).min(last as usize);
        let columns = bounds.left().floor() as usize..end(bounds.right(), self.width);
        let mut rows = bounds.top().floor() as usize..end(bounds.bottom(), self.height);
        !rows.any(|y| columns.clone().any(|x| self.tiles[y][x].tile_data.is_solid))
    }

    /// The solid tiles that one pass of `handle_collisions` looks at for a body
    /// at `bounds`, by row: those in its box and up to a block around it.
    pub fn solid_tiles_near(
        &self,
        bounds: Rect,
        checking_x: bool,
        skin: f32,
    ) -> impl Iterator<Item = Rect> {
        let search_rect = inset(bounds, checking_x, skin);
        let start_x = search_rect.left().floor() as i32 - 1;
        let end_x = search_rect.right().ceil() as i32 + 1;
        let start_y = search_rect.top().floor() as i32 - 1;
        let end_y = search_rect.bottom().ceil() as i32 + 1;

        let check_start_x = start_x.max(0) as usize;
        let check_end_x = (end_x.max(0) as usize).min(self.width as usize);
        let check_start_y = start_y.max(0) as usize;
        let check_end_y = (end_y.max(0) as usize).min(self.height as usize);

        (check_start_y..check_end_y)
            .flat_map(move |y| (check_start_x..check_end_x).map(move |x| (x, y)))
            .filter(|&(x, y)| self.tiles[y][x].tile_data.is_solid)
            .map(|(x, y)| Rect::new(x as f32, y as f32, 1.0, 1.0))
    }
}

/// The box that one pass compares with the tiles: `bounds`, less `skin` on the
/// other axis, so that the ground doesn't stop a walk or a wall a fall.
fn inset(bounds: Rect, checking_x: bool, skin: f32) -> Rect {
    if checking_x {
        Rect::new(bounds.x, bounds.y + skin, bounds.w, bounds.h - (skin * 2.0))
    } else {
        Rect::new(bounds.x + skin, bounds.y, bounds.w - (skin * 2.0), bounds.h)
    }
}

#[cfg(test)]
mod tests;
