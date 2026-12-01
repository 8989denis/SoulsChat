use futures::StreamExt;
use nym_sdk::mixnet::{MixnetClientBuilder, MixnetMessageSender, Recipient, StoragePaths};
use std::path::PathBuf;
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum NetCommand {
    SendMessage { to: String, text: String },
}

#[derive(Debug, Clone)]
pub enum NetEvent {
    MyAddress(String),
    IncomingMessage { text: String },
    Status(String),
}

pub async fn run_nym_backend(
    storage_dir: PathBuf,
    mut cmd_rx: mpsc::UnboundedReceiver<NetCommand>,
    event_tx: mpsc::UnboundedSender<NetEvent>,
) {
    let _ = event_tx.send(NetEvent::Status("Przygotowywanie magazynu...".into()));

    if let Err(e) = std::fs::create_dir_all(&storage_dir) {
        let _ = event_tx.send(NetEvent::Status(format!("Błąd tworzenia katalogu: {e}")));
        return;
    }

    let storage_paths = match StoragePaths::new_from_dir(&storage_dir) {
        Ok(paths) => paths,
        Err(e) => {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd StoragePaths: {e}")));
            return;
        }
    };

    let _ = event_tx.send(NetEvent::Status("Budowanie klienta Nym...".into()));

    let builder = match MixnetClientBuilder::new_with_default_storage(storage_paths).await {
        Ok(b) => b,
        Err(e) => {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd magazynu klienta: {e}")));
            return;
        }
    };

    let disconnected_client = match builder.build() {
        Ok(c) => c,
        Err(e) => {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd budowy klienta: {e}")));
            return;
        }
    };

    let _ = event_tx.send(NetEvent::Status("Łączenie z mixnetem...".into()));

    let mut client = match disconnected_client.connect_to_mixnet().await {
        Ok(c) => c,
        Err(e) => {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd połączenia z mixnetem: {e}")));
            return;
        }
    };

    let _ = event_tx.send(NetEvent::MyAddress(client.nym_address().to_string()));
    let _ = event_tx.send(NetEvent::Status("Połączono".into()));

    loop {
        tokio::select! {
            Some(msg) = client.next() => {
                if let Ok(text) = String::from_utf8(msg.message) {
                    let _ = event_tx.send(NetEvent::IncomingMessage { text });
                }
            }

            Some(cmd) = cmd_rx.recv() => {
                match cmd {
                    NetCommand::SendMessage { to, text } => {
                        if let Ok(recipient) = to.trim().parse::<Recipient>() {
                            let _ = client
                                .send_plain_message(recipient, text.into_bytes())
                                .await;
                        } else {
                            let _ = event_tx.send(NetEvent::Status("Niepoprawny adres odbiorcy".into()));
                        }
                    }
                }
            }
        }
    }
}