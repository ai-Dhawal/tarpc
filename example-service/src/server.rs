use clap::Parser;
use futures::{future, prelude::*};
use rand::{
    distr::{Distribution, Uniform},
    rng,
};
use service::{World, init_tracing};
use std::{
    net::{IpAddr, Ipv6Addr, SocketAddr},
    time::Duration,
};
use tarpc::{
    context, server::{self, Channel, incoming::Incoming},
    tokio_serde::formats::Json,
};
use tokio::time;
#[derive(Parser)]
struct Flags {
    /// Sets the port number to listen on.
    #[clap(long)]
    port: u16,
}
#[derive(Clone)]
struct HelloServer(SocketAddr);
impl World for HelloServer {
    async fn hello(self, _: context::Context, name: String) -> String {
        panic!("STUB: not implemented");
    }
}
async fn spawn(fut: impl Future<Output = ()> + Send + 'static) {
    panic!("STUB: not implemented");
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let flags = Flags::parse();
    init_tracing("Tarpc Example Server")?;
    let server_addr = (IpAddr::V6(Ipv6Addr::LOCALHOST), flags.port);
    let mut listener = tarpc::serde_transport::tcp::listen(&server_addr, Json::default)
        .await?;
    tracing::info!("Listening on port {}", listener.local_addr().port());
    listener.config_mut().max_frame_length(usize::MAX);
    listener
        .filter_map(|r| future::ready(r.ok()))
        .map(server::BaseChannel::with_defaults)
        .max_channels_per_key(1, |t| t.transport().peer_addr().unwrap().ip())
        .map(|channel| {
            let server = HelloServer(channel.transport().peer_addr().unwrap());
            channel.execute(server.serve()).for_each(spawn)
        })
        .buffer_unordered(10)
        .for_each(|_| async {})
        .await;
    Ok(())
}
