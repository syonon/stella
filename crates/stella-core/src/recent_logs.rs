use std::collections::VecDeque;

pub const RETAINED_LOG_LINES: usize = 200;

#[derive(Default)]
pub struct RecentLogs {
    lines: VecDeque<String>,
}

impl RecentLogs {
    pub fn append(&mut self, lines: impl IntoIterator<Item = String>) {
        for line in lines {
            if self.lines.len() == RETAINED_LOG_LINES {
                self.lines.pop_front();
            }
            self.lines.push_back(line);
        }
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn matching<'a>(&'a self, query: &'a str) -> impl Iterator<Item = &'a str> {
        self.lines
            .iter()
            .rev()
            .filter(move |line| line.contains(query))
            .map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_only_the_newest_lines_across_batches() {
        let mut logs = RecentLogs::default();
        logs.append((1..=200).map(|number| format!("ログ {number}")));
        logs.append((201..=204).map(|number| format!("ログ {number}")));

        let expected = (5..=204)
            .rev()
            .map(|number| format!("ログ {number}"))
            .collect::<Vec<_>>();
        assert_eq!(logs.matching("").collect::<Vec<_>>(), expected);
    }

    #[test]
    fn search_includes_matching_arrivals_and_clearing_restores_retained_lines() {
        let mut logs = RecentLogs::default();
        logs.append(["初回バックアップ".into(), "稼働中".into()]);
        assert_eq!(
            logs.matching("バックアップ").collect::<Vec<_>>(),
            ["初回バックアップ"]
        );

        logs.append(["次回バックアップ".into(), "再起動".into()]);
        assert_eq!(
            logs.matching("バックアップ").collect::<Vec<_>>(),
            ["次回バックアップ", "初回バックアップ"]
        );
        assert_eq!(
            logs.matching("").collect::<Vec<_>>(),
            ["再起動", "次回バックアップ", "稼働中", "初回バックアップ"]
        );
    }
}
