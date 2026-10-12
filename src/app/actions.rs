use std::sync::atomic::Ordering;

use gpui::{ClipboardItem, Context, KeyDownEvent, Window};

use crate::app::{Downloader, Overlay};
use crate::model::{QueueId, Status, open_path};
use crate::views::overlays::menu::MenuAction;

impl Downloader {
    /// The downloadable items an action applies to: a group's videos, or the item itself.
    pub(crate) fn leaf_ids(&self, id: u64) -> Vec<u64> {
        match self.state.item(id) {
            Some(item) if item.is_group => self.state.children(id),
            Some(_) => vec![id],
            None => vec![],
        }
    }

    pub fn pause_item(&mut self, id: u64, cx: &mut Context<Self>) {
        for leaf in self.leaf_ids(id) {
            if let Some(run) = self.runs.remove(&leaf) {
                run.stop.store(true, Ordering::Relaxed);
            }
            if let Some(item) = self.state.item_mut(leaf)
                && matches!(item.status, Status::Active | Status::Queued)
            {
                item.status = Status::Paused;
            }
        }
        self.dirty = true;
        cx.notify();
    }

    pub fn resume_item(&mut self, id: u64, cx: &mut Context<Self>) {
        for leaf in self.leaf_ids(id) {
            if let Some(item) = self.state.item_mut(leaf)
                && matches!(item.status, Status::Paused | Status::Failed(_))
            {
                item.status = Status::Queued;
            }
        }
        self.dirty = true;
        self.start_ready(cx);
        cx.notify();
    }

    pub fn pause_all(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<u64> = self
            .state
            .items
            .iter()
            .filter(|i| !i.is_group)
            .map(|i| i.id)
            .collect();
        for id in ids {
            self.pause_item(id, cx);
        }
    }

    pub fn resume_all(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<u64> = self
            .state
            .items
            .iter()
            .filter(|i| !i.is_group && i.status == Status::Paused)
            .map(|i| i.id)
            .collect();
        for id in ids {
            self.resume_item(id, cx);
        }
    }

    pub fn start_now(&mut self, id: u64, cx: &mut Context<Self>) {
        self.set_queue(id, QueueId::Main);
        self.move_to_top(id);
        self.start_item(id, cx);
    }

    pub(crate) fn set_queue(&mut self, id: u64, queue: QueueId) {
        for leaf in self.leaf_ids(id) {
            if let Some(item) = self.state.item_mut(leaf) {
                item.queue = queue;
            }
        }
        if let Some(item) = self.state.item_mut(id) {
            item.queue = queue;
        }
        self.dirty = true;
    }

    pub(crate) fn move_to_top(&mut self, id: u64) {
        let lowest = self
            .state
            .items
            .iter()
            .map(|i| i.priority)
            .min()
            .unwrap_or(0);
        let ids = self.leaf_ids(id);
        let base = lowest - ids.len() as i64;
        for (n, leaf) in ids.into_iter().enumerate() {
            if let Some(item) = self.state.item_mut(leaf) {
                item.priority = base + n as i64;
            }
        }
        self.dirty = true;
    }

    pub(crate) fn redownload(&mut self, id: u64, cx: &mut Context<Self>) {
        for leaf in self.leaf_ids(id) {
            if let Some(item) = self.state.item_mut(leaf) {
                if let Some(file) = item.file.take() {
                    let _ = std::fs::remove_file(file);
                }
                item.status = Status::Queued;
                item.fraction = 0.0;
                item.downloaded = 0;
                item.total = 0;
                item.finished = None;
            }
        }
        self.dirty = true;
        self.start_ready(cx);
    }

    pub fn remove_item(&mut self, id: u64, delete_files: bool, cx: &mut Context<Self>) {
        let mut ids = self.leaf_ids(id);
        ids.push(id);
        for gone in &ids {
            if let Some(run) = self.runs.remove(gone) {
                run.stop.store(true, Ordering::Relaxed);
            }
            if delete_files && let Some(file) = self.state.item(*gone).and_then(|i| i.file.clone())
            {
                let _ = std::fs::remove_file(file);
            }
        }
        self.state.items.retain(|i| !ids.contains(&i.id));
        if self.selected.is_some_and(|s| ids.contains(&s)) {
            self.selected = None;
        }
        self.dirty = true;
        cx.notify();
    }

    pub fn menu_action(&mut self, action: MenuAction, id: u64, cx: &mut Context<Self>) {
        self.overlay = Overlay::None;
        let Some(item) = self.state.item(id).cloned() else {
            return;
        };
        match action {
            MenuAction::Pause => self.pause_item(id, cx),
            MenuAction::Resume => self.resume_item(id, cx),
            MenuAction::OpenFolder => open_path(&item.dir),
            MenuAction::PlayFile => {
                if let Some(file) = &item.file {
                    open_path(file);
                }
            }
            MenuAction::CopyLink => cx.write_to_clipboard(ClipboardItem::new_string(item.url)),
            MenuAction::OpenSource => cx.open_url(&item.url),
            MenuAction::MoveQueue(queue) => self.set_queue(id, queue),
            MenuAction::ToTop => self.move_to_top(id),
            MenuAction::Redownload => self.redownload(id, cx),
            MenuAction::Remove => self.remove_item(id, false, cx),
            MenuAction::RemoveDelete => self.remove_item(id, true, cx),
        }
        cx.notify();
    }

    pub(crate) fn on_root_key(
        &mut self,
        ev: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match ev.keystroke.key.as_str() {
            "escape" => {
                if !matches!(self.overlay, Overlay::None) {
                    self.close_overlay(cx);
                }
            }
            "delete" if matches!(self.overlay, Overlay::None) => {
                if let Some(id) = self.selected {
                    self.remove_item(id, false, cx);
                }
            }
            "space" if matches!(self.overlay, Overlay::None) => {
                if let Some(id) = self.selected {
                    let status = if self.state.item(id).is_some_and(|i| i.is_group) {
                        self.group_info(id).status
                    } else {
                        self.state
                            .item(id)
                            .map(|i| i.status.clone())
                            .unwrap_or(Status::Done)
                    };
                    match status {
                        Status::Active | Status::Queued => self.pause_item(id, cx),
                        Status::Paused | Status::Failed(_) => self.resume_item(id, cx),
                        Status::Done => {}
                    }
                }
            }
            _ => {}
        }
    }
}
