use draft_core::{Draft, NO_BANS, Recommendation, Role, Sample};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open(usize),
    Pick(Option<usize>),
    Cancel,
    Clear,
    Reset,
    Side,
    Language,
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
    pub persian: bool,
    pub choices: Vec<Recommendation>,
    pub editing: Option<usize>,
    pub expanded: Option<usize>,
    pub rejected: bool,
    history: std::collections::VecDeque<Draft>,
}
impl Board {
    pub fn new(persian: bool, sample: Option<Sample>) -> Self {
        let draft = Draft::example();
        let role = Role::Bottom;
        let choices = draft.recommend(true, role, &NO_BANS, sample.as_ref());
        Self {
            draft,
            role,
            sample,
            blue: true,
            persian,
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
                self.editing = Some(i);
                return;
            }
            Cancel => {
                self.editing = None;
                return;
            }
            Language => {
                self.persian = !self.persian;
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
        let mut b = Board::new(false, None);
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
        let mut b = Board::new(true, None);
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
        b.apply(Language);
        b.apply(Resize);
        assert_eq!(b.draft, Draft::example());
    }
}
