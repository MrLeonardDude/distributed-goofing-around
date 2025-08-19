use std::sync::{Arc, Mutex};

use uuid::Uuid;

use crate::domains::player::MainPlayer;
use crate::infrastructure::distributed_goofing::game_information::Player;

// Will ask players"
// 1. To create a group
// 2. To play a game
// 3. To end a group
#[derive(Default)]
pub struct PlayerCommunicationService {
    pub players: Arc<Mutex<Vec<Player>>>,
    pub main_player: Arc<Mutex<MainPlayer>>,
    pub is_leader: bool,
}

impl PlayerCommunicationService {
    pub fn new(main_player: Arc<Mutex<MainPlayer>>, is_leader: bool) -> PlayerCommunicationService {
        PlayerCommunicationService {
            players: Arc::new(Mutex::new(Vec::new())),
            main_player: Arc::clone(&main_player),
            is_leader: is_leader,
        }
    }
}

pub trait PlayerCommClient {
    fn send_decision(
        &self,
        name: Uuid,
        decision: i32,
    ) -> impl std::future::Future<Output = bool> + Send;
}
