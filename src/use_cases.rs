use log::info;
use uuid::Uuid;

use crate::infrastructure::player_comm::player_comm::PlayerCommClient;

// Decide on a number and send to leader
pub async fn play_game(is_leader: bool, name: Uuid, leader_conn_client: impl PlayerCommClient) {
    info!("On a game!!!");
    if is_leader {
        return;
    }

    info!("Getting leader addr");
    let decision = 133;
    leader_conn_client.send_decision(name, decision).await;
}
