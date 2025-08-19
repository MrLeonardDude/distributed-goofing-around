use log::{error, info};
use std::net::SocketAddr;
use uuid::Uuid;

use crate::infrastructure::{
    distributed_goofing::{
        Consensus, ConsensusConfirmation, Decision, DecisionConfirmation, GameInformation,
        JoinConfirmation, ResultScenarios,
        player_communication_client::PlayerCommunicationClient,
        player_communication_server::{PlayerCommunication, PlayerCommunicationServer},
    },
    player_comm::player_comm::PlayerCommClient,
};

use crate::{
    domains::machine_state::States,
    infrastructure::player_comm::player_comm::PlayerCommunicationService,
};

use tonic::{Request, Response, Status, transport::Server};

#[tonic::async_trait]
impl PlayerCommunication for PlayerCommunicationService {
    async fn send_decision(
        &self,
        request: Request<Decision>,
    ) -> Result<Response<DecisionConfirmation>, Status> {
        info!("[Send Decision] request {:?}", &request);
        let inner_request = request.into_inner();

        let mut result = ResultScenarios::Accepted.into();
        if !self.is_leader {
            result = ResultScenarios::Rejected.into();

            return Ok(Response::new(DecisionConfirmation { decision: result }));
        }

        let check_all_players_decided = {
            let mut result = false;
            match Uuid::parse_str(&inner_request.name) {
                Ok(res) => {
                    let mut main_player = self.main_player.lock().unwrap();
                    main_player
                        .game
                        .current_values
                        .insert(res, inner_request.result);

                    result = main_player.game.current_values.len() + 1
                        == self.players.lock().unwrap().len();
                }
                Err(error) => {
                    error!("Error on creating uuid {}", error);
                }
            }
            result
        };
        // check if everyone sent their decisions
        if !check_all_players_decided {
            return Ok(Response::new(DecisionConfirmation { decision: result }));
        }

        // if everyone sent decision, decide and send everyone the result
        // Currently the decision is just to send the last value received from Request
        let players = self.players.lock().unwrap().clone();
        for player in players {
            let client = PlayerCommunicationClient::connect(String::from(&player.addr));
            match client.await {
                Ok(mut client) => {
                    match client
                        .send_consensus(Request::new(Consensus {
                            result: inner_request.result,
                        }))
                        .await
                    {
                        Ok(_res) => {
                            info!("Sent consensus to other players")
                        }
                        Err(_err) => {
                            error!("Error on sending consensus")
                        }
                    }
                }
                Err(_err) => {
                    error!("Err found");
                }
            }
        }

        Ok(Response::new(DecisionConfirmation { decision: result }))
    }

    async fn join_game(
        &self,
        request: Request<GameInformation>,
    ) -> Result<Response<JoinConfirmation>, Status> {
        info!("[Join Game] request {:?}", &request);

        let mut main_player = self.main_player.lock().unwrap();
        if main_player.machine_state.state == States::OnGame {
            return Ok(Response::new(JoinConfirmation {
                confirmation: ResultScenarios::Rejected.into(),
            }));
        }

        let mut players = self.players.lock().unwrap();

        let game_information = request.into_inner();
        for player in game_information.players {
            players.push(player);
        }

        main_player.machine_state.state = States::OnGame;
        main_player.game.leader_addr = game_information.leader.unwrap().addr;

        Ok(Response::new(JoinConfirmation {
            confirmation: ResultScenarios::Accepted.into(),
        }))
    }

    async fn send_consensus(
        &self,
        request: Request<Consensus>,
    ) -> Result<Response<ConsensusConfirmation>, Status> {
        info!("[Send Consensus] request {:?}", &request);

        let mut main_player = self.main_player.lock().unwrap();
        if main_player.machine_state.state == States::WaitingForGame {
            return Ok(Response::new(ConsensusConfirmation {
                consensus: ResultScenarios::Rejected.into(),
            }));
        }
        let mut players = self.players.lock().unwrap();
        *players = Vec::new();

        main_player.machine_state.state = States::WaitingForGame;

        main_player
            .decided_numbers
            .push(request.into_inner().result);

        // Accept the consesus and end the game
        Ok(Response::new(ConsensusConfirmation {
            consensus: ResultScenarios::Accepted.into(),
        }))
    }
}

pub async fn start_server(addr: SocketAddr, service: PlayerCommunicationService) {
    match Server::builder()
        .add_service(PlayerCommunicationServer::new(service))
        .serve(addr)
        .await
    {
        Ok(_res) => {
            info!("Server running on {}", addr);
        }
        Err(err) => {
            info!("Error on running server {}", err);
        }
    }
}

pub struct GRPCPlayerCommClient {
    player_addr: String,
}

impl PlayerCommClient for GRPCPlayerCommClient {
    async fn send_decision(&self, name: Uuid, decision: i32) -> bool {
        match PlayerCommunicationClient::connect(self.player_addr.clone()).await {
            Ok(mut client) => match client
                .send_decision(Decision {
                    name: String::from(name),
                    result: decision,
                })
                .await
            {
                Ok(_res) => {
                    return true;
                }
                Err(_error) => return false,
            },
            Err(_error) => {
                return false;
            }
        }
    }
}

impl GRPCPlayerCommClient {
    pub fn new(player_addr: String) -> Self {
        return GRPCPlayerCommClient {
            player_addr: player_addr,
        };
    }
}
