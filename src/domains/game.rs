use std::collections::HashMap;

use uuid::Uuid;

#[derive(Clone)]
pub struct Game {
    pub consensus_value: i32, // 0 means no consensus
    pub leader_addr: String,
    pub n_players: i32,
    pub current_values: HashMap<Uuid, i32>,
}

impl Default for Game {
    fn default() -> Self {
        return Game {
            consensus_value: 0,
            leader_addr: String::from(""),
            n_players: 0,
            current_values: HashMap::new(),
        };
    }
}
