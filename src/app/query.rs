use gpui::App;

use crate::app::{Downloader, Filter};
use crate::model::Status;

pub struct Row {
    pub id: u64,
    pub depth: usize,
}

pub struct GroupInfo {
    pub fraction: f32,
    pub total: u64,
    pub speed: f64,
    pub eta: Option<u64>,
    pub status: Status,
    pub done: usize,
    pub count: usize,
}

impl Downloader {
    pub fn group_info(&self, gid: u64) -> GroupInfo {
        let kids: Vec<_> = self
            .state
            .items
            .iter()
            .filter(|i| i.parent == Some(gid))
            .collect();
        let count = kids.len();
        let done = kids.iter().filter(|k| k.status == Status::Done).count();
        let fraction = if count == 0 {
            1.0
        } else {
            kids.iter().map(|k| k.fraction).sum::<f32>() / count as f32
        };
        let total: u64 = kids.iter().map(|k| k.total).sum();

        let mut speed = 0.0;
        let mut remaining = 0u64;
        for k in &kids {
            if let Some(run) = self.runs.get(&k.id) {
                speed += run.speed;
            }
            if k.status != Status::Done {
                remaining += k.total.saturating_sub(k.downloaded);
            }
        }
        let eta = if speed > 0.0 {
            Some((remaining as f64 / speed) as u64)
        } else {
            None
        };

        let status = if kids.iter().any(|k| k.status == Status::Active) {
            Status::Active
        } else if kids.iter().any(|k| k.status == Status::Queued) {
            Status::Queued
        } else if kids.iter().any(|k| k.status == Status::Paused) {
            Status::Paused
        } else if let Some(failed) = kids.iter().find(|k| matches!(k.status, Status::Failed(_))) {
            failed.status.clone()
        } else {
            Status::Done
        };

        GroupInfo {
            fraction,
            total,
            speed,
            eta,
            status,
            done,
            count,
        }
    }

    pub fn total_speed(&self) -> f64 {
        self.state
            .items
            .iter()
            .filter(|i| i.status == Status::Active)
            .filter_map(|i| self.runs.get(&i.id))
            .map(|r| r.speed)
            .sum()
    }

    pub fn active_count(&self) -> usize {
        self.state
            .items
            .iter()
            .filter(|i| !i.is_group && i.status == Status::Active)
            .count()
    }

    pub(crate) fn leaf_matches(&self, f: Filter, item: &crate::model::Item, search: &str) -> bool {
        let by_filter = match f {
            Filter::All => true,
            Filter::Active => item.status == Status::Active,
            Filter::Queued => item.status == Status::Queued,
            Filter::Paused => item.status == Status::Paused,
            Filter::Done => item.status == Status::Done,
            Filter::Failed => matches!(item.status, Status::Failed(_)),
            Filter::Queue(q) => item.queue == q,
        };
        by_filter
            && (search.is_empty()
                || item.title.to_lowercase().contains(search)
                || item.url.to_lowercase().contains(search))
    }

    pub(crate) fn count(&self, f: Filter) -> usize {
        match f {
            Filter::All => self
                .state
                .items
                .iter()
                .filter(|i| i.parent.is_none())
                .count(),
            _ => self
                .state
                .items
                .iter()
                .filter(|i| !i.is_group && self.leaf_matches(f, i, ""))
                .count(),
        }
    }

    pub fn visible_rows(&self, cx: &App) -> Vec<Row> {
        let search = self.search.read(cx).text().trim().to_lowercase();
        let mut tops: Vec<_> = self
            .state
            .items
            .iter()
            .filter(|i| i.parent.is_none())
            .collect();
        tops.sort_by_key(|i| std::cmp::Reverse((i.added, i.id)));

        let mut rows = Vec::new();
        for top in tops {
            if top.is_group {
                let mut kids: Vec<_> = self
                    .state
                    .items
                    .iter()
                    .filter(|k| {
                        k.parent == Some(top.id) && self.leaf_matches(self.filter, k, &search)
                    })
                    .collect();
                kids.sort_by_key(|k| k.priority);
                let show = !kids.is_empty()
                    || (self.filter == Filter::All && search.is_empty())
                    || (self.filter == Filter::All && top.title.to_lowercase().contains(&search));
                if !show {
                    continue;
                }
                rows.push(Row {
                    id: top.id,
                    depth: 0,
                });
                if self.expanded.contains(&top.id) {
                    for k in kids {
                        rows.push(Row { id: k.id, depth: 1 });
                    }
                }
            } else if self.leaf_matches(self.filter, top, &search) {
                rows.push(Row {
                    id: top.id,
                    depth: 0,
                });
            }
        }
        rows
    }
}
