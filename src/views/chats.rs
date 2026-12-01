use crate::network::NetCommand;
use crate::NetworkBridge;
use dioxus::prelude::*;

#[component]
pub fn Chats() -> Element {
    let net = use_context::<NetworkBridge>();
    let mut messages = net.messages;

    let mut recipient = use_signal(String::new);
    let mut draft = use_signal(String::new);

    let send = move |_| {
        let text = draft().trim().to_string();
        let to = recipient().trim().to_string();
        if text.is_empty() || to.is_empty() {
            return;
        }
        if net
            .send_tx
            .send(NetCommand::SendMessage {
                to,
                text: text.clone(),
            })
            .is_ok()
        {
            messages.write().push(format!("Ja: {text}"));
            draft.set(String::new());
        }
    };

    rsx! {
        div { class: "chat-view",
            p { "Status: {(net.status)()}" }
            p { "Mój adres: {(net.my_address)()}" }

            input {
                placeholder: "Adres odbiorcy Nym",
                value: "{recipient}",
                oninput: move |e| recipient.set(e.value()),
            }

            div { class: "message-list",
                for m in messages() {
                    p { "{m}" }
                }
            }

            input {
                placeholder: "Napisz wiadomość...",
                value: "{draft}",
                oninput: move |e| draft.set(e.value()),
            }
            button { onclick: send, "Wyślij" }
        }
    }
}