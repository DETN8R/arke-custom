// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! (Custom) The History list: the folders visited lately, newest first, below the places. A
//! click opens one (Ctrl: a new tab; middle click: a new tab behind), files dropped on one go
//! into it, and a right click has the folder's menu. Its heading folds it, and its button
//! forgets the list (the same "Clear history" as the path bar's). Settings › Sidebar turns it on
//! or off and sets how many folders it lists.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use arke_core::filetype::FileKind;
use gpui::{
    AnyElement, App, ClickEvent, Context, MouseButton, MouseDownEvent, SharedString, Task, div,
    prelude::*,
};
use rust_i18n::t;

use super::sections::{heading_chevron, section_label};
use super::{FileDropTarget as _, Sidebar, SidebarEvent, display_name};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{IconButton, IconButtonSize};
use crate::explorer::drop_policy::Role;
use crate::explorer::{DropPlace, kind_icon};
use crate::folder_icon::folder_icon;
use crate::settings::SettingsStore;
use crate::theme;
use crate::workspace::sidebar_keys::NavRow;
use crate::workspace::{TooltipBelowExt as _, tooltip};

/// The heading's id, for its group hover and the layout's tests.
const HEADING_ID: &str = "sidebar-history";

/// How long a check of the History's folders holds before the next drawing looks again, for
/// folders deleted outside Arke.
const RECHECK: Duration = Duration::from_secs(30);

/// (Custom) Which of the History's folders still exist. Checked off the UI thread (a network
/// folder can take long to answer); until a check is done every folder is listed.
#[derive(Default)]
pub(super) struct HistoryCheck {
    /// The folders last checked, in order: a different list is checked again.
    checked: Vec<PathBuf>,
    /// Of those, the ones that aren't folders any more (deleted, renamed, drive gone).
    gone: HashSet<PathBuf>,
    /// When the last check began.
    at: Option<Instant>,
    /// The check under way.
    task: Option<Task<()>>,
}

/// (Custom) Forgets the recent folders at or under `paths` (deleted or moved away in Arke).
pub(in crate::workspace) fn forget_recent_under(paths: &[PathBuf], cx: &mut App) {
    if paths.is_empty() {
        return;
    }
    SettingsStore::global(cx).read(cx).state.change_if(|st| {
        let before = st.recent.len();
        st.recent
            .retain(|p| !paths.iter().any(|g| p.starts_with(g)));
        st.recent.len() != before
    });
}

impl Sidebar {
    /// (Custom) The History heading and its rows, or nothing while it is off or there is nothing
    /// to list. The folder shown now (`current`) isn't listed: it is where the user already is.
    /// With `Settings::history_hide_favorites` on, neither are the favorites (tiles or list),
    /// which have rows of their own already; `places` decides the default tiles.
    pub(super) fn render_history(
        &self,
        current: Option<&Path>,
        places: &[crate::shell::Place],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let store = SettingsStore::global(cx).read(cx);
        let s = &store.settings;
        if !s.sidebar_history {
            return Vec::new();
        }
        let collapsed = s.sidebar_history_collapsed;
        let count = s.sidebar_history_count.clamp(1, 50) as usize;
        let favorites: Vec<PathBuf> = if s.history_hide_favorites {
            let mut all = s.tiles(places);
            all.extend(s.pinned.iter().cloned());
            all
        } else {
            Vec::new()
        };
        let is_favorite = |p: &Path| favorites.iter().any(|f| crate::explorer::same_folder(f, p));
        let candidates: Vec<PathBuf> = store
            .state
            .get()
            .recent
            .iter()
            .filter(|p| Some(p.as_path()) != current && !is_favorite(p))
            .cloned()
            .collect();
        let folders: Vec<PathBuf> = {
            let check = self.history_check.borrow();
            candidates
                .iter()
                .filter(|p| !check.gone.contains(*p))
                .take(count)
                .cloned()
                .collect()
        };
        self.check_history(candidates, cx);
        if folders.is_empty() {
            return Vec::new();
        }
        let mut out = vec![self.history_heading(collapsed, cx)];
        if !collapsed {
            for path in &folders {
                out.push(self.history_row(path, cx));
            }
        }
        out
    }

    /// Starts a check of `folders` in the background, unless one is under way or the same list
    /// was checked lately. When done, the sidebar is drawn again without the gone ones.
    fn check_history(&self, folders: Vec<PathBuf>, cx: &mut Context<Self>) {
        let mut check = self.history_check.borrow_mut();
        let fresh = check.at.is_some_and(|at| at.elapsed() < RECHECK);
        if check.task.is_some() || (fresh && check.checked == folders) {
            return;
        }
        check.checked.clone_from(&folders);
        check.at = Some(Instant::now());
        let work = cx.background_executor().spawn(async move {
            folders
                .into_iter()
                .filter(|p| !p.is_dir())
                .collect::<HashSet<PathBuf>>()
        });
        check.task = Some(cx.spawn(async move |this, cx| {
            let gone = work.await;
            let _ = this.update(cx, |this, cx| {
                let mut check = this.history_check.borrow_mut();
                check.task = None;
                if check.gone != gone {
                    check.gone = gone;
                    cx.notify();
                }
            });
        }));
    }

    /// (Custom) A folder may have gone (deleted here, or seen leaving a folder shown): the next
    /// drawing checks the History's folders again.
    pub(in crate::workspace) fn history_stale(&mut self, cx: &mut Context<Self>) {
        self.history_check.borrow_mut().at = None;
        cx.notify();
    }

    /// The heading: a click folds or opens the list; its button (on hover) clears it.
    fn history_heading(&self, collapsed: bool, cx: &mut Context<Self>) -> AnyElement {
        let title: SharedString = t!("sidebar.history").into_owned().into();
        let clear = IconButton::new(
            "sidebar-history-clear",
            Icon::Close,
            t!("sidebar.history_clear").into_owned(),
        )
        .size(IconButtonSize::Compact)
        .icon_color(theme::text_subtle())
        .into_div()
        .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
            crate::session_state::clear_recent_folders(cx);
            cx.notify();
        }))
        .tooltip_below(t!("sidebar.history_clear"));
        div()
            .id(HEADING_ID)
            .debug_selector(|| HEADING_ID.to_owned())
            .a11y_button(title.clone())
            .group(HEADING_ID)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .rounded(theme::r_8())
            .cursor_pointer()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .child(section_label(HEADING_ID, Icon::History, title))
                    .child(
                        div()
                            .h(theme::h_row_side())
                            .ml(-theme::s_4())
                            .flex()
                            .flex_none()
                            .items_center()
                            .when(!collapsed, |d| {
                                d.invisible().group_hover(HEADING_ID, gpui::Styled::visible)
                            })
                            .child(heading_chevron(HEADING_ID, collapsed, None)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .invisible()
                    .group_hover(HEADING_ID, gpui::Styled::visible)
                    // A click on the button doesn't fold the list too.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(clear),
            )
            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                SettingsStore::global(cx).update(cx, |s, cx| {
                    s.update(
                        |st| st.sidebar_history_collapsed = !st.sidebar_history_collapsed,
                        cx,
                    );
                });
                cx.notify();
            }))
            .into_any_element()
    }

    /// One folder of the list: its icon and name, its full path in the tooltip.
    fn history_row(&self, path: &Path, cx: &mut Context<Self>) -> AnyElement {
        let shared: Rc<Path> = Rc::from(path);
        let open = Rc::clone(&shared);
        let tab_path = Rc::clone(&shared);
        let menu_path = Rc::clone(&shared);
        let key: SharedString = format!("history:{}", path.display()).into();
        let label = display_name(path);
        let icon = match &self.props.view {
            Some(view) => folder_icon(&view.read(cx).media, Rc::clone(&shared), theme::icon())
                .into_any_element(),
            None => kind_icon(FileKind::Folder, theme::icon()),
        };
        let place = DropPlace::folder(
            Rc::clone(&shared),
            Role::Tree { children: false },
            crate::spring::Target::Workspace(self.workspace.clone()),
        )
        .key(key.clone());
        let row = div()
            .id(key.clone())
            .debug_selector({
                let key = key.clone();
                move || key.to_string()
            })
            .a11y(gpui::Role::TreeItem, label.clone())
            .h(theme::h_row_side())
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_4())
            .pl(theme::s_8())
            .pr(theme::s_8())
            .rounded(theme::r_8())
            .cursor_pointer()
            .hover(|s| s.bg(theme::wash()))
            .child(div().flex_none().child(icon))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .pl(theme::s_4())
                    .child(label),
            )
            .tooltip(tooltip(path.display().to_string()))
            .with_file_drop(place, cx)
            .on_click(cx.listener(move |_, e: &ClickEvent, _, cx| {
                if e.click_count() <= 1 {
                    cx.emit(SidebarEvent::OpenHistory {
                        path: open.to_path_buf(),
                        modifiers: e.modifiers(),
                    });
                }
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |_, e: &MouseDownEvent, _, cx| {
                    cx.emit(SidebarEvent::OpenMiddle {
                        path: tab_path.to_path_buf(),
                        modifiers: e.modifiers,
                    });
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |_, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    cx.emit(SidebarEvent::FolderMenu {
                        path: menu_path.to_path_buf(),
                        depth: 1,
                        favorite: false,
                        position: e.position,
                    });
                }),
            );
        let at = shared;
        self.nav_row(
            row,
            key,
            false,
            move || NavRow {
                depth: 1,
                expanded: None,
                open: Rc::new(move |this, window, cx| {
                    this.open_history_clicked(
                        at.to_path_buf(),
                        gpui::Modifiers::default(),
                        window,
                        cx,
                    );
                }),
                expand: None,
                menu: None,
                pin: None,
                section: None,
            },
            self.workspace.clone(),
        )
        .into_any_element()
    }
}
