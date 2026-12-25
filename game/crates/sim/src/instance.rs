use std::iter;

use data::params::Params;
use data::ui::SlotBinding;

use crate::creature::Creature;
use crate::dummy::Dummy;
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
    /// Every creature but the player.
    pub dummies: Vec<Dummy>,
    pub environment: Environment,
    /// How many times it has been stepped.
    pub tick: u64,
}

impl Instance {
    /// What play starts from.
    pub fn new(params: &Params) -> Self {
        let scene = Scene::new(
            "first_scene".to_string(),
            "First Scene".to_string(),
            "This is the first scene.".to_string(),
            &params.terrain,
        );
        Self::with_scene(scene, params)
    }

    /// One world with only this scene, and a new player standing in it, with an axe
    /// in hand and no other creature.
    pub fn with_scene(scene: Scene, params: &Params) -> Self {
        let mut world = World::new();
        world.add_scene(scene);
        let mut environment = Environment::new();
        environment.worlds.push(world);

        let mut player = Player::new(params);
        let axe = Item::new("test:iron_axe".to_string());
        player.set_slot(&SlotBinding::Hotbar(0), Some(axe));
        player.creature.stand();
        Self {
            player,
            dummies: Vec::new(),
            environment,
            tick: 0,
        }
    }

    /// What a run in a test scene starts from: `with_scene`, with the player at
    /// the scene's start, and the scene's dummy if it has one.
    pub fn in_test_scene(scene: &TestScene, params: &Params) -> Self {
        let mut instance = Self::with_scene(scene.scene(), params);
        instance.player.creature.movement.position = scene.start;
        let dummy = scene.dummy.as_ref();
        instance.dummies = dummy
            .map(|start| Dummy::new(start, params))
            .into_iter()
            .collect();
        instance
    }

    /// What a run starts from: a test scene if there is one, and a new instance
    /// if not.
    pub fn starting_in(scene: Option<&TestScene>, params: &Params) -> Self {
        match scene {
            Some(scene) => Self::in_test_scene(scene, params),
            None => Self::new(params),
        }
    }

    /// Every creature, the player first. The order never changes, so a place in it
    /// stands for one creature.
    pub fn creatures(&self) -> impl Iterator<Item = &Creature> {
        let dummies = self.dummies.iter().map(|dummy| &dummy.creature);
        iter::once(&self.player.creature).chain(dummies)
    }

    /// The same, in the same order, to change them.
    pub(crate) fn creatures_mut(&mut self) -> impl Iterator<Item = &mut Creature> {
        let dummies = self.dummies.iter_mut().map(|dummy| &mut dummy.creature);
        iter::once(&mut self.player.creature).chain(dummies)
    }

    /// The scene the player is in.
    pub fn scene(&self) -> &Scene {
        self.environment.scene_of(&self.player.creature)
    }
}

#[cfg(test)]
mod tests;
