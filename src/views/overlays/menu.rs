use gpui::{AnyElement, Context, Pixels, Point, Size, div, prelude::*, px};

use crate::app::Downloader;
use crate::model::{QueueId, Status};
use crate::ui::icon;
use crate::ui::theme::Theme;

#[derive(Clone, Copy)]
pub enum MenuAction {
    Pause,
    Resume,
    OpenFolder,
    PlayFile,
    CopyLink,
    OpenSource,
    MoveQueue(QueueId),
    ToTop,
    Redownload,
    Remove,
    RemoveDelete,
}

struct MenuEntry {
    icon: &'static str,
    label: String,
    hint: &'static str,
    action: MenuAction,
    danger: bool,
}

impl Downloader {
    pub fn render_menu(
        &self,
        t: Theme,
        pos: Point<Pixels>,
        id: u64,
        viewport: Size<Pixels>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(item) = self.state.item(id) else {
            return div().into_any_element();
        };
        let status = if item.is_group {
            self.group_info(id).status
        } else {
            item.status.clone()
        };
        let running = matches!(status, Status::Active | Status::Queued);
        let finished = matches!(status, Status::Done);
        let restartable = matches!(status, Status::Paused | Status::Failed(_));

        let mut groups: Vec<Vec<MenuEntry>> = Vec::new();

        let mut first = Vec::new();
        if running {
            first.push(MenuEntry {
                icon: "player-pause",
                label: "Pause".into(),
                hint: "Space",
                action: MenuAction::Pause,
                danger: false,
            });
        }
        if restartable {
            first.push(MenuEntry {
                icon: "player-play",
                label: if matches!(status, Status::Failed(_)) {
                    "Retry".into()
                } else {
                    "Resume".into()
                },
                hint: "Space",
                action: MenuAction::Resume,
                danger: false,
            });
        }
        first.push(MenuEntry {
            icon: "folder-open",
            label: "Open folder".into(),
            hint: "",
            action: MenuAction::OpenFolder,
            danger: false,
        });
        if finished && !item.is_group {
            first.push(MenuEntry {
                icon: "player-play",
                label: "Play file".into(),
                hint: "",
                action: MenuAction::PlayFile,
                danger: false,
            });
        }
        groups.push(first);

        groups.push(vec![
            MenuEntry {
                icon: "copy",
                label: "Copy link".into(),
                hint: "",
                action: MenuAction::CopyLink,
                danger: false,
            },
            MenuEntry {
                icon: "external-link",
                label: "Open source page".into(),
                hint: "",
                action: MenuAction::OpenSource,
                danger: false,
            },
        ]);

        let mut queue_group = Vec::new();
        if !finished {
            queue_group.push(MenuEntry {
                icon: "stack-2",
                label: format!("Move to {} queue", item.queue.other().label()),
                hint: "",
                action: MenuAction::MoveQueue(item.queue.other()),
                danger: false,
            });
            queue_group.push(MenuEntry {
                icon: "arrows-sort",
                label: "Move to top of queue".into(),
                hint: "",
                action: MenuAction::ToTop,
                danger: false,
            });
        }
        if finished || matches!(status, Status::Failed(_)) {
            queue_group.push(MenuEntry {
                icon: "refresh",
                label: "Redownload".into(),
                hint: "",
                action: MenuAction::Redownload,
                danger: false,
            });
        }
        if !queue_group.is_empty() {
            groups.push(queue_group);
        }

        groups.push(vec![
            MenuEntry {
                icon: "trash",
                label: "Remove from list".into(),
                hint: "Del",
                action: MenuAction::Remove,
                danger: false,
            },
            MenuEntry {
                icon: "trash-x",
                label: "Remove and delete file".into(),
                hint: "",
                action: MenuAction::RemoveDelete,
                danger: true,
            },
        ]);

        let mut menu = div()
            .absolute()
            .left(px((f32::from(pos.x))
                .min(f32::from(viewport.width) - 246.)
                .max(4.)))
            .top(px((f32::from(pos.y))
                .min(f32::from(viewport.height) - 330.)
                .max(4.)))
            .w(px(234.))
            .py(px(6.))
            .bg(t.bg)
            .border(t.hair)
            .border_color(t.border_strong)
            .rounded_lg()
            .shadow_md()
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation());

        let mut ix = 0usize;
        for (gi, group) in groups.into_iter().enumerate() {
            if gi > 0 {
                menu = menu.child(div().h(t.hair).mx_0().my(px(4.)).bg(t.border));
            }
            for entry in group {
                let action = entry.action;
                let color = if entry.danger { t.danger } else { t.text };
                let icon_color = if entry.danger { t.danger } else { t.text_2 };
                menu = menu.child(
                    div()
                        .id(("menu-item", ix))
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_3()
                        .py(px(7.))
                        .text_sm()
                        .text_color(color)
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.surface))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.menu_action(action, id, cx);
                        }))
                        .child(icon(entry.icon, 16., icon_color))
                        .child(entry.label)
                        .child(
                            div()
                                .ml_auto()
                                .text_xs()
                                .text_color(t.muted)
                                .child(entry.hint),
                        ),
                );
                ix += 1;
            }
        }
        menu.into_any_element()
    }
}
