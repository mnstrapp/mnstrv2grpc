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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "0.0.0.0:8000".parse().unwrap();
    let session_service =
        SessionServiceServer::new(services::sessions::SessionServiceImpl::default());
    println!("Server is running on {}", addr);
    Server::builder()
        .add_service(session_service)
        .serve(addr)
        .await?;
    Ok(())
}
