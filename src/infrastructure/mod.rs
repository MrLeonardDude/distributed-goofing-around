pub mod player_comm;

pub mod service_comm;

pub mod distributed_goofing {
    tonic::include_proto!("distributedgoofing");
}
