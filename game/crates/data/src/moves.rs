use serde::{Deserialize, Serialize};

/// Something a creature does with its weapon (docs/spec/combat.md#moves). Its
/// ticks are for a weapon with a `weight_index` of 1.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveRegistryData {
    pub kind: MoveKind,
    pub cost: f32,    // The stamina that it takes, for a `weight_index` of 1
    pub startup: u32, // How long each phase is, in ticks
    pub active: u32,
    pub recovery: u32,
    pub walk: (f32, f32, f32), // How much of the walk speed is left in each phase, 0 to 1
    /// How hard it pushes, before the weight of whoever takes it
    /// (docs/spec/combat.md#push).
    pub push: f32,
    pub reach: (f32, f32, f32), // How much of a step can catch its owner in each phase, 0 to 1
    pub poses: Vec<KeyPose>,    // In the order of their ticks
}

/// What only one kind has is in it, so that a parry can't have `damage`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum MoveKind {
    Strike {
        damage: f32, // The `hp` that a hit takes, for a `weight_index` of 1
        /// What a miss does to its owner's balance, for a `weight_index` of 1 and before
        /// its weight. A positive one pushes the way it faces.
        own_push: f32,
        line: Line,
    },
    Parry {
        /// The first and the last tick in which it works. Both are in `active`.
        ticks: (u32, u32),
        lines: Vec<Line>, // Those it covers
        /// How long a stumble that it causes lasts at least, in ticks. At 0 it lasts as
        /// any other.
        stumble: u32,
    },
}

/// Where a strike comes in (docs/spec/combat.md#parries).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Line {
    High,
    Mid,
    Low,
}

/// The parts of a move, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Phase {
    /// The wind-up: nothing is hit or parried yet.
    Startup,
    Active,
    Recovery,
}

/// A pose that a move goes through.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyPose {
    pub tick: u32,    // The tick that ends in this pose, counted from 1
    pub pose: String, //PoseRegistryData
}

/// What a creature can do with a weapon. For now the first of each list is used.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovesetRegistryData {
    pub strikes: Vec<String>,   //MoveRegistryData
    pub parries: Vec<String>,   //MoveRegistryData
    pub stance: Option<String>, //PoseRegistryData, for standing with the weapon
}

impl MoveRegistryData {
    /// The last tick of `startup`, `active` and `recovery`. A phase of no ticks
    /// ends where the one before it does.
    pub fn last_ticks(&self) -> [u32; 3] {
        let startup = self.startup;
        let active = startup.saturating_add(self.active);
        [startup, active, active.saturating_add(self.recovery)]
    }
}

#[cfg(test)]
mod tests;
