/// The proposed change, in reading order.
#[derive(Clone, Copy)]
pub struct Plan {
    pub name: &'static str,
    pub summary: &'static str,
    pub sections: &'static [Section],
}

pub struct Section {
    pub title: &'static str,
    pub narration: &'static str,
    pub questions: &'static [Question],
    pub files: &'static [FileDiff],
}

pub struct Question {
    pub id: &'static str,
    pub topic: &'static str,
    pub text: &'static str,
    pub choices: &'static [SuggestedAnswer],
}

pub struct SuggestedAnswer {
    pub title: &'static str,
    pub text: &'static str,
}

/// One unified hunk. Context, added and removed lines start with ' ', '+' and '-'.
pub struct FileDiff {
    pub path: &'static str,
    pub start: usize,
    pub patch: &'static str,
}

pub(crate) struct Line {
    pub before: Option<usize>,
    pub after: Option<usize>,
    pub text: &'static str,
}

impl FileDiff {
    pub(crate) fn lines(&self) -> impl Iterator<Item = Line> {
        let mut before = self.start;
        let mut after = self.start;
        self.patch.lines().map(move |line| {
            let added = line.starts_with('+');
            let removed = line.starts_with('-');
            let row = Line {
                before: (!added).then_some(before),
                after: (!removed).then_some(after),
                text: line.strip_prefix([' ', '+', '-']).unwrap_or(line),
            };
            before += usize::from(!added);
            after += usize::from(!removed);
            row
        })
    }
}

impl Plan {
    pub(crate) fn files(self) -> impl Iterator<Item = &'static FileDiff> {
        self.sections.iter().flat_map(|section| section.files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_numbers_follow_each_side_including_blank_lines() {
        let diff = FileDiff {
            path: "usage.md",
            start: 17,
            patch: " ## Usage\n-Old\n+New\n+\n  Indented",
        };
        let lines: Vec<_> = diff
            .lines()
            .map(|line| (line.before, line.after, line.text))
            .collect();
        assert_eq!(
            lines,
            [
                (Some(17), Some(17), "## Usage"),
                (Some(18), None, "Old"),
                (None, Some(18), "New"),
                (None, Some(19), ""),
                (Some(19), Some(20), " Indented"),
            ]
        );
    }
}
