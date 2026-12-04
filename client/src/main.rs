mod discord_client;
mod error;
mod gemini_client;
mod gemini_dtos;
mod snark;
mod tldr;

use crate::discord_client::{delete_message, update_message};
use crate::tldr::tldr;
use pog_common::DiscordMessage;
use std::sync::Arc;
use tokio::sync::Mutex;

pub(crate) async fn payload_router(message: DiscordMessage) -> Result<(), error::Error> {
    match message {
        DiscordMessage::Delete(delete) => delete_message(delete).await?,
        DiscordMessage::Update(update) => update_message(update).await?,
        DiscordMessage::TlDr(message) => tldr(message).await?,
        DiscordMessage::Create(_) => {}
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    let state = GcpState::default();
    let state_copy = state.clone();
    tokio::spawn(async move {
        loop {
            let mut messages = state_copy.messages.lock().await;
            for message in messages.drain(..) {
                let name = format!("{:?}", message);
                match payload_router(message).await {
                    Ok(_) => {
                        println!("processed message: {}", name)
                    }
                    Err(err) => {
                        println!("failure: {:#?}\nprocessing: {}", err, name);
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    });
    let router = axum::Router::new()
        .route("/call", axum::routing::post(post_handler))
        .with_state(state);
    println!(
        "started at {}",
        chrono::Local::now().format("%Y-%m-%dT%H:%M:%S")
    );
    let listener = tokio::net::TcpListener::bind("0.0.0.0:80").await.unwrap();
    axum::serve(listener, router).await.unwrap();
}

pub async fn post_handler(
    axum::extract::State(state): axum::extract::State<GcpState>,
    axum::extract::Json(message): axum::extract::Json<DiscordMessage>,
) -> axum::response::Response {
    state.message(message).await;
    axum::response::IntoResponse::into_response(axum::http::StatusCode::OK)
}

#[derive(Clone, Default)]
pub struct GcpState {
    messages: Arc<Mutex<Vec<DiscordMessage>>>,
}

impl GcpState {
    pub async fn message(&self, message: DiscordMessage) {
        println!("store message for processing: {:?}", message);
        self.messages.lock().await.push(message);
    }
}
