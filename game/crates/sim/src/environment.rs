use crate::creature::Creature;
use crate::scene::Scene;
use crate::world::World;

#[derive(PartialEq)]
pub struct Environment {
    pub name: String,
    pub worlds: Vec<World>,
}
impl Environment {
    pub fn new() -> Self {
        Self {
            name: "Default Environment".to_string(),
            worlds: Vec::new(),
        }
    }

    /// The scene a creature is in.
    pub fn scene_of(&self, creature: &Creature) -> &Scene {
        &self.worlds[creature.world].scenes[creature.scene]
    }
}
