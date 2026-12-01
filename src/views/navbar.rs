use dioxus::prelude::*;
use dioxus_i18n::tid;
use crate::Chats;
const NAVBAR_CSS: Asset = asset!("/assets/styling/navbar.css");

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Chats,
    Contacts,
    Menu,
}

#[component]
pub fn Navbar() -> Element {
    let mut active_tab = use_signal(|| Tab::Chats);

    rsx! {
        document::Link { rel: "stylesheet", href: NAVBAR_CSS }

        div { class: "app-shell",
            div { class: "screen-area",
                match active_tab() {
                    Tab::Chats => rsx! {
                        Chats{}
                    },
                    Tab::Contacts => rsx! {
                        p { "Contacts" }
                    },
                    Tab::Menu => rsx! {
                        p { {{ tid!("settings") }} }
                    },
                }
            }

            nav {
                button {
                    class: if active_tab() == Tab::Chats { "nav-btn active" } else { "nav-btn" },
                    onclick: move |_| active_tab.set(Tab::Chats),
                    svg {
                        width: "20",
                        height: "20",
                        view_box: "0 0 24 24",
                        fill: "currentColor",
                        path {
                            d: "M2,22V4Q2,3.17 2.59,2.59T4,2H20q0.83,0 1.41,0.59T22,4V16q0,0.82-0.59,1.41T20,18H6L2,22Z"
                        }
                    }
                }
                button {
                    class: if active_tab() == Tab::Contacts { "nav-btn active" } else { "nav-btn" },
                    onclick: move |_| active_tab.set(Tab::Contacts),
                    svg {
                        width: "20",
                        height: "20",
                        view_box: "0 0 24 24",
                        fill: "currentColor",
                        path {
                            d: "M1,20V17.2q0-0.85 0.44-1.56q0.44-0.71 1.16-1.09q1.55-0.78 3.15-1.16T9,13t3.25,0.39t3.15,1.16q0.72,0.38 1.16,1.09T17,17.2V20H1Zm18,0V17q0-1.1-0.61-2.11q-0.61-1.01-1.74-1.74q1.27,0.15 2.4,0.51q1.13,0.36 2.1,0.89q0.9,0.5 1.38,1.11T23,17v3H19ZM6.18,10.83Q5,9.65 5,8T6.18,5.18T9,4t2.83,1.18T13,8t-1.17,2.82T9,12T6.18,10.83Zm11.65,0Q16.65,12 15,12q-0.27,0-0.7-0.06T13.6,11.8q0.67-0.8 1.04-1.78T15,8T14.64,5.97T13.6,4.2q0.35-0.13 0.7-0.16T15,4q1.65,0 2.82,1.18T19,8t-1.18,2.82Z"
                        }
                    }
                }
                button {
                    class: if active_tab() == Tab::Menu { "nav-btn active" } else { "nav-btn" },
                    onclick: move |_| active_tab.set(Tab::Menu),
                    svg {
                        width: "20",
                        height: "20",
                        view_box: "0 0 24 24",
                        fill: "currentColor",
                        path {
                            d: "M3,18V16H21v2H3Zm0-5V11H21v2H3ZM3,8V6H21V8H3Z"
                        }
                    }
                }
            }
        }
    }
}