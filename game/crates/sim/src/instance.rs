use crate::environment::Environment;
use crate::item::Item;
use crate::player::Player;
use crate::scene::Scene;
use crate::test_scenes::TestScene;
use crate::world::World;

/// One playthrough: all the state that the simulation changes, and nothing that
/// is only for drawing. `data::assets::init` comes first.
#[derive(PartialEq)]
pub struct Instance {
    pub player: Player,
    pub environment: Environment,
    /// How many times it has been stepped.
    pub tick: u64,
}

impl Instance {
    /// What play starts from.
    pub fn new() -> Self {
        Self::with_scene(Scene::new(
            "first_scene".to_string(),
            "First Scene".to_string(),
            "This is the first scene.".to_string(),
            (100, 50),
        ))
    }

    /// One world with only this scene, and a new player standing in it.
    pub fn with_scene(scene: Scene) -> Self {
        let mut world = World::new();
        world.add_scene(scene);
        let mut environment = Environment::new();
        environment.worlds.push(world);

        let mut player = Player::new();
        player.inventory.armor[0] = Some(Item::new("test:iron_axe".to_string()));
        player.creature.stand();
        Self {
            player,
            environment,
            tick: 0,
        }
    }

    /// What a run in a test scene starts from: `with_scene`, with the player at
    /// the scene's start.
    pub fn in_test_scene(scene: &TestScene) -> Self {
        let mut instance = Self::with_scene(scene.scene());
        instance.player.creature.movement.position = scene.start;
        instance
    }

    /// What a run starts from: a test scene if there is one, and a new instance
    /// if not.
    pub fn starting_in(scene: Option<&TestScene>) -> Self {
        scene.map_or_else(Self::new, Self::in_test_scene)
    }

    /// The scene the player is in.
    pub fn scene(&self) -> &Scene {
        self.environment.scene_of(&self.player.creature)
    }
}

#[cfg(test)]
mod tests;
