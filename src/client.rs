pub mod domains;
pub mod infrastructure;
pub mod use_cases;

use log::info;
use std::sync::{Arc, Mutex};

use clap::Parser;
use tokio::time::{Duration, sleep};

use domains::machine_state::States;

use infrastructure::player_comm::grpc_impl::start_server;
use infrastructure::player_comm::player_comm::PlayerCommunicationService;

use crate::domains::player::MainPlayer;
use crate::infrastructure::player_comm::grpc_impl::GRPCPlayerCommClient;
use crate::use_cases::play_game;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Mode to run: "client" or "server"
    #[arg(long)]
    leader_or_player: String,
    last_three_digits: String,
}

#[tokio::main]
async fn main() {
    colog::init();
    let args = Args::parse();
    let mut is_leader = true;
    if args.leader_or_player == "player" {
        info!(" I am a player!! ");
        is_leader = false;
    }

    let main_player = Arc::new(Mutex::new(MainPlayer::default()));

    // Spawns a process that checks if is already in a game
    let main_player_read = Arc::clone(&main_player);
    tokio::spawn(async move {
        loop {
            // if his log games already reach 3 wins. Ends the program
            let n_confirmed_guesses = {
                let main_player_snapshot = main_player_read.lock().unwrap();
                main_player_snapshot.decided_numbers.len() as i32
            };
            info!("Currently have {} confirmed numbers", n_confirmed_guesses);
            if n_confirmed_guesses == 1 {
                std::process::exit(0);
            }

            sleep(Duration::from_secs(3)).await; // 1 seconds

            let (player_addr, name, cur_state) = {
                let s = main_player_read.lock().unwrap();
                (
                    s.game.leader_addr.clone(),
                    s.name.clone(),
                    s.machine_state.state.clone(),
                )
            };
            match cur_state {
                States::OnGame => {
                    let leader_conn_client = GRPCPlayerCommClient::new(player_addr);

                    play_game(is_leader, name, leader_conn_client).await;
                }
                // else tries to join a game
                States::WaitingForGame => {
                    info!("Waiting for a game!!!")
                }
            }
        }
    });

    let service = PlayerCommunicationService::new(main_player, is_leader);
    let addr = format!("[::1]:50{}", args.last_three_digits)
        .parse()
        .unwrap();
    start_server(addr, service).await
}
