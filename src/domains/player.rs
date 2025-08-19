use crate::domains::{game::Game, machine_state::MachineState};

use uuid::Uuid;

#[derive(Default)]
pub struct ConfirmedFavouriteNumbers {
    pub numbers: Vec<i32>,
}

pub struct MainPlayer {
    pub machine_state: MachineState,
    pub game: Game,
    pub decided_numbers: Vec<i32>,
    pub name: Uuid,
}

impl Default for MainPlayer {
    fn default() -> Self {
        return MainPlayer {
            machine_state: MachineState::default(),
            game: Game::default(),
            decided_numbers: Vec::new(),
            name: Uuid::new_v4(),
        };
    }
}
