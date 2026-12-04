use crate::discord_client::DiscordClient;
use pog_common::{discord_headers, Authorization, DeleteMessage, DiscordMessage};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::error::Error;

#[derive(Debug, Clone)]
pub struct GcpDefaultDiscordClient {
    authorization: Authorization,
    messages: Arc<Mutex<Vec<DiscordMessage>>>,
}

impl GcpDefaultDiscordClient {
    pub async fn start(self) {
        loop {
            let mut messages = self.messages.lock().await;
            for message in messages.drain(..) {
                self.send(message).await;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }
}

impl GcpDefaultDiscordClient {
    pub async fn new(application_id: String, application_token: String) -> Self {
        let authorization = Authorization {
            application_id,
            application_token,
        };
        Self {
            authorization,
            messages: Arc::new(Default::default()),
        }
    }
    async fn queue(&self, message: DiscordMessage) {
        self.messages.lock().await.push(message);
    }

    async fn send(&self, message: DiscordMessage) {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            "Content-Type",
            "application/json; charset=UTF-8".parse().unwrap(),
        );
        let delete_message = match &message {
            DiscordMessage::Delete(delete_message) => delete_message,
            _ => {
                println!("Processing unexpected message: {:?}", message);
                return;
            }
        };
        crate::application::app::counter("delete_discord_message");
        match reqwest::Client::new()
            .delete(delete_message.url())
            .headers(discord_headers(&self.authorization))
            .send()
            .await
        {
            Ok(_) => {}
            Err(err) => {
                println!("ERROR calling Discord: {}", err);
            }
        }
    }
}

impl DiscordClient for GcpDefaultDiscordClient {
    async fn delete_message(&self, message_id: &str, request_token: &str) -> Result<(), Error> {
        let message = DiscordMessage::Delete(DeleteMessage {
            authorization: self.authorization.clone(),
            message_id: message_id.to_string(),
            request_token: request_token.to_string(),
        });
        self.queue(message).await;
        Ok(())
    }
}
