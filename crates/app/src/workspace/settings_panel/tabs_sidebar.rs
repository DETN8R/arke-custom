// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Settings › Tabs and windows › Tabs, and Sidebar and Home: where the tabs go and what opening
//! and closing them does, and how the sidebar behaves. Which of its sections show, and in what
//! order, is arranged in the sidebar itself (`layout.rs`, R-10). The Recycle Bin among the
//! favorites is also changed from the sidebar's own menus (#308); this is a second place for the
//! same setting. Home follows the sidebar: it hides the favorites and the network when the
//! sidebar does (#539, #584).

use std::borrow::Cow;

use gpui::{AnyElement, Context};
use rust_i18n::t;

use super::rows::{card, choice, choice_with, needs, sub_row, switch};
use super::startup::{folder_row, unless_folder};
use super::{Browse, Page, SettingsPanel};
use crate::assets::Icon;
use crate::settings::{HomePart, LastTabAction, NewTabAction, SidebarSection, TabLayout};

/// Side or top.
pub(super) fn tab_layout_options() -> [(TabLayout, Cow<'static, str>); 2] {
    [
        (TabLayout::Vertical, t!("settings.tabs_side")),
        (TabLayout::Horizontal, t!("settings.tabs_top")),
    ]
}

pub(super) fn tab_layout(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::TabsSide,
        t!("settings.tabs"),
        None,
        choice(
            "tabs",
            &tab_layout_options(),
            p.s.tab_layout,
            |st, v| st.tab_layout = v,
            p.ui,
        ),
    )
}

/// Under the Tabs card: a double click on a tab closes it, but for a pinned one (#471). Off at
/// first, so a double click only shows the tab, as before.
pub(super) fn tab_double_click(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    sub_row(
        t!("settings.double_click_closes_tab"),
        switch(
            "double-click-closes-tab",
            p.s.double_click_closes_tab,
            |st| {
                st.double_click_closes_tab = !st.double_click_closes_tab;
            },
        ),
    )
}

/// (Custom) How narrow the tabs on top get before the strip scrolls, in logical pixels at 100%
/// (`tabstrip::tab_min_width`): to the icon, narrow, or upstream Arke's 160.
pub(super) fn tab_min_width_options() -> [(u32, Cow<'static, str>); 3] {
    [
        (56, t!("settings.tab_min_width_icon")),
        (100, t!("settings.tab_min_width_narrow")),
        (160, t!("settings.tab_min_width_wide")),
    ]
}

/// (Custom) A card of its own: how narrow tabs on top get. Dimmed with the tabs at the side.
pub(super) fn tab_min_width(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let row = card(
        Icon::TabsTop,
        t!("settings.tab_min_width"),
        None,
        choice(
            "tab-min-width",
            &tab_min_width_options(),
            p.s.tab_min_width,
            |st, v: u32| st.tab_min_width = v,
            p.ui,
        ),
    );
    needs(p.s.tab_layout == TabLayout::Horizontal, row)
}

/// (Custom) Under the tab width card: the active tab on top keeps its normal width while the
/// others shrink. Dimmed with the tabs at the side.
pub(super) fn active_tab_full(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let row = sub_row(
        t!("settings.active_tab_full"),
        switch("active-tab-full", p.s.active_tab_full, |st| {
            st.active_tab_full = !st.active_tab_full;
        }),
    );
    needs(p.s.tab_layout == TabLayout::Horizontal, row)
}

/// (Custom) Under the tab width card: resting the pointer on a scroll arrow scrolls the tabs.
/// Dimmed with the tabs at the side.
pub(super) fn tab_hover_scroll(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let row = sub_row(
        t!("settings.tab_hover_scroll"),
        switch("tab-hover-scroll", p.s.tab_hover_scroll, |st| {
            st.tab_hover_scroll = !st.tab_hover_scroll;
        }),
    );
    needs(p.s.tab_layout == TabLayout::Horizontal, row)
}

pub(super) fn one_tab_per_folder(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::TabOpen,
        t!("settings.one_tab_per_folder"),
        None,
        switch("one-tab-per-folder", p.s.one_tab_per_folder, |st| {
            st.one_tab_per_folder = !st.one_tab_per_folder;
        }),
    )
}

/// `name` for a choice that opens Home, or what opens instead while Home is off (`home`).
fn opens_home(home: bool, name: Cow<'static, str>) -> Cow<'static, str> {
    if home {
        name
    } else {
        t!("settings.start_home")
    }
}

/// What Ctrl+T does (#90). `home`: there is a Home.
pub(super) fn new_tab_options(home: bool) -> [(NewTabAction, Cow<'static, str>); 4] {
    [
        (NewTabAction::GoToFolder, t!("settings.new_tab_box")),
        (
            NewTabAction::Home,
            opens_home(home, t!("settings.new_tab_home")),
        ),
        (NewTabAction::CurrentFolder, t!("cmd.new_tab")),
        (NewTabAction::Folder, t!("settings.chosen_folder")),
    ]
}

pub(super) fn new_tab(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::TabNew,
        t!("settings.new_tab"),
        None,
        choice_with(
            "new-tab",
            &new_tab_options(p.s.home_on()),
            p.s.new_tab,
            unless_folder(
                (NewTabAction::Folder, p.s.new_tab_folder.is_some()),
                Browse::NewTabFolder,
                |st, v| st.new_tab = v,
                p.ui,
            ),
            None,
            p.ui,
        ),
    )
}

pub(super) fn new_tab_folder(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    folder_row(
        "new-tab-folder",
        p.s.new_tab_folder.as_deref(),
        Browse::NewTabFolder,
        cx,
    )
}

/// What closing the last tab does (#253, #255). `home`: there is a Home.
pub(super) fn last_tab_options(home: bool) -> [(LastTabAction, Cow<'static, str>); 2] {
    [
        (LastTabAction::CloseWindow, t!("settings.last_tab_close")),
        (
            LastTabAction::Home,
            opens_home(home, t!("settings.last_tab_home")),
        ),
    ]
}

pub(super) fn last_tab(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Close,
        t!("settings.last_tab"),
        None,
        choice(
            "last-tab",
            &last_tab_options(p.s.home_on()),
            p.s.last_tab,
            |st, v| st.last_tab = v,
            p.ui,
        ),
    )
}

/// Also on the right-click menu of the collapsed sidebar; off by default.
pub(super) fn sidebar_peek(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Sidebar,
        t!("settings.sidebar_peek"),
        None,
        switch("sidebar-peek", p.s.sidebar_peek, |st| {
            st.sidebar_peek = !st.sidebar_peek;
        }),
    )
}

/// (Custom) The sidebar's History list of folders visited lately, on or off.
pub(super) fn sidebar_history(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::History,
        t!("settings.sidebar_history"),
        None,
        switch("sidebar-history", p.s.sidebar_history, |st| {
            st.sidebar_history = !st.sidebar_history;
        }),
    )
}

/// (Custom) How many folders the sidebar's History lists.
pub(super) fn sidebar_history_count_options() -> [(u32, Cow<'static, str>); 4] {
    [
        (5, Cow::Borrowed("5")),
        (10, Cow::Borrowed("10")),
        (15, Cow::Borrowed("15")),
        (20, Cow::Borrowed("20")),
    ]
}

/// (Custom) Under the History card: how many folders it lists. Dimmed while History is off.
pub(super) fn sidebar_history_count(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let row = sub_row(
        t!("settings.sidebar_history_count"),
        choice(
            "sidebar-history-count",
            &sidebar_history_count_options(),
            p.s.sidebar_history_count,
            |st, v: u32| st.sidebar_history_count = v,
            p.ui,
        ),
    );
    needs(p.s.sidebar_history, row)
}

/// (Custom) Under the History card: a click on a folder already open in a tab switches to it.
/// Dimmed while History is off.
pub(super) fn history_switches_tab(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let row = sub_row(
        t!("settings.history_switches_tab"),
        switch("history-switches-tab", p.s.history_switches_tab, |st| {
            st.history_switches_tab = !st.history_switches_tab;
        }),
    );
    needs(p.s.sidebar_history, row)
}

/// (Custom) Under the History card: a folder no tab shows opens in a new tab, not over the
/// current one. Dimmed while History is off.
pub(super) fn history_new_tab(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let row = sub_row(
        t!("settings.history_new_tab"),
        switch("history-new-tab", p.s.history_new_tab, |st| {
            st.history_new_tab = !st.history_new_tab;
        }),
    );
    needs(p.s.sidebar_history, row)
}

/// (Custom) Under the History card: folders that are favorites aren't listed again. Dimmed while
/// History is off.
pub(super) fn history_hide_favorites(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let row = sub_row(
        t!("settings.history_hide_favorites"),
        switch("history-hide-favorites", p.s.history_hide_favorites, |st| {
            st.history_hide_favorites = !st.history_hide_favorites;
        }),
    );
    needs(p.s.sidebar_history, row)
}

pub(super) fn sidebar_follow(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Subfolders,
        t!("settings.sidebar_follow"),
        None,
        switch("sidebar-follow", p.s.sidebar_follow, |st| {
            st.sidebar_follow = !st.sidebar_follow;
        }),
    )
}

/// Home itself, on or off: the same as hiding it from the sidebar's menu. Under it on the card, a
/// switch for each part it shows (#1551). The recent files (#710 #1021) are one of them; Windows'
/// own "show recently used files" still turns that list off for every program.
pub(super) fn home_shown(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::KfHome,
        t!("home.title"),
        None,
        switch("home-shown", p.s.home_on(), |st| {
            let on = st.home_on();
            st.set_hidden(SidebarSection::Home, on);
        }),
    )
}

/// One part's switch under [`home_shown`]: dimmed while Home is off, which switching the last part
/// off does too. Switching on a part the sidebar hides shows it there again
/// (`Settings::set_home_shows`).
fn home_part(
    part: HomePart,
    id: &'static str,
    title: Cow<'static, str>,
    p: &Page<'_>,
) -> AnyElement {
    let row = sub_row(
        title,
        switch(id, p.s.home_shows(part), move |st| {
            let shown = st.home_shows(part);
            st.set_home_shows(part, !shown);
        }),
    );
    needs(p.s.home_on(), row)
}

pub(super) fn home_favorites(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    home_part(
        HomePart::Favorites,
        "home-favorites",
        t!("sidebar.favorites"),
        p,
    )
}

pub(super) fn home_drives(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    home_part(HomePart::Drives, "home-drives", t!("home.drives"), p)
}

pub(super) fn home_network(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    home_part(HomePart::Network, "home-network", t!("home.network"), p)
}

/// The id is the one the row had as a card of its own: it is the same stored setting.
pub(super) fn home_recent_files(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    home_part(HomePart::Recent, "home-recent-files", t!("home.recent"), p)
}

/// The Recycle Bin at the end of the favorites; its page's pin button and the sidebar's menus
/// change it too (#308).
pub(super) fn recycle_pinned(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Trash,
        t!("settings.recycle_pinned"),
        None,
        switch("recycle-pinned", p.s.recycle_pinned, |st| {
            st.recycle_pinned = !st.recycle_pinned;
        }),
    )
}
