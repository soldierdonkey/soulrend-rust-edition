use crate::world::World;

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
}
