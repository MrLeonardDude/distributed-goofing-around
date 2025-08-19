#[derive(Debug, PartialEq, Eq, Clone)]
pub enum States {
    WaitingForGame,
    OnGame,
}

pub struct MachineState {
    pub state: States,
}

impl Default for MachineState {
    fn default() -> MachineState {
        MachineState {
            state: States::WaitingForGame,
        }
    }
}
