use dioxus::prelude::*;
use dioxus_i18n::prelude::*;
use include_dir::{include_dir, Dir};
use sys_locale::get_locale;
use tokio::sync::mpsc;
use std::path::PathBuf;
use views::{Chats, Navbar};

mod components;
mod network;
mod views;

use network::{run_nym_backend, NetCommand, NetEvent};

#[derive(Clone)]
pub struct NetworkBridge {
    pub send_tx: mpsc::UnboundedSender<NetCommand>,
    pub my_address: Signal<String>,
    pub status: Signal<String>,
    pub messages: Signal<Vec<String>>,
}

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
        #[route("/")]
        Chats {},
}

static LOCALES: Dir = include_dir!("$CARGO_MANIFEST_DIR/locales");

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(app);
}

#[component]
fn app() -> Element {
    use_init_i18n(|| {
        let system_lang = get_locale()
            .and_then(|l| l.parse().ok())
            .unwrap_or_else(|| "en-US".parse().unwrap());

        let mut config = I18nConfig::new(system_lang)
            .with_fallback("en-US".parse().unwrap());

        for file in LOCALES.files() {
            if let (Some(stem), Some(content)) = (file.path().file_stem(), file.contents_utf8()) {
                if let Ok(lang) = stem.to_string_lossy().parse() {
                    config = config.with_locale((lang, content));
                }
            }
        }

        config
    });

    let my_address = use_signal(|| String::from("..."));
    let status = use_signal(|| String::from("Start..."));
    let messages = use_signal(Vec::<String>::new);

    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<NetCommand>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<NetEvent>();

    use_hook({
        let mut my_address = my_address;
        let mut status = status;
        let mut messages = messages;
        move || {
            let storage_dir = PathBuf::from("./data/nym-default");

            std::thread::spawn(move || {
                let rt = tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                    .expect("Nie udało się utworzyć Tokio runtime");

                rt.block_on(run_nym_backend(storage_dir, cmd_rx, event_tx));
            });

            spawn(async move {
                while let Some(ev) = event_rx.recv().await {
                    match ev {
                        NetEvent::MyAddress(addr) => my_address.set(addr),
                        NetEvent::Status(s) => status.set(s),
                        NetEvent::IncomingMessage { text } => {
                            messages.write().push(format!("On/Ona: {text}"));
                        }
                    }
                }
            });
        }
    });

    use_context_provider(|| NetworkBridge {
        send_tx: cmd_tx,
        my_address,
        status,
        messages,
    });

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        Router::<Route> {}
    }
}