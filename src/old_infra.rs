// Here we will put any networking strategies or things that are not associated with the Clients
// and their desire to reach Consensus with their favourite number

use tonic::{Request, Response, Status, transport::Server};

use distributed_goofing::{
    Consensus, ConsensusConfirmation, Decision, DecisionConfirmation, GameInformation,
    JoinConfirmation, ResultScenarios,
    game_information::Player,
    player_communication_client::PlayerCommunicationClient,
    player_communication_server::{PlayerCommunication, PlayerCommunicationServer},
};
