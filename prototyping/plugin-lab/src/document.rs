use anyhow::{Result, ensure};
use protocol::{Finish, Plate};

fn initial() -> Plate {
    Plate {
        width: 130,
        depth: 90,
        thickness: 10,
        bore: true,
        mounts: true,
        finish: Finish::Cobalt,
    }
}

pub struct Document {
    pub plate: Plate,
    pub revision: u32,
    history: Vec<Plate>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            plate: initial(),
            revision: 1,
            history: vec![],
        }
    }
}

impl Document {
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn is_initial(&self) -> bool {
        self.plate == initial()
    }

    pub fn apply(&mut self, next: Plate) -> Result<bool> {
        ensure!(
            (70..=180).contains(&next.width)
                && (70..=180).contains(&next.depth)
                && (4..=20).contains(&next.thickness),
            "Dimensions outside the supported range"
        );
        if self.plate == next {
            return Ok(false);
        }
        self.history.push(std::mem::replace(&mut self.plate, next));
        self.revision += 1;
        Ok(true)
    }

    pub fn undo(&mut self) {
        if let Some(previous) = self.history.pop() {
            self.plate = previous;
            self.revision += 1;
        }
    }

    pub fn reset(&mut self) -> Result<bool> {
        self.apply(initial())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_rejects_bad_dimensions_without_changing_history() {
        let mut doc = Document::default();
        for next in [
            Plate {
                width: 181,
                ..initial()
            },
            Plate {
                depth: 0,
                ..initial()
            },
            Plate {
                thickness: 3,
                ..initial()
            },
        ] {
            assert!(doc.apply(next).is_err());
        }
        assert!(!doc.apply(initial()).unwrap());
        assert_eq!(doc.revision, 1);
        assert!(doc.is_initial());
        assert!(!doc.can_undo());
    }

    #[test]
    fn reset_can_be_undone_and_revisions_never_rewind() {
        let mut doc = Document::default();
        let other = Plate {
            width: 160,
            ..initial()
        };
        assert!(doc.apply(other.clone()).unwrap());
        assert!(doc.reset().unwrap());
        assert!(doc.is_initial());
        doc.undo();
        assert_eq!(doc.plate, other);
        doc.undo();
        doc.undo();
        assert_eq!(doc.revision, 5);
        assert!(doc.is_initial());
    }
}
