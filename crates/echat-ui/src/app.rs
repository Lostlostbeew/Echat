#[cfg(not(target_arch = "wasm32"))]
use crate::updater::{self, UpdateCheck};
use echat_core::{Conversation, ConversationFilter, Message};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
    px, rgb,
};

const CANVAS: u32 = 0x141414;
const SIDEBAR: u32 = 0x1b1b1b;
const PANEL: u32 = 0x222222;
const PANEL_RAISED: u32 = 0x2b2b2b;
const BORDER: u32 = 0x363636;
const TEXT: u32 = 0xf0f0f0;
const MUTED: u32 = 0xa0a0a0;
const ACCENT: u32 = 0xd1d1d1;
const RELEASES_URL: &str = "https://github.com/Lostlostbeew/Echat/releases/latest";

enum UpdateState {
    Idle,
    #[cfg(not(target_arch = "wasm32"))]
    Checking,
    #[cfg(not(target_arch = "wasm32"))]
    UpToDate(String),
    #[cfg(not(target_arch = "wasm32"))]
    Available {
        version: String,
        download_url: String,
    },
    #[cfg(not(target_arch = "wasm32"))]
    Failed(String),
    #[cfg(target_arch = "wasm32")]
    Web,
}

pub struct ChatApp {
    conversations: Vec<Conversation>,
    selected: usize,
    filter: ConversationFilter,
    query: String,
    search: Entity<InputState>,
    composer: Entity<InputState>,
    update_state: UpdateState,
    _subscriptions: Vec<Subscription>,
}

impl ChatApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Cari percakapan"));
        let composer = cx.new(|cx| InputState::new(window, cx).placeholder("Tulis pesan..."));

        let search_subscription = cx.subscribe_in(&search, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string();
                cx.notify();
            }
        });
        let composer_subscription =
            cx.subscribe_in(&composer, window, |this, state, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.send_message(state.read(cx).value().to_string(), window, cx);
                }
            });

        Self {
            conversations: Conversation::sample_data(),
            selected: 0,
            filter: ConversationFilter::All,
            query: String::new(),
            search,
            composer,
            update_state: UpdateState::Idle,
            _subscriptions: vec![search_subscription, composer_subscription],
        }
    }

    fn check_updates(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_arch = "wasm32")]
        {
            self.update_state = UpdateState::Web;
            cx.notify();
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.update_state = UpdateState::Checking;
            cx.notify();

            let client = cx.http_client();
            let task = cx.spawn(async move |this, cx| {
                let result = updater::check_for_update(client).await;
                let update = match result {
                    Ok(UpdateCheck::UpToDate { version }) => UpdateState::UpToDate(version),
                    Ok(UpdateCheck::Available {
                        version,
                        download_url,
                    }) => UpdateState::Available {
                        version,
                        download_url,
                    },
                    Err(error) => UpdateState::Failed(error),
                };

                if this
                    .update(cx, |this, cx| {
                        this.update_state = update;
                        cx.notify();
                    })
                    .is_err()
                {
                    eprintln!("Update check finished after the Echat window closed.");
                }
            });
            task.detach();
        }
    }

    fn update_banner(&self) -> impl IntoElement {
        let mut banner = div()
            .mx_7()
            .mt_3()
            .px_4()
            .py_3()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .rounded_lg()
            .bg(rgb(PANEL))
            .border_1()
            .border_color(rgb(BORDER));

        match &self.update_state {
            UpdateState::Idle => {}
            #[cfg(not(target_arch = "wasm32"))]
            UpdateState::Checking => {
                banner = banner.child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child("Memeriksa versi terbaru di GitHub..."),
                );
            }
            #[cfg(not(target_arch = "wasm32"))]
            UpdateState::UpToDate(version) => {
                banner = banner.child(
                    div()
                        .text_sm()
                        .text_color(rgb(TEXT))
                        .child(format!("Echat {version} sudah versi terbaru.")),
                );
            }
            #[cfg(not(target_arch = "wasm32"))]
            UpdateState::Available {
                version,
                download_url,
            } => {
                let download_url = download_url.clone();
                banner = banner
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .text_color(rgb(TEXT))
                            .child(format!(
                                "Echat {version} tersedia. Unduh paket untuk perangkat ini."
                            )),
                    )
                    .child(
                        Button::new("download-update")
                            .label("Unduh pembaruan")
                            .on_click(move |_, _, cx| cx.open_url(&download_url)),
                    );
            }
            #[cfg(not(target_arch = "wasm32"))]
            UpdateState::Failed(error) => {
                banner = banner.child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child(format!("Pengecekan pembaruan gagal: {error}")),
                );
            }
            #[cfg(target_arch = "wasm32")]
            UpdateState::Web => {
                banner = banner.child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child("Versi web diperbarui saat situs dideploy; muat ulang halaman."),
                );
            }
        }

        banner
    }

    fn send_message(&mut self, body: String, window: &mut Window, cx: &mut Context<Self>) {
        if !self.conversations[self.selected].send_message(&body, "sekarang") {
            return;
        }

        self.composer
            .update(cx, |input, cx| input.clean(window, cx));
        cx.notify();
    }

    fn filtered_indices(&self) -> Vec<usize> {
        self.conversations
            .iter()
            .enumerate()
            .filter_map(|(index, conversation)| {
                conversation
                    .matches_filter(self.filter, &self.query)
                    .then_some(index)
            })
            .collect()
    }

    fn contact_row(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let conversation = &self.conversations[index];
        let selected = self.selected == index;
        let row_bg = if selected { PANEL_RAISED } else { SIDEBAR };
        let initials = conversation.initials;
        let color = conversation.color;
        let name = conversation.name;
        let preview = conversation.preview;
        let time = conversation.time;
        let unread = conversation.unread;

        div()
            .id(SharedString::from(format!("conversation-{index}")))
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_3()
            .rounded_lg()
            .bg(rgb(row_bg))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = index;
                if let Some(conversation) = this.conversations.get_mut(index) {
                    conversation.unread = 0;
                }
                cx.notify();
            }))
            .child(
                div()
                    .size(px(42.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(rgb(color))
                    .text_color(rgb(0x1b1b1b))
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child(initials),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .gap_1()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_color(rgb(TEXT)).text_sm().child(name))
                            .child(div().text_color(rgb(MUTED)).text_xs().child(time)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_color(rgb(MUTED))
                                    .text_xs()
                                    .overflow_hidden()
                                    .child(preview),
                            )
                            .when(unread > 0, |this| {
                                this.child(
                                    div()
                                        .min_w(px(18.))
                                        .h(px(18.))
                                        .px_1()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_full()
                                        .bg(rgb(ACCENT))
                                        .text_color(rgb(0x1b1b1b))
                                        .text_xs()
                                        .child(unread.to_string()),
                                )
                            }),
                    ),
            )
    }

    fn message_bubble(message: &Message) -> impl IntoElement {
        let outgoing = message.outgoing;
        let background = if outgoing { 0x343434 } else { PANEL_RAISED };
        let row = if outgoing {
            div().flex().justify_end()
        } else {
            div().flex().justify_start()
        };
        row.child(
            div()
                .max_w(px(520.))
                .px_4()
                .py_3()
                .rounded_lg()
                .bg(rgb(background))
                .text_color(rgb(TEXT))
                .child(div().text_sm().child(message.body.clone()))
                .child(
                    div()
                        .mt_2()
                        .text_right()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child(message.time),
                ),
        )
    }

    fn filter_button(
        &self,
        label: &'static str,
        filter: ConversationFilter,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.filter == filter;
        div()
            .id(SharedString::from(format!("filter-{label}")))
            .px_3()
            .py_2()
            .rounded_md()
            .cursor_pointer()
            .bg(rgb(if active { PANEL_RAISED } else { SIDEBAR }))
            .text_color(rgb(if active { TEXT } else { MUTED }))
            .text_xs()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.filter = filter;
                cx.notify();
            }))
            .child(label)
    }

    fn settings_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("settings-button")
            .w(px(56.))
            .py_3()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .bg(rgb(PANEL_RAISED))
            .text_color(rgb(ACCENT))
            .text_xs()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, window, cx| {
                this.check_updates(cx);
                window.open_dialog(cx, |dialog, _, _| {
                    dialog.title("Pengaturan").child(
                        div()
                            .w(px(440.))
                            .flex()
                            .flex_col()
                            .gap_5()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .text_color(rgb(TEXT))
                                            .child("Aplikasi"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(rgb(MUTED))
                                            .child(format!(
                                                "Echat versi {}",
                                                env!("CARGO_PKG_VERSION")
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .text_color(rgb(TEXT))
                                            .child("Pembaruan aplikasi"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(rgb(MUTED))
                                            .child(if cfg!(target_arch = "wasm32") {
                                                "Echat web mengikuti versi yang dideploy. Muat ulang halaman untuk mengambil versi terbaru."
                                            } else {
                                                "Echat memeriksa rilis GitHub terbaru saat pengaturan dibuka. Jika ada versi baru, unduh paket perangkat ini lalu pasang ulang."
                                            }),
                                    )
                                    .child(
                                        Button::new("open-releases")
                                            .label("Buka halaman rilis")
                                            .on_click(|_, _, cx| {
                                                cx.open_url(RELEASES_URL);
                                            }),
                                    ),
                            ),
                    )
                });
            }))
            .child("SET")
    }
}

impl Render for ChatApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = &self.conversations[self.selected];
        let name = selected.name;
        let initials = selected.initials;
        let color = selected.color;
        let status = selected.status;
        let messages = selected.messages.clone();
        let indices = self.filtered_indices();
        let empty = indices.is_empty();
        let contact_rows = indices
            .into_iter()
            .map(|index| self.contact_row(index, cx).into_any_element())
            .collect::<Vec<_>>();

        div()
            .size_full()
            .flex()
            .bg(rgb(CANVAS))
            .text_color(rgb(TEXT))
            .child(
                div()
                    .w(px(72.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .py_5()
                    .bg(rgb(CANVAS))
                    .border_r_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .size(px(40.))
                            .mb_4()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_lg()
                            .bg(rgb(ACCENT))
                            .text_color(rgb(0x1b1b1b))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .child("e."),
                    )
                    .child(rail_item("CHAT", true))
                    .child(rail_item("ORANG", false))
                    .child(rail_item("ARSIP", false))
                    .child(div().flex_1())
                    .child(self.settings_button(cx)),
            )
            .child(
                div()
                    .w(px(338.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(rgb(SIDEBAR))
                    .border_r_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .px_5()
                            .pt_6()
                            .pb_4()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .child("Pesan"),
                                    )
                                    .child(
                                        div()
                                            .size(px(32.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded_md()
                                            .bg(rgb(PANEL_RAISED))
                                            .text_color(rgb(ACCENT))
                                            .child("+"),
                                    ),
                            )
                            .child(
                                div()
                                    .mt_4()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(PANEL))
                                    .child(Input::new(&self.search).appearance(false)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .mt_3()
                                    .child(self.filter_button("Semua", ConversationFilter::All, cx))
                                    .child(self.filter_button(
                                        "Belum dibaca",
                                        ConversationFilter::Unread,
                                        cx,
                                    ))
                                    .child(self.filter_button(
                                        "Grup",
                                        ConversationFilter::Groups,
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .px_3()
                            .children(contact_rows)
                            .when(empty, |this| {
                                this.child(
                                    div()
                                        .px_3()
                                        .py_8()
                                        .text_center()
                                        .text_sm()
                                        .text_color(rgb(MUTED))
                                        .child("Percakapan tidak ditemukan"),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .h_full()
                    .bg(rgb(CANVAS))
                    .child(
                        div()
                            .h(px(76.))
                            .px_7()
                            .flex()
                            .items_center()
                            .justify_between()
                            .border_b_1()
                            .border_color(rgb(BORDER))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .size(px(42.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded_full()
                                            .bg(rgb(color))
                                            .text_color(rgb(0x1b1b1b))
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .child(initials),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_color(rgb(TEXT))
                                                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                                                    .child(name),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(MUTED))
                                                    .child(status),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(header_action("Cari"))
                                    .child(header_action("Telepon"))
                                    .child(header_action("Info")),
                            ),
                    )
                    .when(!matches!(&self.update_state, UpdateState::Idle), |this| {
                        this.child(self.update_banner())
                    })
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .gap_3()
                            .px_7()
                            .py_6()
                            .children(messages.iter().map(Self::message_bubble)),
                    )
                    .child(
                        div().px_7().pb_6().child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .px_4()
                                .py_2()
                                .rounded_lg()
                                .bg(rgb(PANEL))
                                .border_1()
                                .border_color(rgb(BORDER))
                                .child(
                                    div()
                                        .size(px(34.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_md()
                                        .text_color(rgb(MUTED))
                                        .child("+"),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .child(Input::new(&self.composer).appearance(false)),
                                )
                                .child(
                                    div()
                                        .px_4()
                                        .py_2()
                                        .rounded_md()
                                        .bg(rgb(ACCENT))
                                        .text_color(rgb(0x1b1b1b))
                                        .text_sm()
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .cursor_pointer()
                                        .id("send-message")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let body = this.composer.read(cx).value().to_string();
                                            this.send_message(body, window, cx);
                                        }))
                                        .child("Kirim"),
                                ),
                        ),
                    ),
            )
    }
}

fn rail_item(label: &'static str, active: bool) -> impl IntoElement {
    div()
        .w(px(56.))
        .py_3()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .bg(rgb(if active { PANEL_RAISED } else { CANVAS }))
        .text_color(rgb(if active { TEXT } else { MUTED }))
        .text_xs()
        .child(label)
}

fn header_action(label: &'static str) -> impl IntoElement {
    div()
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(PANEL))
        .text_color(rgb(MUTED))
        .text_xs()
        .child(label)
}
