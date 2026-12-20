use draft_core::{Bans, Draft, FIXTURE, Recommendation};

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
}
pub struct Board {
    pub draft: Draft,
    pub blue: bool,
    pub persian: bool,
    pub choices: Vec<Recommendation>,
    pub editing: Option<usize>,
    pub expanded: Option<usize>,
    pub rejected: bool,
}
impl Board {
    pub fn new(persian: bool) -> Self {
        Self {
            draft: FIXTURE,
            blue: true,
            persian,
            choices: FIXTURE.recommend(true, &Bans::default()),
            editing: None,
            expanded: Some(0),
            rejected: false,
        }
    }
    pub fn apply(&mut self, action: Action) {
        use Action::*;
        self.rejected = false;
        match action {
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
            Reset => self.draft = FIXTURE,
            Pick(id) => {
                let Some(slot) = self.editing else { return };
                if !self.draft.set_pick(slot, id) {
                    self.rejected = true;
                    return;
                }
            }
        }
        self.editing = None;
        self.choices = self.draft.recommend(self.blue, &Bans::default());
        self.expanded = Some(0);
    }
}
#[cfg(test)]
mod tests {
    use super::{Action::*, *};
    #[test]
    fn edit_reject_recover_and_reset() {
        let mut board = Board::new(false);
        board.apply(Open(4));
        board.apply(Pick(Some(3)));
        assert!(board.rejected);
        assert_eq!(board.editing, Some(4));
        assert_eq!(board.draft, FIXTURE);
        board.apply(Pick(Some(0)));
        assert!(!board.rejected);
        assert!(board.choices.iter().all(|c| c.id != 0));
        board.apply(Language);
        board.apply(Side);
        assert!(board.persian && !board.blue);
        assert_eq!(board.draft.picks()[4], Some(0));
        board.apply(Clear);
        assert_eq!(board.draft, Draft::default());
        board.apply(Reset);
        assert_eq!(board.draft, FIXTURE);
        assert_eq!(board.choices, FIXTURE.recommend(false, &Bans::default()));
    }
    #[test]
    fn presentation_preserves_draft() {
        let mut board = Board::new(true);
        for action in [Expand(0), Open(3), Cancel, Language, Resize] {
            board.apply(action)
        }
        assert_eq!(board.expanded, None);
        assert_eq!(board.editing, None);
        assert_eq!(board.draft, FIXTURE);
        assert_eq!(board.choices, FIXTURE.recommend(true, &Bans::default()));
    }
}
