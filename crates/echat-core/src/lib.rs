#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConversationKind {
    Direct,
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub body: String,
    pub time: &'static str,
    pub outgoing: bool,
}

impl Message {
    fn new(body: impl Into<String>, time: &'static str, outgoing: bool) -> Self {
        Self {
            body: body.into(),
            time,
            outgoing,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conversation {
    pub name: &'static str,
    pub initials: &'static str,
    pub color: u32,
    pub status: &'static str,
    pub preview: &'static str,
    pub time: &'static str,
    pub unread: u8,
    pub favorite: bool,
    pub kind: ConversationKind,
    pub messages: Vec<Message>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConversationFilter {
    #[default]
    All,
    Unread,
    Groups,
}

impl Conversation {
    pub fn send_message(&mut self, body: &str, time: &'static str) -> bool {
        let body = body.trim();
        if body.is_empty() {
            return false;
        }

        self.messages.push(Message::new(body, time, true));
        self.preview = "Pesan terkirim";
        self.time = time;
        true
    }

    pub fn matches_filter(&self, filter: ConversationFilter, query: &str) -> bool {
        let matches_filter = match filter {
            ConversationFilter::All => true,
            ConversationFilter::Unread => self.unread > 0,
            ConversationFilter::Groups => self.kind == ConversationKind::Group,
        };
        matches_filter && self.name.to_lowercase().contains(&query.to_lowercase())
    }

    pub fn sample_data() -> Vec<Self> {
        vec![
            Self {
                name: "Nadia Putri",
                initials: "NP",
                color: 0x777777,
                status: "online",
                preview: "Nanti aku kirim detailnya ya",
                time: "09.41",
                unread: 2,
                favorite: true,
                kind: ConversationKind::Direct,
                messages: vec![
                    Message::new(
                        "Pagi! Sudah sempat lihat draft yang kemarin?",
                        "09.32",
                        false,
                    ),
                    Message::new(
                        "Sudah, aku suka arahnya. Bagian warna tinggal kita rapikan sedikit.",
                        "09.35",
                        true,
                    ),
                    Message::new("Setuju. Aku update setelah standup.", "09.37", false),
                    Message::new("Nanti aku kirim detailnya ya", "09.41", false),
                ],
            },
            Self {
                name: "Tim Produk",
                initials: "TP",
                color: 0x858585,
                status: "5 anggota",
                preview: "Raka: sudah aku push ke staging",
                time: "09.28",
                unread: 4,
                favorite: true,
                kind: ConversationKind::Group,
                messages: vec![
                    Message::new("Daily singkat jam 10, ya.", "09.14", false),
                    Message::new("Siap, aku bawa update onboarding.", "09.19", true),
                    Message::new("sudah aku push ke staging", "09.28", false),
                ],
            },
            Self {
                name: "Dimas Ardi",
                initials: "DA",
                color: 0x696969,
                status: "terakhir dilihat 08.56",
                preview: "Makasih banyak!",
                time: "08.56",
                unread: 0,
                favorite: false,
                kind: ConversationKind::Direct,
                messages: vec![
                    Message::new("File catatan rapat sudah aku share.", "08.48", true),
                    Message::new("Makasih banyak!", "08.56", false),
                ],
            },
            Self {
                name: "Keluarga",
                initials: "KL",
                color: 0x747474,
                status: "8 anggota",
                preview: "Ibu: Minggu makan siang di rumah",
                time: "Kemarin",
                unread: 0,
                favorite: false,
                kind: ConversationKind::Group,
                messages: vec![
                    Message::new("Minggu makan siang di rumah", "Kemarin", false),
                    Message::new("Aku usahakan datang lebih awal.", "Kemarin", true),
                ],
            },
            Self {
                name: "Mira Santoso",
                initials: "MS",
                color: 0x929292,
                status: "online",
                preview: "Voice note · 0:18",
                time: "Kemarin",
                unread: 0,
                favorite: false,
                kind: ConversationKind::Direct,
                messages: vec![Message::new("Voice note · 0:18", "Kemarin", false)],
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::{Conversation, ConversationFilter};

    #[test]
    fn filters_unread_and_group_conversations() {
        let conversations = Conversation::sample_data();

        assert_eq!(
            conversations
                .iter()
                .filter(|chat| chat.matches_filter(ConversationFilter::Unread, ""))
                .count(),
            2
        );
        assert_eq!(
            conversations
                .iter()
                .filter(|chat| chat.matches_filter(ConversationFilter::Groups, ""))
                .count(),
            2
        );
    }

    #[test]
    fn search_is_case_insensitive_and_composes_with_filter() {
        let conversations = Conversation::sample_data();

        assert!(conversations[0].matches_filter(ConversationFilter::All, "nadia"));
        assert!(!conversations[0].matches_filter(ConversationFilter::Groups, "nadia"));
        assert!(conversations[1].matches_filter(ConversationFilter::Groups, "produk"));
    }

    #[test]
    fn sending_trims_text_and_rejects_empty_messages() {
        let mut conversation = Conversation::sample_data().remove(0);
        let original_count = conversation.messages.len();

        assert!(!conversation.send_message(" \n ", "sekarang"));
        assert_eq!(conversation.messages.len(), original_count);

        assert!(conversation.send_message("  Halo!  ", "sekarang"));
        let sent = conversation
            .messages
            .last()
            .expect("message should be appended");
        assert_eq!(sent.body, "Halo!");
        assert!(sent.outgoing);
        assert_eq!(conversation.preview, "Pesan terkirim");
        assert_eq!(conversation.time, "sekarang");
    }
}
