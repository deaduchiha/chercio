use draft_core::{CHAMPIONS, Champion, Draft, NO_BANS, Recommendation, Role, Sample};

fn normalize_query(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn champion_keywords(c: &Champion) -> Vec<&'static str> {
    let mut kws = Vec::new();
    for tag in c.tags {
        match *tag {
            "Fighter" => kws.extend(["fighter", "bruiser"]),
            "Mage" => kws.extend(["mage", "ap"]),
            "Marksman" => kws.extend(["marksman", "adc"]),
            "Tank" => kws.push("tank"),
            "Support" => kws.extend(["support", "sup"]),
            "Assassin" => kws.push("assassin"),
            _ => (),
        }
    }
    const ROLE_KWS: [&[&str]; 5] = [
        &["top"],
        &["jungle", "jg"],
        &["mid", "middle"],
        &["bot", "bottom", "adc"],
        &["support", "sup"],
    ];
    for (idx, role_kws) in ROLE_KWS.iter().enumerate() {
        if c.rates[idx] > 0 {
            kws.extend(role_kws.iter().copied());
        }
    }
    kws
}

pub fn filter_champions(query: &str) -> Vec<usize> {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(normalize_query)
        .filter(|t| !t.is_empty())
        .collect();
    if tokens.is_empty() {
        return (0..CHAMPIONS.len()).collect();
    }
    let full = normalize_query(query);
    let mut matched = Vec::new();
    for (id, c) in CHAMPIONS.iter().enumerate() {
        let en = normalize_query(c.en);
        let mut worst_tier = 0u8;
        let mut all_match = true;
        let mut kws: Option<Vec<&'static str>> = None;
        for tok in &tokens {
            let tier = if en.starts_with(tok) {
                0
            } else if en.contains(tok) {
                1
            } else if tok.chars().count() >= 2 {
                let list = kws.get_or_insert_with(|| champion_keywords(c));
                if list.iter().any(|kw| kw.starts_with(tok)) {
                    2
                } else {
                    all_match = false;
                    break;
                }
            } else {
                all_match = false;
                break;
            };
            worst_tier = worst_tier.max(tier);
        }
        if !all_match {
            continue;
        }
        let rank = if en.starts_with(&full) { 0 } else { worst_tier };
        matched.push((rank, id));
    }
    matched.sort_unstable();
    matched.into_iter().map(|(_, id)| id).collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open(usize),
    Pick(Option<usize>),
    Cancel,
    Clear,
    Reset,
    Side,
    SetTheme(ThemeMode),
    Settings,
    Expand(usize),
    Resize,
    Select(Role),
    Undo,
    Accept(usize),
}

pub struct Board {
    pub role: Role,
    pub sample: Option<Sample>,
    pub draft: Draft,
    pub blue: bool,
    pub theme: ThemeMode,
    pub settings: bool,
    pub choices: Vec<Recommendation>,
    pub editing: Option<usize>,
    pub expanded: Option<usize>,
    pub rejected: bool,
    history: std::collections::VecDeque<Draft>,
}

impl Board {
    pub fn new(theme: ThemeMode, sample: Option<Sample>) -> Self {
        let draft = Draft::example();
        let role = Role::Bottom;
        let choices = draft.recommend(true, role, &NO_BANS, sample.as_ref());
        Self {
            draft,
            role,
            sample,
            blue: true,
            theme,
            settings: false,
            choices,
            editing: None,
            expanded: Some(0),
            rejected: false,
            history: Default::default(),
        }
    }
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }
    pub fn target(&self) -> usize {
        self.role.slot(self.blue)
    }
    pub fn apply(&mut self, action: Action) {
        use Action::*;
        self.rejected = false;
        let before = self.draft.clone();
        match action {
            Undo => {
                let Some(previous) = self.history.pop_back() else {
                    return;
                };
                self.draft = previous;
            }
            Accept(id) => {
                let slot = self.target();
                if !self.choices.iter().any(|r| r.id == id) || !self.draft.set_pick(slot, Some(id))
                {
                    return;
                }
            }
            Open(i) => {
                self.settings = false;
                self.editing = Some(i);
                return;
            }
            Cancel => {
                if self.settings {
                    self.settings = false;
                } else {
                    self.editing = None;
                }
                return;
            }
            Settings => {
                self.settings = !self.settings;
                if self.settings {
                    self.editing = None;
                }
                return;
            }
            SetTheme(mode) => {
                self.theme = mode;
                return;
            }
            Expand(i) => {
                self.expanded = (self.expanded != Some(i)).then_some(i);
                return;
            }
            Resize => return,
            Side => self.blue = !self.blue,
            Clear => self.draft = Draft::default(),
            Reset => self.draft = Draft::example(),
            Select(role) => self.role = role,
            Pick(id) => {
                let Some(slot) = self.editing else { return };
                if !self.draft.set_pick(slot, id) {
                    self.rejected = true;
                    return;
                }
            }
        }
        self.editing = None;
        self.settings = false;
        if before != self.draft && action != Undo {
            if self.history.len() == 32 {
                self.history.pop_front();
            }
            self.history.push_back(before);
        }
        self.choices = self
            .draft
            .recommend(self.blue, self.role, &NO_BANS, self.sample.as_ref());
        self.expanded = Some(0);
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};
    use draft_core::ROLES;

    #[test]
    fn exact_slot_on_each_side_and_undo() {
        let mut b = Board::new(ThemeMode::Dark, None);
        for _ in 0..2 {
            for role in ROLES {
                b.apply(Select(role));
                let id = b.choices[0].id;
                b.apply(Accept(id));
                assert_eq!(b.draft.picks()[role.slot(b.blue)], Some(id));
                b.apply(Undo);
                assert_eq!(b.draft, Draft::example());
                assert!(!b.can_undo());
            }
            b.apply(Side);
        }
    }

    #[test]
    fn duplicate_edit_and_stale_shortlist_are_rejected() {
        let mut b = Board::new(ThemeMode::Dark, None);
        let id = b.draft.picks()[0].unwrap();
        b.apply(Open(3));
        b.apply(Pick(Some(id)));
        assert!(b.rejected);
        assert_eq!(b.editing, Some(3));
        b.apply(Cancel);
        b.apply(Accept(id));
        assert_eq!(b.draft, Draft::example());
        b.apply(Clear);
        assert_eq!(b.draft, Draft::default());
        b.apply(Reset);
        b.apply(Resize);
        assert_eq!(b.draft, Draft::example());
    }

    #[test]
    fn settings_and_theme_do_not_change_draft() {
        let mut b = Board::new(ThemeMode::Dark, None);
        assert!(!b.settings);
        assert_eq!(b.theme, ThemeMode::Dark);

        b.apply(Settings);
        assert!(b.settings);
        assert_eq!(b.editing, None);

        b.apply(SetTheme(ThemeMode::Light));
        assert_eq!(b.theme, ThemeMode::Light);
        b.apply(SetTheme(ThemeMode::Dark));
        assert_eq!(b.theme, ThemeMode::Dark);

        assert_eq!(b.draft, Draft::example());
        assert!(!b.can_undo());

        b.apply(Cancel);
        assert!(!b.settings);

        b.apply(Settings);
        assert!(b.settings);
        b.apply(Open(2));
        assert!(!b.settings);
        assert_eq!(b.editing, Some(2));
        assert_eq!(b.draft, Draft::example());
        assert!(!b.can_undo());
    }

    #[test]
    fn filter_champions_english_names_and_keywords() {
        assert_eq!(filter_champions("").len(), CHAMPIONS.len());
        assert_eq!(filter_champions("   \t  ").len(), CHAMPIONS.len());

        let ah = filter_champions("ah");
        assert!(!ah.is_empty());
        assert_eq!(CHAMPIONS[ah[0]].en, "Ahri");

        let lee = filter_champions("lee sin");
        assert_eq!(lee.len(), 1);
        assert_eq!(CHAMPIONS[lee[0]].en, "Lee Sin");

        let kaisa_punct = filter_champions("kai'sa");
        let kaisa_plain = filter_champions("kaisa");
        assert_eq!(kaisa_punct, kaisa_plain);
        assert_eq!(CHAMPIONS[kaisa_punct[0]].en, "Kai'Sa");

        let tanks = filter_champions("tank");
        assert!(!tanks.is_empty());
        assert!(tanks.iter().all(|&id| {
            CHAMPIONS[id].tags.contains(&"Tank")
                || normalize_query(CHAMPIONS[id].en).contains("tank")
        }));

        let top_tanks = filter_champions("top tank");
        assert!(!top_tanks.is_empty());
        assert!(top_tanks.len() <= tanks.len());
        assert!(top_tanks.iter().all(|&id| CHAMPIONS[id].rates[0] > 0));

        let adcs = filter_champions("adc");
        assert!(!adcs.is_empty());
        assert!(
            adcs.iter()
                .all(|&id| CHAMPIONS[id].tags.contains(&"Marksman") || CHAMPIONS[id].rates[3] > 0)
        );

        assert!(filter_champions("zzznomatch999").is_empty());
    }
}
