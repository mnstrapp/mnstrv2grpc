use tonic_reflection::server::Builder;
use tonic::transport::Server;

use crate::proto::{
    session_service_server::SessionServiceServer,
};

pub mod proto {
    tonic::include_proto!("mnstrv2");
}

mod database;
mod models;
mod services;
mod utils;

const FILE_DESCRIPTOR_SET: &[u8] = tonic::include_file_descriptor_set!("descriptor");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "0.0.0.0:8000".parse().unwrap();
    let session_service =
        SessionServiceServer::new(services::sessions::SessionServiceImpl::default());
        let reflection_service = Builder::configure()
        .register_encoded_file_descriptor_set(FILE_DESCRIPTOR_SET)
        .build_v1()
        .expect("reflection service could not build");

    println!("Server is running on {}", addr);
    
    Server::builder()
        .add_service(session_service)
        .add_service(reflection_service)
        .serve(addr)
        .await?;
    Ok(())
}
