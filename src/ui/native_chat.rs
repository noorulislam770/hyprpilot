use gtk4::gdk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use tokio::runtime::Runtime;

use super::markdown_gtk::{
    PreviewCallback, copy_button, icon_action_button, render_markdown_widgets_opts,
    render_markdown_widgets_with_preview,
};
use crate::ai::ResponseStats;
use crate::daemon::{
    ActiveStreamSummary, ClientKind, ConversationView, DaemonCmd, DaemonEvent, DaemonHandle,
    GlobalState, WireConversation, WireMessage, connect_or_spawn_daemon, wire_messages_from_db,
};
use crate::preview::PreviewKind;
use crate::storage::config::AppConfig;
use crate::storage::db::HistoryDb;

/// Widget-name prefix identifying a Recents row; the conversation id follows it.
const RECENT_ROW_PREFIX: &str = "recent-chat:";

/// Recency groups shown as section headers in the Recents sidebar, newest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecencyGroup {
    Today,
    Yesterday,
    Previous7Days,
    Previous30Days,
    Older,
}

impl RecencyGroup {
    fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Yesterday => "Yesterday",
            Self::Previous7Days => "Previous 7 days",
            Self::Previous30Days => "Previous 30 days",
            Self::Older => "Older",
        }
    }
}

/// Buckets an RFC 3339 timestamp by local calendar day relative to `today`.
/// Unparseable or missing timestamps fall into [`RecencyGroup::Older`].
fn recency_group(updated_at: &str, today: chrono::NaiveDate) -> RecencyGroup {
    let Ok(ts) = chrono::DateTime::parse_from_rfc3339(updated_at) else {
        return RecencyGroup::Older;
    };
    let day = ts.with_timezone(&chrono::Local).date_naive();
    match (today - day).num_days() {
        i64::MIN..=0 => RecencyGroup::Today,
        1 => RecencyGroup::Yesterday,
        2..=7 => RecencyGroup::Previous7Days,
        8..=30 => RecencyGroup::Previous30Days,
        _ => RecencyGroup::Older,
    }
}

/// Short human label for a timestamp, used in row tooltips ("14:05", "Mon", "28 Nov").
fn short_timestamp(updated_at: &str, today: chrono::NaiveDate) -> Option<String> {
    let ts = chrono::DateTime::parse_from_rfc3339(updated_at)
        .ok()?
        .with_timezone(&chrono::Local);
    Some(match recency_group(updated_at, today) {
        RecencyGroup::Today => ts.format("%H:%M").to_string(),
        RecencyGroup::Yesterday => "Yesterday".to_string(),
        RecencyGroup::Previous7Days => ts.format("%A").to_string(),
        _ => ts.format("%-d %b %Y").to_string(),
    })
}

/// Time-of-day greeting shown on the new-chat page.
fn greeting_for_hour(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=16 => "Good afternoon",
        17..=22 => "Good evening",
        _ => "Burning the midnight oil?",
    }
}

/// Width of the conversation column for a chat viewport of `available` px: about 84% of the
/// space, never narrower than a comfortable reading width and capped so lines stay readable
/// on ultra-wide windows.
fn thread_column_width(available: i32) -> i32 {
    const MIN: i32 = 720;
    const MAX: i32 = 880;
    ((available as f64 * 0.84).round() as i32).clamp(MIN, MAX)
}

#[derive(Clone)]
pub struct NativeChatPane {
    pub root: gtk4::Box,
    pub sidebar: gtk4::Box,
    state: Rc<RefCell<ChatState>>,
    config: Rc<RefCell<AppConfig>>,
    on_title_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>,
    on_preview: Rc<RefCell<Option<PreviewCallback>>>,
    on_bg_activity: Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>,
    on_conversation_opened: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
}

struct ChatState {
    daemon: Option<DaemonHandle>,
    db_search: Option<HistoryDb>,
    active_conversation_id: Option<i64>,
    messages: Vec<WireMessage>,
    history: Vec<WireConversation>,
    active_streams: Vec<ActiveStreamSummary>,
    current_streaming: bool,
    pending_send: bool,
    pending_attachments: Vec<crate::attachments::Attachment>,
    attach_chips_box: gtk4::FlowBox,
    live_text: String,
    tool_trace: Vec<crate::agent::ToolTraceNode>,
    live_holotable: Option<crate::ui::holotable::HolotableHandle>,
    live_holo_slot: Option<gtk4::Box>,
    live_model: String,
    live_model_chip: Option<gtk4::Label>,
    live_label: Option<gtk4::Label>,
    /// A throttled live Markdown render of the streaming reply is already scheduled.
    live_render_pending: bool,
    syncing: bool,
    w_badge: gtk4::Label,
    onboarding_card: gtk4::Box,
    on_open_settings: Option<Rc<dyn Fn()>>,
    on_open_guide: Option<Rc<dyn Fn()>>,
    sidebar_open: bool,
    welcome_recent_box: gtk4::Box,
    welcome_recent_flow: gtk4::FlowBox,
    history_list: gtk4::ListBox,
    /// Titles of the chats currently listed in the sidebar, keyed by conversation id.
    row_titles: std::collections::HashMap<i64, String>,
    /// True while a background reconnect to `hyprpilotd` is in progress.
    reconnecting: bool,
    search_entry: gtk4::SearchEntry,
    search_results: Option<Vec<WireConversation>>,
    history_extra_pages: Vec<WireConversation>,
    history_has_more: bool,
    find_bar: gtk4::Box,
    find_entry: gtk4::SearchEntry,
    find_count_lbl: gtk4::Label,
    find_matches: Vec<gtk4::Widget>,
    find_idx: usize,
    content_stack: gtk4::Stack,
    msg_box: gtk4::Box,
    scrolled: gtk4::ScrolledWindow,
    composer: gtk4::TextView,
    send_btn: gtk4::Button,
    stop_btn: gtk4::Button,
    provider_dropdown: gtk4::DropDown,
    provider_ids: Vec<String>,
    model_dropdown: gtk4::DropDown,
    model_ids: Vec<String>,
    web_btn: gtk4::ToggleButton,
    agent_btn: gtk4::ToggleButton,
    failover_btn: gtk4::ToggleButton,
    agent_prompt_banner: gtk4::Box,
    agent_prompt_icon: gtk4::Image,
    agent_prompt_title: gtk4::Label,
    agent_prompt_badge: gtk4::Label,
    agent_from_row: gtk4::Box,
    agent_from_lbl: gtk4::Label,
    agent_prompt_cmd: gtk4::Label,
    agent_prompt_detail: gtk4::Label,
    agent_password_entry: gtk4::PasswordEntry,
    agent_approve_btn: gtk4::Button,
    pending_agent_request_id: Option<u64>,
    pending_agent_conv_id: Option<i64>,
    last_responded_agent_request_id: Option<u64>,
    hint_keys: gtk4::Label,
    status_lbl: gtk4::Label,
    toast_until: Option<std::time::Instant>,
    /// Set by Edit on an earlier user message: (conversation, messages kept before it).
    /// The next Send then branches the chat instead of appending to it.
    branch_target: Option<(i64, usize)>,
    edit_banner: gtk4::Box,
    prompt_history: Vec<String>,
    prompt_history_idx: Option<usize>,
}

impl NativeChatPane {
    pub fn new(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> Self {
        Self::new_with_sync(config, runtime, true)
    }

    pub fn new_with_sync(
        config: Rc<RefCell<AppConfig>>,
        _runtime: Rc<Runtime>,
        enable_daemon: bool,
    ) -> Self {
        // ------------------------------------------------------------------
        // Claude-style Left Sidebar
        // ------------------------------------------------------------------
        let sidebar = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        sidebar.add_css_class("claude-sidebar");

        // Brand row is sized to line up with the 56px header bar on the right.
        let brand_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        brand_row.add_css_class("hypr-sidebar-brand-row");
        let spark = gtk4::Label::new(Some("✦"));
        spark.add_css_class("claude-brand-spark");
        let brand = gtk4::Label::new(Some("HyprPilot"));
        brand.add_css_class("claude-brand");
        brand.set_hexpand(true);
        brand.set_halign(gtk4::Align::Start);
        brand_row.append(&spark);
        brand_row.append(&brand);

        // Primary action: quiet full-width button with a keycap hint instead of a loud fill.
        let new_chat_btn = gtk4::Button::new();
        new_chat_btn.add_css_class("claude-new-chat-btn");
        new_chat_btn.set_tooltip_text(Some("Start a fresh conversation (Ctrl+N)"));
        let new_chat_inner = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let new_chat_icon = gtk4::Image::from_icon_name("hp-new-chat-symbolic");
        let new_chat_lbl = gtk4::Label::new(Some("New chat"));
        new_chat_lbl.set_hexpand(true);
        new_chat_lbl.set_xalign(0.0);
        let new_chat_key = gtk4::Label::new(Some("Ctrl N"));
        new_chat_key.add_css_class("hypr-keycap");
        new_chat_inner.append(&new_chat_icon);
        new_chat_inner.append(&new_chat_lbl);
        new_chat_inner.append(&new_chat_key);
        new_chat_btn.set_child(Some(&new_chat_inner));

        let search_entry = gtk4::SearchEntry::new();
        search_entry.add_css_class("claude-sidebar-search");
        search_entry.set_placeholder_text(Some("Search chats"));
        search_entry.set_tooltip_text(Some("Search chats (Ctrl+G / Ctrl+K / F4)"));

        // Recents: one activatable row per chat, grouped by recency (Today, Yesterday, ...).
        // Using row activation (not buttons inside rows) gives arrow-key + Enter navigation.
        let history_list = gtk4::ListBox::new();
        history_list.set_selection_mode(gtk4::SelectionMode::None);
        history_list.set_activate_on_single_click(true);
        history_list.add_css_class("hypr-recents");
        history_list.update_property(&[gtk4::accessible::Property::Label("Recent chats")]);

        let hist_scroll = gtk4::ScrolledWindow::new();
        hist_scroll.set_vexpand(true);
        hist_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        hist_scroll.add_css_class("hypr-recents-scroll");
        hist_scroll.set_child(Some(&history_list));

        let top_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        top_box.add_css_class("hypr-sidebar-top");
        top_box.append(&brand_row);
        top_box.append(&new_chat_btn);
        top_box.append(&search_entry);

        sidebar.append(&top_box);
        sidebar.append(&hist_scroll);

        // ------------------------------------------------------------------
        // Main chat column
        //   * New chat: greeting + centered composer + suggestions (ChatGPT / Claude / Kimi)
        //   * Thread: centered reading column, composer docked at the bottom, floating
        //     "jump to latest" button (ChatGPT)
        // ------------------------------------------------------------------
        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.set_hexpand(true);
        root.add_css_class("hypr-chat-root");

        // In-thread Ctrl+F find bar (hidden until invoked)
        let find_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        find_bar.add_css_class("hypr-find-bar");
        find_bar.set_visible(false);
        let find_entry = gtk4::SearchEntry::new();
        find_entry.set_hexpand(true);
        find_entry.set_placeholder_text(Some(
            "Find in conversation (Enter next · Shift+Enter prev · Esc close)",
        ));
        let find_count_lbl = gtk4::Label::new(Some("0 / 0"));
        find_count_lbl.add_css_class("hypr-find-count");
        let find_prev_btn = gtk4::Button::from_icon_name("hp-chevron-up-symbolic");
        find_prev_btn.add_css_class("flat");
        find_prev_btn.set_tooltip_text(Some("Previous match (Shift+Enter)"));
        let find_next_btn = gtk4::Button::from_icon_name("hp-chevron-down-symbolic");
        find_next_btn.add_css_class("flat");
        find_next_btn.set_tooltip_text(Some("Next match (Enter)"));
        let find_close_btn = gtk4::Button::from_icon_name("hp-close-symbolic");
        find_close_btn.add_css_class("flat");
        find_close_btn.set_tooltip_text(Some("Close find bar (Esc)"));
        find_bar.append(&find_entry);
        find_bar.append(&find_count_lbl);
        find_bar.append(&find_prev_btn);
        find_bar.append(&find_next_btn);
        find_bar.append(&find_close_btn);

        let content_stack = gtk4::Stack::new();
        content_stack.set_vexpand(true);
        content_stack.set_hexpand(true);
        content_stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
        content_stack.set_transition_duration(160);

        // Welcome page
        let welcome_clamp = adw::Clamp::new();
        welcome_clamp.set_maximum_size(780);
        welcome_clamp.set_tightening_threshold(600);

        let welcome_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        welcome_box.add_css_class("hypr-welcome");
        welcome_box.set_valign(gtk4::Align::Center);
        welcome_box.set_vexpand(true);

        // Last few recent chats above the greeting when a new chat is open
        let welcome_recent_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        welcome_recent_box.add_css_class("hypr-welcome-recent");
        welcome_recent_box.set_visible(false);

        let welcome_recent_lbl = gtk4::Label::new(Some("RECENT CHATS"));
        welcome_recent_lbl.add_css_class("hypr-welcome-recent-heading");
        welcome_recent_lbl.set_halign(gtk4::Align::Start);

        let welcome_recent_flow = gtk4::FlowBox::new();
        welcome_recent_flow.set_selection_mode(gtk4::SelectionMode::None);
        welcome_recent_flow.set_homogeneous(true);
        welcome_recent_flow.set_max_children_per_line(3);
        welcome_recent_flow.set_min_children_per_line(1);
        welcome_recent_flow.set_row_spacing(8);
        welcome_recent_flow.set_column_spacing(8);
        welcome_recent_flow.add_css_class("hypr-welcome-recent-grid");

        welcome_recent_box.append(&welcome_recent_lbl);
        welcome_recent_box.append(&welcome_recent_flow);

        let greet_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        greet_row.set_halign(gtk4::Align::Center);
        let w_spark = gtk4::Label::new(Some("✦"));
        w_spark.add_css_class("hypr-welcome-spark");
        let w_title = gtk4::Label::new(Some(greeting_for_hour(chrono::Timelike::hour(
            &chrono::Local::now(),
        ))));
        w_title.add_css_class("hypr-welcome-title");
        greet_row.append(&w_spark);
        greet_row.append(&w_title);

        let w_sub = gtk4::Label::new(Some("What can I help you with?"));
        w_sub.add_css_class("hypr-welcome-sub");

        // The composer is re-parented here while the chat is empty.
        let welcome_composer_slot = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        welcome_composer_slot.add_css_class("hypr-welcome-composer-slot");

        let chips_flow = gtk4::FlowBox::new();
        chips_flow.set_selection_mode(gtk4::SelectionMode::None);
        chips_flow.set_homogeneous(false);
        chips_flow.set_max_children_per_line(4);
        chips_flow.set_min_children_per_line(2);
        chips_flow.set_row_spacing(8);
        chips_flow.set_column_spacing(8);
        chips_flow.set_halign(gtk4::Align::Center);
        chips_flow.add_css_class("hypr-suggestions");

        let mut chip_buttons: Vec<(gtk4::Button, &'static str)> = Vec::new();
        for (title, prompt) in
            crate::context::welcome_suggestions(crate::context::detect_environment())
        {
            let btn = gtk4::Button::with_label(title);
            btn.add_css_class("suggestion-chip");
            btn.set_tooltip_text(Some(prompt));
            chips_flow.insert(&btn, -1);
            chip_buttons.push((btn, *prompt));
        }

        // First-run API key onboarding CTA (shown only when active provider needs a key)
        let onboarding_card = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        onboarding_card.add_css_class("hypr-onboarding-card");
        onboarding_card.set_valign(gtk4::Align::Center);
        let ob_text_col = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
        ob_text_col.set_hexpand(true);
        let ob_title = gtk4::Label::new(Some("Connect an AI provider to start chatting"));
        ob_title.add_css_class("hypr-onboarding-title");
        ob_title.set_xalign(0.0);
        let ob_sub = gtk4::Label::new(Some(
            "Free tiers on Google Gemini, Groq, and OpenRouter — or run Ollama locally with no key.",
        ));
        ob_sub.add_css_class("hypr-onboarding-sub");
        ob_sub.set_xalign(0.0);
        ob_sub.set_wrap(true);
        ob_text_col.append(&ob_title);
        ob_text_col.append(&ob_sub);

        let ob_guide_btn = gtk4::Button::with_label("Setup Guide");
        ob_guide_btn.add_css_class("flat");
        ob_guide_btn.add_css_class("hypr-edit-banner-cancel");
        ob_guide_btn.set_valign(gtk4::Align::Center);

        let ob_settings_btn = gtk4::Button::with_label("Add API Key");
        ob_settings_btn.add_css_class("flat");
        ob_settings_btn.add_css_class("hypr-update-action-btn");
        ob_settings_btn.set_valign(gtk4::Align::Center);

        onboarding_card.append(&ob_text_col);
        onboarding_card.append(&ob_guide_btn);
        onboarding_card.append(&ob_settings_btn);
        let initial_needs_key = config
            .borrow()
            .active_provider()
            .is_some_and(|p| p.auth_mode.requires_token() && p.token.trim().is_empty());
        onboarding_card.set_visible(initial_needs_key);

        welcome_box.append(&greet_row);
        welcome_box.append(&w_sub);
        welcome_box.append(&welcome_composer_slot);
        welcome_box.append(&onboarding_card);
        welcome_box.append(&chips_flow);
        welcome_box.append(&welcome_recent_box);
        welcome_clamp.set_child(Some(&welcome_box));

        let welcome_scroll = gtk4::ScrolledWindow::new();
        welcome_scroll.set_vexpand(true);
        welcome_scroll.set_hexpand(true);
        welcome_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        welcome_scroll.set_child(Some(&welcome_clamp));

        // Thread page
        let msg_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        msg_box.add_css_class("hypr-thread");

        let thread_clamp = adw::Clamp::new();
        thread_clamp.set_maximum_size(780);
        thread_clamp.set_tightening_threshold(600);
        thread_clamp.set_child(Some(&msg_box));

        let scrolled = gtk4::ScrolledWindow::new();
        scrolled.set_vexpand(true);
        scrolled.set_hexpand(true);
        scrolled.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        scrolled.set_child(Some(&thread_clamp));

        let jump_btn = gtk4::Button::from_icon_name("hp-arrow-down-symbolic");
        jump_btn.add_css_class("hypr-jump-latest");
        jump_btn.add_css_class("circular");
        jump_btn.set_tooltip_text(Some("Jump to latest"));
        jump_btn.update_property(&[gtk4::accessible::Property::Label("Jump to latest message")]);
        jump_btn.set_halign(gtk4::Align::Center);
        jump_btn.set_valign(gtk4::Align::End);
        jump_btn.set_margin_bottom(14);
        jump_btn.set_visible(false);

        let thread_overlay = gtk4::Overlay::new();
        thread_overlay.set_child(Some(&scrolled));
        thread_overlay.add_overlay(&jump_btn);

        {
            let adj = scrolled.vadjustment();
            let jb = jump_btn.clone();
            let update = move |a: &gtk4::Adjustment| {
                let far = a.upper() - (a.value() + a.page_size()) > 160.0;
                if jb.is_visible() != far {
                    jb.set_visible(far);
                }
            };
            let u1 = update.clone();
            adj.connect_value_changed(move |a| u1(a));
            adj.connect_changed(move |a| update(a));
        }
        {
            let sc = scrolled.clone();
            jump_btn.connect_clicked(move |_| {
                let adj = sc.vadjustment();
                adj.set_value(adj.upper() - adj.page_size());
            });
        }

        content_stack.add_named(&welcome_scroll, Some("welcome"));
        content_stack.add_named(&thread_overlay, Some("thread"));
        content_stack.set_visible_child_name("welcome");

        // Composer card
        let composer_clamp = adw::Clamp::new();
        composer_clamp.set_maximum_size(780);
        composer_clamp.set_tightening_threshold(600);

        let composer_outer = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        composer_outer.add_css_class("hypr-composer-outer");

        let status_lbl = gtk4::Label::new(None);
        status_lbl.add_css_class("hypr-composer-status");
        status_lbl.set_halign(gtk4::Align::Center);
        status_lbl.set_single_line_mode(true);
        status_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        status_lbl.set_max_width_chars(82);
        status_lbl.set_visible(false);

        let composer_card = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        composer_card.add_css_class("composer-card");

        // "Editing an earlier message" banner (ChatGPT/Claude edit): Send branches the chat.
        let edit_banner = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        edit_banner.add_css_class("hypr-edit-banner");
        edit_banner.set_visible(false);
        let edit_icon = gtk4::Image::from_icon_name("hp-edit-symbolic");
        let edit_lbl = gtk4::Label::new(Some(
            "Editing an earlier message — Send starts a new branch; the original chat is kept",
        ));
        edit_lbl.add_css_class("hypr-edit-banner-text");
        edit_lbl.set_hexpand(true);
        edit_lbl.set_xalign(0.0);
        edit_lbl.set_wrap(true);
        let edit_cancel = gtk4::Button::with_label("Cancel");
        edit_cancel.add_css_class("flat");
        edit_cancel.add_css_class("hypr-edit-banner-cancel");
        edit_cancel.set_tooltip_text(Some("Cancel editing and return to current chat"));
        edit_banner.append(&edit_icon);
        edit_banner.append(&edit_lbl);
        edit_banner.append(&edit_cancel);
        composer_card.append(&edit_banner);

        let composer = gtk4::TextView::new();
        composer.add_css_class("composer-textview");
        composer.set_wrap_mode(gtk4::WrapMode::WordChar);
        composer.set_hexpand(true);
        composer.set_accepts_tab(false);
        composer.set_top_margin(6);
        composer.set_bottom_margin(6);
        composer.set_left_margin(10);
        composer.set_right_margin(10);
        composer.set_pixels_inside_wrap(3);
        composer.update_property(&[gtk4::accessible::Property::Label("Message HyprPilot")]);

        let comp_scroll = gtk4::ScrolledWindow::new();
        comp_scroll.set_hexpand(true);
        comp_scroll.set_min_content_height(40);
        comp_scroll.set_max_content_height(200);
        comp_scroll.set_propagate_natural_height(true);
        comp_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        comp_scroll.set_child(Some(&composer));

        let placeholder_lbl = gtk4::Label::new(Some("Message HyprPilot"));
        placeholder_lbl.add_css_class("hypr-composer-placeholder");
        placeholder_lbl.set_halign(gtk4::Align::Start);
        placeholder_lbl.set_valign(gtk4::Align::Start);
        placeholder_lbl.set_margin_start(10);
        placeholder_lbl.set_margin_top(6);
        placeholder_lbl.set_can_target(false);

        let composer_overlay = gtk4::Overlay::new();
        composer_overlay.set_hexpand(true);
        composer_overlay.set_child(Some(&comp_scroll));
        composer_overlay.add_overlay(&placeholder_lbl);

        let controls = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        controls.add_css_class("composer-controls");

        let provider_dropdown = gtk4::DropDown::from_strings(&[]);
        provider_dropdown.add_css_class("hypr-composer-picker");
        provider_dropdown.set_tooltip_text(Some("Switch provider (Ctrl+P / F2)"));
        provider_dropdown.set_enable_search(true);
        provider_dropdown.set_valign(gtk4::Align::Center);
        {
            let prov_btn_factory = gtk4::SignalListItemFactory::new();
            prov_btn_factory.connect_setup(|_, list_item| {
                let Some(item) = list_item.downcast_ref::<gtk4::ListItem>() else {
                    return;
                };
                let lbl = gtk4::Label::new(None);
                lbl.set_xalign(0.0);
                lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
                lbl.set_max_width_chars(16);
                item.set_child(Some(&lbl));
            });
            prov_btn_factory.connect_bind(|_, list_item| {
                let Some(item) = list_item.downcast_ref::<gtk4::ListItem>() else {
                    return;
                };
                let Some(obj) = item.item().and_downcast::<gtk4::StringObject>() else {
                    return;
                };
                if let Some(lbl) = item.child().and_downcast::<gtk4::Label>() {
                    lbl.set_text(&obj.string());
                }
            });
            provider_dropdown.set_factory(Some(&prov_btn_factory));

            let cfg_for_factory = config.clone();
            let prov_factory = gtk4::SignalListItemFactory::new();
            prov_factory.connect_setup(|_, list_item| {
                let Some(item) = list_item.downcast_ref::<gtk4::ListItem>() else {
                    return;
                };
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
                row.add_css_class("hypr-picker-row");
                let name_lbl = gtk4::Label::new(None);
                name_lbl.set_xalign(0.0);
                name_lbl.set_hexpand(true);
                name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                let badge = gtk4::Label::new(Some("No key"));
                badge.add_css_class("hypr-picker-nokey-badge");
                badge.set_visible(false);
                row.append(&name_lbl);
                row.append(&badge);
                item.set_child(Some(&row));
            });
            prov_factory.connect_bind(move |_, list_item| {
                let Some(item) = list_item.downcast_ref::<gtk4::ListItem>() else {
                    return;
                };
                let Some(obj) = item.item().and_downcast::<gtk4::StringObject>() else {
                    return;
                };
                let Some(row) = item.child().and_downcast::<gtk4::Box>() else {
                    return;
                };
                let name = obj.string().to_string();
                let configured = cfg_for_factory
                    .borrow()
                    .providers
                    .iter()
                    .find(|p| p.name == name)
                    .map(|p| p.is_configured())
                    .unwrap_or(true);
                if let Some(name_lbl) = row.first_child().and_downcast::<gtk4::Label>() {
                    name_lbl.set_text(&name);
                }
                if let Some(badge) = row.last_child().and_downcast::<gtk4::Label>() {
                    badge.set_visible(!configured);
                }
                if configured {
                    row.remove_css_class("hypr-provider-unconfigured");
                } else {
                    row.add_css_class("hypr-provider-unconfigured");
                }
            });
            provider_dropdown.set_list_factory(Some(&prov_factory));
        }

        let model_dropdown = gtk4::DropDown::from_strings(&[]);
        model_dropdown.add_css_class("hypr-composer-picker");
        model_dropdown.set_tooltip_text(Some("Switch model (Ctrl+M / F3)"));
        model_dropdown.set_enable_search(true);
        model_dropdown.set_valign(gtk4::Align::Center);
        {
            let model_btn_factory = gtk4::SignalListItemFactory::new();
            model_btn_factory.connect_setup(|_, list_item| {
                let Some(item) = list_item.downcast_ref::<gtk4::ListItem>() else {
                    return;
                };
                let lbl = gtk4::Label::new(None);
                lbl.set_xalign(0.0);
                lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
                lbl.set_max_width_chars(24);
                item.set_child(Some(&lbl));
            });
            model_btn_factory.connect_bind(|_, list_item| {
                let Some(item) = list_item.downcast_ref::<gtk4::ListItem>() else {
                    return;
                };
                let Some(obj) = item.item().and_downcast::<gtk4::StringObject>() else {
                    return;
                };
                if let Some(lbl) = item.child().and_downcast::<gtk4::Label>() {
                    lbl.set_text(&obj.string());
                }
            });
            model_dropdown.set_factory(Some(&model_btn_factory));

            let model_factory = gtk4::SignalListItemFactory::new();
            model_factory.connect_setup(|_, list_item| {
                let Some(item) = list_item.downcast_ref::<gtk4::ListItem>() else {
                    return;
                };
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
                row.add_css_class("hypr-picker-row");
                let name_lbl = gtk4::Label::new(None);
                name_lbl.set_xalign(0.0);
                name_lbl.set_hexpand(true);
                name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                let tier_lbl = gtk4::Label::new(None);
                tier_lbl.add_css_class("hypr-tier-badge");
                row.append(&name_lbl);
                row.append(&tier_lbl);
                item.set_child(Some(&row));
            });
            model_factory.connect_bind(|_, list_item| {
                let Some(item) = list_item.downcast_ref::<gtk4::ListItem>() else {
                    return;
                };
                let Some(obj) = item.item().and_downcast::<gtk4::StringObject>() else {
                    return;
                };
                let Some(row) = item.child().and_downcast::<gtk4::Box>() else {
                    return;
                };
                let model_id = obj.string().to_string();
                let tier = crate::ai::models::classify_model_tier(&model_id);
                let tier_class = match tier {
                    crate::ai::models::ModelTier::Free => "hypr-tier-free",
                    crate::ai::models::ModelTier::Fast => "hypr-tier-fast",
                    crate::ai::models::ModelTier::Standard => "hypr-tier-std",
                    crate::ai::models::ModelTier::Flagship => "hypr-tier-flagship",
                };
                for cls in [
                    "hypr-tier-free",
                    "hypr-tier-fast",
                    "hypr-tier-std",
                    "hypr-tier-flagship",
                ] {
                    row.remove_css_class(cls);
                }
                row.add_css_class(tier_class);
                if let Some(name_lbl) = row.first_child().and_downcast::<gtk4::Label>() {
                    name_lbl.set_text(&model_id);
                }
                if let Some(tier_lbl) = row.last_child().and_downcast::<gtk4::Label>() {
                    tier_lbl.set_text(tier.label());
                }
            });
            model_dropdown.set_list_factory(Some(&model_factory));
        }

        let attach_chips_box = gtk4::FlowBox::new();
        attach_chips_box.set_selection_mode(gtk4::SelectionMode::None);
        attach_chips_box.set_row_spacing(6);
        attach_chips_box.set_column_spacing(6);
        attach_chips_box.add_css_class("hypr-attach-chips");
        attach_chips_box.set_visible(false);

        let attach_btn = gtk4::Button::from_icon_name("hp-plus-symbolic");
        attach_btn.add_css_class("flat");
        attach_btn.add_css_class("hypr-attach-btn");
        attach_btn.set_valign(gtk4::Align::Center);
        attach_btn.set_tooltip_text(Some("Attach file or image (PNG/JPG/WebP, PDF, code/text)"));

        let web_btn = gtk4::ToggleButton::with_label("Web");
        web_btn.add_css_class("hypr-mode-chip");
        web_btn.add_css_class("hypr-web-chip");
        web_btn.set_valign(gtk4::Align::Center);
        web_btn.set_tooltip_text(Some(
            "Live Web Search & Weather (Alt+W): fetch real-time forecasts, news, and public pages automatically",
        ));
        web_btn.set_active(config.borrow().web_search_enabled);

        let agent_btn = gtk4::ToggleButton::with_label("Agent");
        agent_btn.add_css_class("hypr-mode-chip");
        agent_btn.add_css_class("hypr-agent-chip");
        agent_btn.set_valign(gtk4::Align::Center);
        agent_btn.set_tooltip_text(Some(
            "System Agent Mode (Alt+A): auto-runs read & new-file tools, SSH diffs; asks permission before modifying/deleting",
        ));
        agent_btn.set_active(config.borrow().agent_mode);

        let failover_btn = gtk4::ToggleButton::with_label("Failover");
        failover_btn.add_css_class("hypr-mode-chip");
        failover_btn.add_css_class("hypr-failover-chip");
        failover_btn.set_valign(gtk4::Align::Center);
        failover_btn.set_tooltip_text(Some(
            "Auto-Failover Mode (Alt+F): retry the same model once on token/quota limits, then switch to another configured provider/model",
        ));
        failover_btn.set_active(config.borrow().auto_failover);

        let controls_spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        controls_spacer.set_hexpand(true);

        let stop_btn = gtk4::Button::from_icon_name("hp-stop-symbolic");
        stop_btn.add_css_class("hypr-stop-btn");
        stop_btn.add_css_class("circular");
        stop_btn.set_valign(gtk4::Align::Center);
        stop_btn.set_tooltip_text(Some("Stop generating (Ctrl+X)"));
        stop_btn.set_visible(false);

        let send_btn = gtk4::Button::from_icon_name("hp-send-symbolic");
        send_btn.add_css_class("hypr-send-btn");
        send_btn.add_css_class("circular");
        send_btn.set_valign(gtk4::Align::Center);
        send_btn.set_tooltip_text(Some("Send (Enter)"));
        send_btn.update_property(&[gtk4::accessible::Property::Label("Send message")]);
        send_btn.set_sensitive(false);

        controls.append(&attach_btn);
        controls.append(&web_btn);
        controls.append(&agent_btn);
        controls.append(&failover_btn);
        controls.append(&controls_spacer);
        controls.append(&provider_dropdown);
        controls.append(&model_dropdown);
        controls.append(&stop_btn);
        controls.append(&send_btn);

        composer_card.append(&attach_chips_box);
        composer_card.append(&composer_overlay);
        composer_card.append(&controls);

        // Quiet key hint under the composer; only warn when no provider is configured.
        let has_provider = config.borrow().active_provider().is_some();
        let w_badge = gtk4::Label::new(Some("No provider configured — open Settings (Ctrl+,)"));
        w_badge.add_css_class("hypr-composer-hint-model");
        w_badge.set_visible(!has_provider);
        let hint_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        hint_row.add_css_class("hypr-composer-hint");
        hint_row.set_halign(gtk4::Align::Center);
        let hint_keys = gtk4::Label::new(Some("Enter to send · Shift+Enter for a new line"));
        hint_keys.set_visible(has_provider);
        hint_row.append(&w_badge);
        hint_row.append(&hint_keys);

        // Interactive System Agent banner (shown when a mutating command needs approval or
        // an SSH host requires an interactive masked password).
        let agent_prompt_banner = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        agent_prompt_banner.add_css_class("hypr-agent-banner");
        agent_prompt_banner.set_visible(false);

        let agent_hdr = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let agent_prompt_icon = gtk4::Image::from_icon_name("hp-warning-symbolic");
        agent_prompt_icon.add_css_class("hypr-agent-banner-icon");
        agent_prompt_icon.set_valign(gtk4::Align::Center);
        let agent_prompt_title = gtk4::Label::new(None);
        agent_prompt_title.add_css_class("hypr-agent-banner-title");
        agent_prompt_title.set_xalign(0.0);
        agent_prompt_title.set_hexpand(true);
        agent_prompt_title.set_wrap(true);
        let agent_prompt_badge = gtk4::Label::new(Some("Approval Required"));
        agent_prompt_badge.add_css_class("hypr-agent-badge");
        agent_prompt_badge.set_valign(gtk4::Align::Center);
        agent_hdr.append(&agent_prompt_icon);
        agent_hdr.append(&agent_prompt_title);
        agent_hdr.append(&agent_prompt_badge);

        let agent_from_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        agent_from_row.set_visible(false);
        let agent_from_lbl = gtk4::Label::new(None);
        agent_from_lbl.add_css_class("hypr-agent-from-badge");
        agent_from_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        agent_from_lbl.set_xalign(0.0);
        agent_from_lbl.set_hexpand(true);
        let agent_jump_btn = gtk4::Button::with_label("Jump to chat");
        agent_jump_btn.add_css_class("flat");
        agent_jump_btn.add_css_class("hypr-action-pill");
        agent_jump_btn.set_tooltip_text(Some("Switch to the chat that requested this action"));
        agent_from_row.append(&agent_from_lbl);
        agent_from_row.append(&agent_jump_btn);

        let agent_prompt_cmd = gtk4::Label::new(None);
        agent_prompt_cmd.add_css_class("hypr-agent-banner-cmd");
        agent_prompt_cmd.set_xalign(0.0);
        agent_prompt_cmd.set_wrap(true);
        agent_prompt_cmd.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        agent_prompt_cmd.set_selectable(true);

        let agent_prompt_detail = gtk4::Label::new(None);
        agent_prompt_detail.add_css_class("hypr-agent-banner-desc");
        agent_prompt_detail.set_xalign(0.0);
        agent_prompt_detail.set_wrap(true);
        agent_prompt_detail.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        agent_prompt_detail.set_selectable(true);

        let agent_password_entry = gtk4::PasswordEntry::new();
        agent_password_entry.add_css_class("hypr-agent-password");
        agent_password_entry.set_show_peek_icon(true);
        agent_password_entry.set_placeholder_text(Some("Enter SSH password (never saved)"));
        agent_password_entry.set_visible(false);

        let agent_btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let agent_hint_lbl = gtk4::Label::new(Some("Read-only & new files run automatically"));
        agent_hint_lbl.add_css_class("hypr-composer-hint");
        agent_hint_lbl.set_hexpand(true);
        agent_hint_lbl.set_xalign(0.0);
        let agent_reject_btn = gtk4::Button::with_label("Reject");
        agent_reject_btn.add_css_class("flat");
        agent_reject_btn.add_css_class("hypr-agent-reject");
        let agent_approve_btn = gtk4::Button::with_label("Approve");
        agent_approve_btn.add_css_class("hypr-agent-approve");
        agent_btn_row.append(&agent_hint_lbl);
        agent_btn_row.append(&agent_reject_btn);
        agent_btn_row.append(&agent_approve_btn);

        agent_prompt_banner.append(&agent_hdr);
        agent_prompt_banner.append(&agent_from_row);
        agent_prompt_banner.append(&agent_prompt_cmd);
        agent_prompt_banner.append(&agent_prompt_detail);
        agent_prompt_banner.append(&agent_password_entry);
        agent_prompt_banner.append(&agent_btn_row);

        composer_outer.append(&status_lbl);
        composer_outer.append(&agent_prompt_banner);
        composer_outer.append(&composer_card);
        composer_outer.append(&hint_row);
        composer_clamp.set_child(Some(&composer_outer));

        // The thread and composer grow with the window (see `thread_column_width`). The
        // viewport reports its width through the horizontal adjustment on every resize, so this
        // costs nothing while idle (no tick callback).
        {
            let thread_clamp = thread_clamp.clone();
            let composer_clamp = composer_clamp.clone();
            scrolled.hadjustment().connect_changed(move |adj| {
                let width = adj.page_size() as i32;
                if width <= 0 {
                    return;
                }
                let target = thread_column_width(width);
                if thread_clamp.maximum_size() != target {
                    thread_clamp.set_maximum_size(target);
                    composer_clamp.set_maximum_size(target);
                    thread_clamp.set_tightening_threshold(target);
                    composer_clamp.set_tightening_threshold(target);
                }
            });
        }

        // Bottom dock used once a conversation is open.
        let composer_dock = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        composer_dock.add_css_class("hypr-composer-dock");

        root.append(&find_bar);
        root.append(&content_stack);
        root.append(&composer_dock);

        // Drag-and-drop file/image attachment support over the chat pane
        let drop_target =
            gtk4::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        drop_target.set_types(&[gdk::FileList::static_type(), gtk4::gio::File::static_type()]);
        {
            let cc = composer_card.clone();
            drop_target.connect_enter(move |_, _, _| {
                cc.add_css_class("hypr-drop-active");
                gdk::DragAction::COPY
            });
        }
        {
            let cc = composer_card.clone();
            drop_target.connect_leave(move |_| {
                cc.remove_css_class("hypr-drop-active");
            });
        }
        root.add_controller(drop_target.clone());

        // Move the composer between the welcome page (centered) and the bottom dock.
        {
            let place: Rc<dyn Fn(&gtk4::Stack)> = {
                let composer_clamp = composer_clamp.clone();
                let slot = welcome_composer_slot.clone();
                let dock = composer_dock.clone();
                Rc::new(move |stack: &gtk4::Stack| {
                    let target = if stack.visible_child_name().as_deref() == Some("welcome") {
                        &slot
                    } else {
                        &dock
                    };
                    let current = composer_clamp.parent();
                    if current.as_ref() == Some(target.upcast_ref::<gtk4::Widget>()) {
                        return;
                    }
                    if let Some(parent) = current.and_then(|p| p.downcast::<gtk4::Box>().ok()) {
                        parent.remove(&composer_clamp);
                    }
                    target.append(&composer_clamp);
                    dock.set_visible(target == &dock);
                })
            };
            place(&content_stack);
            content_stack.connect_visible_child_name_notify(move |st| place(st));
        }

        // The daemon connection (which may spawn `hyprpilotd` and poll for its socket) runs on
        // a worker thread after construction so the window paints immediately.
        let db_search = if enable_daemon {
            HistoryDb::open_default().ok()
        } else {
            None
        };
        let initial_history: Vec<WireConversation> = db_search
            .as_ref()
            .and_then(|db| db.list_conversations("").ok())
            .map(|rows| rows.into_iter().map(WireConversation::from).collect())
            .unwrap_or_default();
        let initial_has_more = initial_history.len() >= 100;

        let state = Rc::new(RefCell::new(ChatState {
            daemon: None,
            db_search,
            active_conversation_id: None,
            messages: Vec::new(),
            history: initial_history,
            active_streams: Vec::new(),
            current_streaming: false,
            pending_send: false,
            pending_attachments: Vec::new(),
            attach_chips_box,
            live_text: String::new(),
            tool_trace: Vec::new(),
            live_holotable: None,
            live_holo_slot: None,
            live_model: String::new(),
            live_model_chip: None,
            live_label: None,
            live_render_pending: false,
            syncing: false,
            w_badge,
            onboarding_card,
            on_open_settings: None,
            on_open_guide: None,
            sidebar_open: true,
            welcome_recent_box,
            welcome_recent_flow,
            history_list: history_list.clone(),
            row_titles: std::collections::HashMap::new(),
            reconnecting: false,
            search_entry: search_entry.clone(),
            search_results: None,
            history_extra_pages: Vec::new(),
            history_has_more: initial_has_more,
            find_bar: find_bar.clone(),
            find_entry: find_entry.clone(),
            find_count_lbl,
            find_matches: Vec::new(),
            find_idx: 0,
            content_stack,
            msg_box,
            scrolled,
            composer: composer.clone(),
            send_btn: send_btn.clone(),
            stop_btn: stop_btn.clone(),
            provider_dropdown: provider_dropdown.clone(),
            provider_ids: Vec::new(),
            model_dropdown: model_dropdown.clone(),
            model_ids: Vec::new(),
            web_btn: web_btn.clone(),
            agent_btn: agent_btn.clone(),
            failover_btn: failover_btn.clone(),
            agent_prompt_banner,
            agent_prompt_icon,
            agent_prompt_title,
            agent_prompt_badge,
            agent_from_row,
            agent_from_lbl,
            agent_prompt_cmd,
            agent_prompt_detail,
            agent_password_entry: agent_password_entry.clone(),
            agent_approve_btn: agent_approve_btn.clone(),
            pending_agent_request_id: None,
            pending_agent_conv_id: None,
            last_responded_agent_request_id: None,
            hint_keys,
            status_lbl,
            toast_until: None,
            branch_target: None,
            edit_banner,
            prompt_history: Vec::new(),
            prompt_history_idx: None,
        }));

        let pane = Self {
            root,
            sidebar,
            state,
            config,
            on_title_change: Rc::new(RefCell::new(None)),
            on_preview: Rc::new(RefCell::new(None)),
            on_bg_activity: Rc::new(RefCell::new(None)),
            on_conversation_opened: Rc::new(RefCell::new(None)),
        };

        {
            let pane_rows = pane.clone();
            history_list.connect_row_activated(move |_, row| {
                let Some(id) = row
                    .widget_name()
                    .strip_prefix(RECENT_ROW_PREFIX)
                    .and_then(|v| v.parse::<i64>().ok())
                else {
                    return;
                };
                let title = pane_rows
                    .state
                    .borrow()
                    .row_titles
                    .get(&id)
                    .cloned()
                    .unwrap_or_else(|| "Chat".to_string());
                pane_rows.load_conversation(id, &title);
            });
        }

        {
            let pane_cancel = pane.clone();
            edit_cancel.connect_clicked(move |_| {
                pane_cancel.set_branch_target(None);
                pane_cancel.state.borrow().composer.buffer().set_text("");
            });
        }
        {
            let pane_web = pane.clone();
            web_btn.connect_toggled(move |b| {
                if pane_web.state.borrow().syncing {
                    return;
                }
                let active = b.is_active();
                if pane_web.state.borrow().daemon.is_some() {
                    pane_web.config.borrow_mut().web_search_enabled = active;
                    pane_web.send_daemon(DaemonCmd::SetWebSearch { enabled: active });
                } else {
                    pane_web.update_config_offline(|c| c.web_search_enabled = active);
                }
            });
        }
        {
            let pane_agent = pane.clone();
            agent_btn.connect_toggled(move |b| {
                if pane_agent.state.borrow().syncing {
                    return;
                }
                let active = b.is_active();
                if pane_agent.state.borrow().daemon.is_some() {
                    pane_agent.config.borrow_mut().agent_mode = active;
                    pane_agent.send_daemon(DaemonCmd::SetAgentMode { enabled: active });
                } else {
                    pane_agent.update_config_offline(|c| c.agent_mode = active);
                }
            });
        }
        {
            let pane_fo = pane.clone();
            failover_btn.connect_toggled(move |b| {
                if pane_fo.state.borrow().syncing {
                    return;
                }
                let active = b.is_active();
                if pane_fo.state.borrow().daemon.is_some() {
                    pane_fo.config.borrow_mut().auto_failover = active;
                    pane_fo.send_daemon(DaemonCmd::SetAutoFailover { enabled: active });
                } else {
                    pane_fo.update_config_offline(|c| c.auto_failover = active);
                }
            });
        }
        {
            let pane_ok = pane.clone();
            let submit_agent = Rc::new(move || {
                let (req_id, secret) = {
                    let mut st = pane_ok.state.borrow_mut();
                    let id = st.pending_agent_request_id.take();
                    if let Some(id_val) = id {
                        st.last_responded_agent_request_id = Some(id_val);
                    }
                    let sec = if st.agent_password_entry.is_visible() {
                        let s = st.agent_password_entry.text().to_string();
                        st.agent_password_entry.set_text("");
                        Some(s)
                    } else {
                        None
                    };
                    st.agent_prompt_banner.set_visible(false);
                    (id, sec)
                };
                if let Some(request_id) = req_id {
                    pane_ok.send_daemon(DaemonCmd::RespondAgentPrompt {
                        request_id,
                        approved: true,
                        secret,
                    });
                }
            });
            let s1 = submit_agent.clone();
            agent_approve_btn.connect_clicked(move |_| s1());
            let s2 = submit_agent.clone();
            agent_password_entry.connect_activate(move |_| s2());
        }
        {
            let pane_no = pane.clone();
            agent_reject_btn.connect_clicked(move |_| {
                pane_no.reject_pending_agent_prompt();
            });
        }
        {
            let pane_jump = pane.clone();
            agent_jump_btn.connect_clicked(move |_| {
                let cid_opt = pane_jump.state.borrow().pending_agent_conv_id;
                if let Some(cid) = cid_opt {
                    pane_jump.select_conversation_by_id(cid);
                }
            });
        }

        pane.sync_providers_from_config();
        {
            let st_rc = pane.state.clone();
            ob_settings_btn.connect_clicked(move |_| {
                let cb = st_rc.borrow().on_open_settings.clone();
                if let Some(f) = cb {
                    f();
                }
            });
        }
        {
            let st_rc = pane.state.clone();
            ob_guide_btn.connect_clicked(move |_| {
                let cb = st_rc.borrow().on_open_guide.clone();
                if let Some(f) = cb {
                    f();
                }
            });
        }

        {
            let pane_att = pane.clone();
            attach_btn.connect_clicked(move |btn| {
                let win = btn.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
                let dlg = gtk4::FileDialog::builder()
                    .title("Attach File or Image")
                    .modal(true)
                    .build();
                let pane_cb = pane_att.clone();
                dlg.open(win.as_ref(), gtk4::gio::Cancellable::NONE, move |res| {
                    if let Ok(file) = res {
                        if let Some(path) = file.path() {
                            pane_cb.attach_file_path(&path);
                        }
                    }
                });
            });
        }

        pane.refresh_history();
        {
            let pane_drop = pane.clone();
            let cc_drop = composer_card.clone();
            drop_target.connect_drop(move |_, value, _, _| {
                cc_drop.remove_css_class("hypr-drop-active");
                let mut attached = false;
                if let Ok(list) = value.get::<gdk::FileList>() {
                    for f in list.files() {
                        if let Some(p) = f.path() {
                            pane_drop.attach_file_path(&p);
                            attached = true;
                        }
                    }
                } else if let Ok(file) = value.get::<gtk4::gio::File>() {
                    if let Some(p) = file.path() {
                        pane_drop.attach_file_path(&p);
                        attached = true;
                    }
                }
                attached
            });
        }
        {
            let pane_find = pane.clone();
            find_entry.connect_search_changed(move |_| pane_find.run_find_in_thread());
            let pane_prev = pane.clone();
            find_prev_btn.connect_clicked(move |_| pane_prev.step_find_match(-1));
            let pane_next = pane.clone();
            find_next_btn.connect_clicked(move |_| pane_next.step_find_match(1));
            let pane_close = pane.clone();
            find_close_btn.connect_clicked(move |_| pane_close.close_find_bar());
            let fk = gtk4::EventControllerKey::new();
            let pane_fk = pane.clone();
            fk.connect_key_pressed(move |_, key, _, mods| match key {
                gdk::Key::Escape => {
                    pane_fk.close_find_bar();
                    gtk4::glib::Propagation::Stop
                }
                gdk::Key::Return | gdk::Key::KP_Enter => {
                    let delta = if mods.contains(gdk::ModifierType::SHIFT_MASK) {
                        -1
                    } else {
                        1
                    };
                    pane_fk.step_find_match(delta);
                    gtk4::glib::Propagation::Stop
                }
                _ => gtk4::glib::Propagation::Proceed,
            });
            find_entry.add_controller(fk);
        }
        pane.wire_signals(
            new_chat_btn,
            search_entry,
            send_btn,
            stop_btn,
            composer,
            placeholder_lbl,
            provider_dropdown,
            model_dropdown,
            chip_buttons,
        );

        if enable_daemon {
            pane.connect_daemon_in_background(true);
        }

        pane
    }

    fn attach_daemon_receiver(&self, mut rx: tokio::sync::mpsc::UnboundedReceiver<DaemonEvent>) {
        let pane_ev = self.clone();
        gtk4::glib::MainContext::default().spawn_local(async move {
            while let Some(ev) = rx.recv().await {
                // `Shutdown` is also sent when a newer build replaces the daemon, so it is
                // handled like a disconnect: the GUI must reconnect (spawning the new daemon)
                // instead of keeping a dead handle that silently drops every command.
                let lost = matches!(ev, DaemonEvent::Shutdown | DaemonEvent::Disconnected);
                pane_ev.handle_daemon_event(ev);
                if lost {
                    break;
                }
            }
            pane_ev.connect_daemon_in_background(false);
        });
    }

    /// Connects (or reconnects) to `hyprpilotd` on a worker thread with exponential backoff.
    /// `initial` is the first connection at startup: it tries immediately and shows a neutral
    /// "Connecting" status instead of the disconnect warning.
    fn connect_daemon_in_background(&self, initial: bool) {
        {
            let mut st = self.state.borrow_mut();
            st.reconnecting = true;
            st.daemon = None;
            st.current_streaming = false;
            st.live_label = None;
            st.active_streams.clear();
            st.stop_btn.set_visible(false);
            st.send_btn.set_visible(true);
            st.send_btn.set_sensitive(false);
            if initial {
                // Delay the startup connecting hint so fast local handshakes don't flash.
                st.status_lbl.set_visible(false);
                let pane_delay = self.clone();
                gtk4::glib::timeout_add_local_once(Duration::from_millis(250), move || {
                    let st = pane_delay.state.borrow();
                    if st.reconnecting && st.daemon.is_none() {
                        st.status_lbl.set_text("Connecting to hyprpilotd...");
                        st.status_lbl.set_visible(true);
                    }
                });
            } else {
                st.status_lbl
                    .set_text("Daemon disconnected — reconnecting...");
                st.status_lbl.set_visible(true);
            }
        }
        let pane = self.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            for attempt in 0..8u32 {
                if !(initial && attempt == 0) {
                    let delay = Duration::from_millis(150 * (1u64 << attempt.min(4)));
                    std::thread::sleep(delay);
                }
                if let Ok(conn) = connect_or_spawn_daemon(ClientKind::Gui) {
                    let _ = tx.send(Ok(conn));
                    return;
                }
            }
            let _ = tx.send(Err(()));
        });
        gtk4::glib::MainContext::default().spawn_local(async move {
            match rx.await {
                Ok(Ok((handle, new_rx))) => {
                    let prev_cid = {
                        let mut st = pane.state.borrow_mut();
                        st.reconnecting = false;
                        st.daemon = Some(handle.clone());
                        st.status_lbl.set_visible(false);
                        let buf = st.composer.buffer();
                        let has_text = !buf
                            .text(&buf.start_iter(), &buf.end_iter(), false)
                            .trim()
                            .is_empty();
                        st.send_btn.set_sensitive(has_text);
                        st.active_conversation_id
                    };
                    pane.attach_daemon_receiver(new_rx);
                    if prev_cid.is_some() {
                        handle.send(DaemonCmd::SelectConversation {
                            conversation_id: prev_cid,
                        });
                    }
                }
                _ => {
                    let mut st = pane.state.borrow_mut();
                    st.reconnecting = false;
                    st.status_lbl.set_text(
                        "Could not reconnect to hyprpilotd — showing saved chats; restart HyprPilot",
                    );
                    st.status_lbl.set_visible(true);
                }
            }
        });
    }

    /// Without a daemon the GUI writes `config.toml` itself: reload first so the change lands on
    /// the latest on-disk state rather than this window's possibly stale copy.
    fn update_config_offline(&self, change: impl FnOnce(&mut AppConfig)) {
        let mut c = self.config.borrow_mut();
        if let Ok(disk_cfg) = AppConfig::load() {
            *c = disk_cfg;
        }
        change(&mut c);
        let _ = c.save();
    }

    pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F) {
        *self.on_title_change.borrow_mut() = Some(Rc::new(cb));
    }

    pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F) {
        *self.on_preview.borrow_mut() = Some(Rc::new(cb));
    }

    /// Called whenever the user opens a chat (from Recents or New chat), so the window can
    /// bring the Chat view to the front and close an overlaid sidebar.
    pub fn set_on_conversation_opened<F: Fn() + 'static>(&self, cb: F) {
        *self.on_conversation_opened.borrow_mut() = Some(Rc::new(cb));
    }

    fn emit_conversation_opened(&self) {
        let cb = self.on_conversation_opened.borrow().clone();
        if let Some(cb) = cb {
            cb();
        }
    }

    pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F) {
        *self.on_bg_activity.borrow_mut() = Some(Rc::new(cb));
        self.emit_bg_activity();
    }

    pub fn notify_config_reloaded(&self) {
        self.send_daemon(DaemonCmd::ReloadConfig);
    }

    pub fn send_daemon_cmd(&self, cmd: DaemonCmd) {
        self.send_daemon(cmd);
    }

    pub fn select_active_portal(&self, id: &str) {
        self.send_daemon(DaemonCmd::SetActivePortal { id: id.to_string() });
    }

    fn send_daemon(&self, cmd: DaemonCmd) {
        if let Some(d) = &self.state.borrow().daemon {
            d.send(cmd);
        }
    }

    fn emit_bg_activity(&self) {
        let count = {
            let st = self.state.borrow();
            st.active_streams
                .iter()
                .filter(|s| Some(s.conversation_id) != st.active_conversation_id)
                .count()
        };
        if let Some(cb) = self.on_bg_activity.borrow().as_ref() {
            cb(count);
        }
    }

    fn emit_title(&self, title: &str) {
        if let Some(cb) = self.on_title_change.borrow().as_ref() {
            cb(title);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn wire_signals(
        &self,
        new_chat_btn: gtk4::Button,
        search_entry: gtk4::SearchEntry,
        send_btn: gtk4::Button,
        stop_btn: gtk4::Button,
        composer: gtk4::TextView,
        placeholder_lbl: gtk4::Label,
        provider_dropdown: gtk4::DropDown,
        model_dropdown: gtk4::DropDown,
        chip_buttons: Vec<(gtk4::Button, &'static str)>,
    ) {
        {
            let pane_buf = self.clone();
            let sb = send_btn.clone();
            let ph = placeholder_lbl.clone();
            composer.buffer().connect_changed(move |buf| {
                let raw = buf.text(&buf.start_iter(), &buf.end_iter(), false);
                ph.set_visible(raw.is_empty());
                let st = pane_buf.state.borrow();
                let connected = st.daemon.is_some();
                let idle = !st.current_streaming && !st.pending_send;
                let has_content = !raw.trim().is_empty() || !st.pending_attachments.is_empty();
                sb.set_sensitive(has_content && connected && idle);
            });
        }
        {
            let pane = self.clone();
            new_chat_btn.connect_clicked(move |_| pane.new_chat());
        }
        {
            let pane = self.clone();
            search_entry.connect_search_changed(move |se| {
                let q = se.text().to_string();
                let has_daemon = {
                    let mut st = pane.state.borrow_mut();
                    st.search_results = None;
                    st.history_extra_pages.clear();
                    st.daemon.is_some()
                };
                if has_daemon {
                    pane.send_daemon(DaemonCmd::SearchConversations {
                        query: q,
                        limit: 100,
                        offset: 0,
                    });
                }
                pane.refresh_history();
            });
        }
        {
            let pane = self.clone();
            provider_dropdown.connect_selected_notify(move |dd| {
                if pane.state.borrow().syncing {
                    return;
                }
                let idx = dd.selected() as usize;
                let id_opt = pane.state.borrow().provider_ids.get(idx).cloned();
                if let Some(id) = id_opt {
                    if pane.state.borrow().daemon.is_some() {
                        pane.send_daemon(DaemonCmd::SelectProvider { id });
                    } else {
                        pane.update_config_offline(|c| c.active_provider_id = id);
                    }
                }
            });
        }
        {
            let pane = self.clone();
            model_dropdown.connect_selected_notify(move |dd| {
                if pane.state.borrow().syncing {
                    return;
                }
                let idx = dd.selected() as usize;
                let model_opt = pane.state.borrow().model_ids.get(idx).cloned();
                if let Some(model_id) = model_opt {
                    if pane.state.borrow().daemon.is_some() {
                        pane.send_daemon(DaemonCmd::SelectModel { model: model_id });
                    } else {
                        pane.update_config_offline(|c| {
                            let active_id = c.active_provider_id.clone();
                            if let Some(p) = c.providers.iter_mut().find(|p| p.id == active_id) {
                                p.model = model_id;
                            }
                        });
                    }
                }
            });
        }
        {
            let pane = self.clone();
            send_btn.connect_clicked(move |_| pane.send_current_prompt());
        }
        {
            let pane = self.clone();
            stop_btn.connect_clicked(move |_| pane.stop_streaming());
        }
        for (btn, prompt) in chip_buttons {
            let pane = self.clone();
            btn.connect_clicked(move |_| pane.send_prompt_text(prompt));
        }

        // Capture composer-specific chords before GtkTextView consumes Ctrl+Y / Alt+Arrows.
        let composer_capture = gtk4::EventControllerKey::new();
        composer_capture.set_propagation_phase(gtk4::PropagationPhase::Capture);
        {
            let pane = self.clone();
            composer_capture.connect_key_pressed(move |_, key, _, mods| {
                if mods.contains(gdk::ModifierType::ALT_MASK)
                    && matches!(key, gdk::Key::Up | gdk::Key::KP_Up)
                {
                    if pane.recall_prompt_history(-1) {
                        return gtk4::glib::Propagation::Stop;
                    }
                }
                if mods.contains(gdk::ModifierType::ALT_MASK)
                    && matches!(key, gdk::Key::Down | gdk::Key::KP_Down)
                {
                    if pane.recall_prompt_history(1) {
                        return gtk4::glib::Propagation::Stop;
                    }
                }
                if (mods.contains(gdk::ModifierType::CONTROL_MASK)
                    || (cfg!(target_os = "macos") && mods.contains(gdk::ModifierType::META_MASK)))
                    && !mods.contains(gdk::ModifierType::SHIFT_MASK)
                {
                    match key {
                        gdk::Key::v | gdk::Key::V => {
                            if let Some(display) = gdk::Display::default() {
                                let cb = display.clipboard();
                                let fmts = cb.formats();
                                let has_text = fmts.contain_mime_type("text/plain")
                                    || fmts.contain_mime_type("text/plain;charset=utf-8");
                                let has_img = fmts.contains_type(gdk::Texture::static_type())
                                    || fmts.contain_mime_type("image/png")
                                    || fmts.contain_mime_type("image/jpeg")
                                    || fmts.contain_mime_type("image/webp");
                                if !has_text && has_img {
                                    let pane_paste = pane.clone();
                                    cb.read_texture_async(
                                        gtk4::gio::Cancellable::NONE,
                                        move |res| {
                                            if let Ok(Some(tex)) = res {
                                                let bytes = tex.save_to_png_bytes();
                                                let ts = chrono::Utc::now().timestamp_millis();
                                                let tmp = std::env::temp_dir()
                                                    .join(format!("hyprpilot-paste-{ts}.png"));
                                                if std::fs::write(&tmp, bytes.as_ref()).is_ok() {
                                                    pane_paste.attach_file_path(&tmp);
                                                }
                                            }
                                        },
                                    );
                                    return gtk4::glib::Propagation::Stop;
                                }
                            }
                        }
                        gdk::Key::y | gdk::Key::Y => {
                            pane.copy_last_reply();
                            return gtk4::glib::Propagation::Stop;
                        }
                        gdk::Key::u | gdk::Key::U => {
                            pane.clear_input();
                            return gtk4::glib::Propagation::Stop;
                        }
                        gdk::Key::x | gdk::Key::X if pane.is_streaming() => {
                            let has_sel = pane.state.borrow().composer.buffer().has_selection();
                            if !has_sel {
                                pane.stop_streaming();
                                return gtk4::glib::Propagation::Stop;
                            }
                        }
                        _ => {}
                    }
                }
                gtk4::glib::Propagation::Proceed
            });
        }
        composer.add_controller(composer_capture);

        let key_ctrl = gtk4::EventControllerKey::new();
        let pane = self.clone();
        key_ctrl.connect_key_pressed(move |_, key, _, mods| {
            if (key == gdk::Key::Return || key == gdk::Key::KP_Enter)
                && !mods.contains(gdk::ModifierType::SHIFT_MASK)
            {
                pane.send_current_prompt();
                return gtk4::glib::Propagation::Stop;
            }
            gtk4::glib::Propagation::Proceed
        });
        composer.add_controller(key_ctrl);
    }

    pub fn focus_input(&self) {
        self.state.borrow().composer.grab_focus();
    }

    pub fn focus_search(&self) {
        let entry = self.state.borrow().search_entry.clone();
        entry.grab_focus();
        // Wait one main-loop tick so OverlaySplitView maps the revealed sidebar before focusing.
        gtk4::glib::idle_add_local_once(move || {
            entry.grab_focus();
        });
    }

    pub fn set_sidebar_open(&self, open: bool) {
        let (box_w, has_history) = {
            let mut st = self.state.borrow_mut();
            st.sidebar_open = open;
            (st.welcome_recent_box.clone(), !st.history.is_empty())
        };
        box_w.set_visible(!open && has_history);
    }

    pub fn open_provider_picker(&self) {
        let dd = self.state.borrow().provider_dropdown.clone();
        dd.grab_focus();
        dd.activate();
    }

    pub fn open_model_picker(&self) {
        let dd = self.state.borrow().model_dropdown.clone();
        dd.grab_focus();
        dd.activate();
    }

    pub fn toggle_agent_mode(&self) {
        let btn = self.state.borrow().agent_btn.clone();
        btn.set_active(!btn.is_active());
    }

    pub fn toggle_auto_failover(&self) {
        let btn = self.state.borrow().failover_btn.clone();
        btn.set_active(!btn.is_active());
    }

    pub fn toggle_web_search(&self) {
        let btn = self.state.borrow().web_btn.clone();
        btn.set_active(!btn.is_active());
    }

    pub fn is_streaming(&self) -> bool {
        self.state.borrow().current_streaming
    }

    pub fn has_active_streams(&self) -> bool {
        let st = self.state.borrow();
        st.current_streaming || !st.active_streams.is_empty()
    }

    pub fn current_status_text(&self) -> String {
        self.state.borrow().status_lbl.text().to_string()
    }

    pub fn open_find_bar(&self) {
        let (content_stack, find_bar, find_entry, has_msgs) = {
            let st = self.state.borrow();
            (
                st.content_stack.clone(),
                st.find_bar.clone(),
                st.find_entry.clone(),
                !st.messages.is_empty(),
            )
        };
        if has_msgs {
            content_stack.set_visible_child_name("thread");
        }
        find_bar.set_visible(true);
        find_entry.grab_focus();
        find_entry.select_region(0, -1);
        self.run_find_in_thread();
    }

    pub fn open_latest_holotable(&self, parent: Option<&gtk4::Window>) {
        let (nodes, model, live) = {
            let st = self.state.borrow();
            if !st.tool_trace.is_empty() {
                (st.tool_trace.clone(), st.live_model.clone(), st.current_streaming)
            } else {
                let mut found = None;
                for msg in st.messages.iter().rev() {
                    let parsed = crate::agent::parse_tool_trace_blocks(&msg.content);
                    if !parsed.is_empty() {
                        found = Some((
                            parsed,
                            msg.model.clone().unwrap_or_default(),
                            false,
                        ));
                        break;
                    }
                }
                match found {
                    Some(v) => v,
                    None => (Vec::new(), String::new(), false),
                }
            }
        };
        if nodes.is_empty() {
            self.show_status_banner("No tool executions in this chat yet to open in Tactical Holotable.");
            return;
        }
        crate::ui::holotable::show_tactical_holotable_modal(parent, &nodes, &model, live);
    }

    pub fn close_find_bar(&self) {
        let matches = {
            let mut st = self.state.borrow_mut();
            st.find_bar.set_visible(false);
            st.find_count_lbl.set_text("0 / 0");
            st.find_idx = 0;
            std::mem::take(&mut st.find_matches)
        };
        for w in matches {
            w.remove_css_class("hypr-find-match");
            w.remove_css_class("hypr-find-current");
        }
        self.focus_input();
    }

    pub fn is_find_bar_visible(&self) -> bool {
        self.state.borrow().find_bar.is_visible()
    }

    fn collect_widget_text(root: &gtk4::Widget, out: &mut String) {
        let mut stack = vec![root.clone()];
        while let Some(w) = stack.pop() {
            if let Ok(lbl) = w.clone().downcast::<gtk4::Label>() {
                let t = lbl.text();
                if !t.is_empty() {
                    out.push_str(&t);
                    out.push('\n');
                }
            } else if let Ok(tv) = w.clone().downcast::<gtk4::TextView>() {
                let buf = tv.buffer();
                let t = buf.text(&buf.start_iter(), &buf.end_iter(), false);
                if !t.is_empty() {
                    out.push_str(&t);
                    out.push('\n');
                }
            }
            let mut child = w.first_child();
            while let Some(c) = child {
                stack.push(c.clone());
                child = c.next_sibling();
            }
        }
    }

    fn run_find_in_thread(&self) {
        let (needle, msg_box, count_lbl, old_matches) = {
            let mut st = self.state.borrow_mut();
            let old = std::mem::take(&mut st.find_matches);
            (
                st.find_entry.text().to_string(),
                st.msg_box.clone(),
                st.find_count_lbl.clone(),
                old,
            )
        };
        for w in old_matches {
            w.remove_css_class("hypr-find-match");
            w.remove_css_class("hypr-find-current");
        }
        let q = needle.trim().to_ascii_lowercase();
        if q.is_empty() {
            count_lbl.set_text("0 / 0");
            self.state.borrow_mut().find_idx = 0;
            return;
        }
        let mut found = Vec::new();
        let mut child = msg_box.first_child();
        while let Some(w) = child {
            let mut buf = String::new();
            Self::collect_widget_text(&w, &mut buf);
            if buf.to_ascii_lowercase().contains(&q) {
                w.add_css_class("hypr-find-match");
                found.push(w.clone());
            }
            child = w.next_sibling();
        }
        let total = found.len();
        {
            let mut st = self.state.borrow_mut();
            st.find_matches = found;
            st.find_idx = 0;
        }
        if total == 0 {
            count_lbl.set_text("0 / 0");
        } else {
            self.highlight_and_scroll_find_match();
        }
    }

    fn step_find_match(&self, delta: isize) {
        {
            let mut st = self.state.borrow_mut();
            let total = st.find_matches.len();
            if total == 0 {
                st.find_count_lbl.set_text("0 / 0");
                return;
            }
            if delta >= 0 {
                st.find_idx = (st.find_idx + 1) % total;
            } else {
                st.find_idx = if st.find_idx == 0 {
                    total - 1
                } else {
                    st.find_idx - 1
                };
            }
        }
        self.highlight_and_scroll_find_match();
    }

    fn highlight_and_scroll_find_match(&self) {
        let (target, idx, total, count_lbl, msg_box, scrolled) = {
            let st = self.state.borrow();
            let total = st.find_matches.len();
            for (i, w) in st.find_matches.iter().enumerate() {
                if i == st.find_idx {
                    w.add_css_class("hypr-find-current");
                } else {
                    w.remove_css_class("hypr-find-current");
                }
            }
            (
                st.find_matches.get(st.find_idx).cloned(),
                st.find_idx,
                total,
                st.find_count_lbl.clone(),
                st.msg_box.clone(),
                st.scrolled.clone(),
            )
        };
        count_lbl.set_text(&format!("{} / {}", idx + 1, total));
        if let Some(w) = target {
            if let Some(bounds) = w.compute_bounds(&msg_box) {
                let adj = scrolled.vadjustment();
                let y = bounds.y() as f64;
                let dest = (y - adj.page_size() * 0.25)
                    .max(0.0)
                    .min((adj.upper() - adj.page_size()).max(0.0));
                adj.set_value(dest);
            }
        }
    }

    pub fn clear_input(&self) {
        let composer = {
            let mut st = self.state.borrow_mut();
            st.prompt_history_idx = None;
            st.composer.clone()
        };
        // Modify buffer only after dropping `borrow_mut()` because `connect_changed` borrows `state`.
        composer.buffer().set_text("");
        composer.grab_focus();
    }

    pub fn copy_last_reply(&self) {
        let (reply_opt, status_lbl) = {
            let st = self.state.borrow();
            let text = st
                .messages
                .iter()
                .rev()
                .find(|m| m.role == "assistant" && !m.content.trim().is_empty())
                .map(|m| m.content.clone())
                .or_else(|| {
                    if !st.live_text.trim().is_empty() {
                        Some(st.live_text.clone())
                    } else {
                        None
                    }
                });
            (text, st.status_lbl.clone())
        };
        if let Some(text) = reply_opt {
            crate::ui::copy_to_clipboard(&text);
            status_lbl.set_text("Copied last reply to clipboard");
            status_lbl.set_visible(true);
            let pane = self.clone();
            gtk4::glib::timeout_add_local_once(std::time::Duration::from_millis(1600), move || {
                let st = pane.state.borrow();
                if !st.current_streaming && st.status_lbl.text() == "Copied last reply to clipboard"
                {
                    st.status_lbl.set_visible(false);
                }
            });
        } else {
            status_lbl.set_text("No assistant reply to copy yet");
            status_lbl.set_visible(true);
        }
    }

    pub fn regenerate_last_reply(&self) {
        self.regenerate_last();
    }

    pub fn edit_last_prompt(&self) {
        let found = {
            let st = self.state.borrow();
            if st.current_streaming || st.pending_send {
                return;
            }
            let cid = st.active_conversation_id;
            st.messages
                .iter()
                .enumerate()
                .rev()
                .find(|(_, m)| m.role == "user")
                .map(|(idx, m)| (cid.map(|c| (c, idx)), m.content.clone()))
        };
        if let Some((target, text)) = found {
            self.set_branch_target(target);
            self.load_into_composer(&text);
        }
    }

    fn recall_prompt_history(&self, delta: isize) -> bool {
        let (next_text, composer) = {
            let mut st = self.state.borrow_mut();
            if st.prompt_history.is_empty() {
                return false;
            }
            let len = st.prompt_history.len();
            let text = if delta < 0 {
                let next = match st.prompt_history_idx {
                    None => len - 1,
                    Some(i) => i.saturating_sub(1),
                };
                st.prompt_history_idx = Some(next);
                st.prompt_history[next].clone()
            } else if let Some(i) = st.prompt_history_idx {
                if i + 1 < len {
                    st.prompt_history_idx = Some(i + 1);
                    st.prompt_history[i + 1].clone()
                } else {
                    st.prompt_history_idx = None;
                    String::new()
                }
            } else {
                return false;
            };
            (text, st.composer.clone())
        };
        let buf = composer.buffer();
        buf.set_text(&next_text);
        let end = buf.end_iter();
        buf.place_cursor(&end);
        true
    }

    pub fn active_conversation_id(&self) -> Option<i64> {
        self.state.borrow().active_conversation_id
    }

    pub fn active_conversation_title(&self) -> String {
        let st = self.state.borrow();
        let Some(cid) = st.active_conversation_id else {
            return "hyprpilot-chat".to_string();
        };
        st.row_titles
            .get(&cid)
            .cloned()
            .or_else(|| {
                st.history
                    .iter()
                    .find(|c| c.id == cid)
                    .map(|c| c.title.clone())
            })
            .unwrap_or_else(|| "hyprpilot-chat".to_string())
    }

    pub fn has_pending_agent_prompt(&self) -> bool {
        let st = self.state.borrow();
        st.agent_prompt_banner.is_visible() && st.pending_agent_request_id.is_some()
    }

    pub fn reject_pending_agent_prompt(&self) {
        let req_id = {
            let mut st = self.state.borrow_mut();
            let id = st.pending_agent_request_id.take();
            st.pending_agent_conv_id = None;
            if let Some(id_val) = id {
                st.last_responded_agent_request_id = Some(id_val);
            }
            st.agent_password_entry.set_text("");
            st.agent_prompt_banner.set_visible(false);
            st.agent_from_row.set_visible(false);
            id
        };
        if let Some(request_id) = req_id {
            self.send_daemon(DaemonCmd::RespondAgentPrompt {
                request_id,
                approved: false,
                secret: None,
            });
        }
    }

    pub fn select_conversation_by_id(&self, cid: i64) {
        self.send_daemon_cmd(DaemonCmd::GetState);
        self.send_daemon_cmd(DaemonCmd::SelectConversation {
            conversation_id: Some(cid),
        });
    }

    pub fn show_status_banner(&self, text: &str) {
        let mut st = self.state.borrow_mut();
        st.toast_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(5));
        st.status_lbl.set_text(text);
        st.status_lbl.set_visible(true);
        let pane_c = self.clone();
        let expected = text.to_string();
        gtk4::glib::timeout_add_local_once(std::time::Duration::from_secs(5), move || {
            let st = pane_c.state.borrow();
            let expired = st
                .toast_until
                .is_none_or(|t| t <= std::time::Instant::now());
            if expired && !st.current_streaming && st.status_lbl.text() == expected {
                st.status_lbl.set_visible(false);
            }
        });
    }

    pub fn set_on_open_settings<F: Fn() + 'static>(&self, cb: F) {
        self.state.borrow_mut().on_open_settings = Some(Rc::new(cb));
    }

    pub fn set_on_open_guide<F: Fn() + 'static>(&self, cb: F) {
        self.state.borrow_mut().on_open_guide = Some(Rc::new(cb));
    }

    pub fn refresh_onboarding_cta(&self) {
        let needs_key = self
            .config
            .borrow()
            .active_provider()
            .is_some_and(|p| p.auth_mode.requires_token() && p.token.trim().is_empty());
        self.state.borrow().onboarding_card.set_visible(needs_key);
    }

    pub fn sync_providers_from_config(&self) {
        self.refresh_onboarding_cta();
        let (labels, ids, active_idx, web_search, agent_mode, auto_failover) = {
            let cfg = self.config.borrow();
            let labels: Vec<String> = cfg.providers.iter().map(|p| p.name.clone()).collect();
            let ids: Vec<String> = cfg.providers.iter().map(|p| p.id.clone()).collect();
            let active_idx = ids
                .iter()
                .position(|id| id == &cfg.active_provider_id)
                .unwrap_or(0);
            (
                labels,
                ids,
                active_idx,
                cfg.web_search_enabled,
                cfg.agent_mode,
                cfg.auto_failover,
            )
        };
        let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
        let prov_list = gtk4::StringList::new(&refs);

        let (dropdown, web_btn, agent_btn, failover_btn) = {
            let mut st = self.state.borrow_mut();
            st.syncing = true;
            st.provider_ids = ids;
            (
                st.provider_dropdown.clone(),
                st.web_btn.clone(),
                st.agent_btn.clone(),
                st.failover_btn.clone(),
            )
        };

        dropdown.set_model(Some(&prov_list));
        dropdown.set_selected(active_idx as u32);
        web_btn.set_active(web_search);
        agent_btn.set_active(agent_mode);
        failover_btn.set_active(auto_failover);

        self.state.borrow_mut().syncing = false;
        self.sync_models_from_active_provider();
    }

    fn sync_models_from_active_provider(&self) {
        let (models, active_model) = {
            let cfg = self.config.borrow();
            if let Some(p) = cfg.active_provider() {
                let mut list = p.available_models.clone();
                if list.is_empty() && !p.model.trim().is_empty() {
                    list.push(p.model.trim().to_string());
                } else if !p.model.trim().is_empty() && !list.iter().any(|m| m == p.model.trim()) {
                    list.insert(0, p.model.trim().to_string());
                }
                (list, p.model.clone())
            } else {
                (Vec::new(), String::new())
            }
        };
        self.apply_model_list(models, &active_model);
    }

    fn apply_model_list(&self, models: Vec<String>, active_model: &str) {
        let selected_idx = models
            .iter()
            .position(|m| m == active_model.trim())
            .unwrap_or(0);
        let refs: Vec<&str> = models.iter().map(|s| s.as_str()).collect();
        let has_models = !refs.is_empty();
        let model_list = gtk4::StringList::new(&refs);

        let model_dd = {
            let mut st = self.state.borrow_mut();
            st.syncing = true;
            st.model_ids = models;
            st.model_dropdown.clone()
        };

        model_dd.set_model(Some(&model_list));
        if has_models {
            model_dd.set_selected(selected_idx as u32);
        }

        self.state.borrow_mut().syncing = false;
    }

    fn apply_global_state(&self, gs: GlobalState) {
        // The open Settings dialog owns the shared config until it closes and saves;
        // reloading from disk now would throw away the user's unsaved edits.
        if !super::settings::settings_dialog_open() {
            if let Ok(fresh_cfg) = AppConfig::load() {
                *self.config.borrow_mut() = fresh_cfg;
            }
        }
        let labels: Vec<String> = gs
            .providers
            .iter()
            .map(|(_, name, _)| name.clone())
            .collect();
        let ids: Vec<String> = gs.providers.iter().map(|(id, _, _)| id.clone()).collect();
        let active_idx = ids
            .iter()
            .position(|id| id == &gs.active_provider_id)
            .unwrap_or(0);
        let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
        let prov_list = gtk4::StringList::new(&refs);

        let (dropdown, web_btn, agent_btn, failover_btn, w_badge, hint_keys, status_lbl, current_streaming) = {
            let mut st = self.state.borrow_mut();
            st.syncing = true;
            st.provider_ids = ids;
            st.history = gs.history;
            if st.history_extra_pages.is_empty() && st.history.len() < 100 {
                st.history_has_more = false;
            } else if st.history_extra_pages.is_empty() && st.history.len() >= 100 {
                st.history_has_more = true;
            }
            st.active_streams = gs.active_streams;
            if let Some(req) = gs.pending_agent_prompt {
                if st.last_responded_agent_request_id != Some(req.request_id) {
                    let changed = st.pending_agent_request_id != Some(req.request_id);
                    st.pending_agent_request_id = Some(req.request_id);
                    st.pending_agent_conv_id = Some(req.conversation_id);
                    let other_chat = st.active_conversation_id != Some(req.conversation_id);
                    if other_chat && !req.conversation_title.trim().is_empty() {
                        st.agent_from_lbl
                            .set_text(&format!("From chat: {}", req.conversation_title));
                        st.agent_from_row.set_visible(true);
                    } else {
                        st.agent_from_row.set_visible(false);
                    }
                    let is_ssh = req.kind == crate::agent::AgentPromptKind::SshPassword;
                    st.agent_prompt_icon.set_icon_name(Some(if is_ssh {
                        "hp-lock-symbolic"
                    } else {
                        "hp-warning-symbolic"
                    }));
                    st.agent_prompt_title.set_text(&req.title);
                    st.agent_prompt_badge.set_text(if is_ssh {
                        "SSH Auth"
                    } else {
                        "Approval Required"
                    });
                    st.agent_prompt_cmd.set_text(&req.command);
                    st.agent_prompt_cmd
                        .set_visible(!req.command.trim().is_empty());
                    st.agent_prompt_detail.set_text(&req.detail);
                    st.agent_password_entry.set_visible(is_ssh);
                    st.agent_approve_btn
                        .set_label(if is_ssh { "Connect" } else { "Approve" });
                    if is_ssh {
                        st.agent_prompt_banner
                            .add_css_class("hypr-agent-banner-ssh");
                    } else {
                        st.agent_prompt_banner
                            .remove_css_class("hypr-agent-banner-ssh");
                    }
                    st.agent_prompt_banner.set_visible(true);
                    if changed && is_ssh {
                        st.agent_password_entry.set_text("");
                        st.agent_password_entry.grab_focus();
                    }
                }
            } else {
                st.pending_agent_request_id = None;
                st.pending_agent_conv_id = None;
                st.agent_from_row.set_visible(false);
                st.agent_prompt_banner.set_visible(false);
            }
            (
                st.provider_dropdown.clone(),
                st.web_btn.clone(),
                st.agent_btn.clone(),
                st.failover_btn.clone(),
                st.w_badge.clone(),
                st.hint_keys.clone(),
                st.status_lbl.clone(),
                st.current_streaming,
            )
        };
        dropdown.set_model(Some(&prov_list));
        if !labels.is_empty() {
            dropdown.set_selected(active_idx as u32);
        }
        {
            let mut cfg = self.config.borrow_mut();
            cfg.web_search_enabled = gs.web_search_enabled;
            cfg.agent_mode = gs.agent_mode;
            cfg.auto_failover = gs.auto_failover;
            cfg.adaptive_profile = gs.adaptive_profile;
        }
        web_btn.set_active(gs.web_search_enabled);
        agent_btn.set_active(gs.agent_mode);
        failover_btn.set_active(gs.auto_failover);
        self.refresh_onboarding_cta();
        let active_missing_key = {
            let cfg = self.config.borrow();
            match cfg.active_provider() {
                None => true,
                Some(p) => !p.is_configured(),
            }
        };
        if gs.provider_name.trim().is_empty() || gs.provider_name == "None" {
            w_badge.set_text("No provider configured — open Settings (Ctrl+,)");
            w_badge.set_visible(true);
            hint_keys.set_visible(false);
        } else if active_missing_key {
            w_badge.set_text("No API key for active provider — open Settings (Ctrl+,)");
            w_badge.set_visible(true);
            hint_keys.set_visible(false);
        } else {
            w_badge.set_visible(false);
            hint_keys.set_visible(true);
        }
        let toast_active = self
            .state
            .borrow()
            .toast_until
            .is_some_and(|t| t > std::time::Instant::now());
        if !current_streaming && !toast_active {
            // A failed reply is already shown as an error card in the thread; repeating it in
            // the status line above the composer is noise.
            let shown_in_thread = gs.status.starts_with("Request failed")
                && self
                    .state
                    .borrow()
                    .msg_box
                    .last_child()
                    .is_some_and(|w| w.has_css_class("hypr-error-card"));
            if !shown_in_thread
                && (gs.status.contains("Fetching")
                    || gs.status.contains("failed")
                    || gs.status.contains("error")
                    || gs.status.contains("Error"))
            {
                status_lbl.set_text(&gs.status);
                status_lbl.set_visible(true);
            } else {
                status_lbl.set_visible(false);
            }
        } else if !gs.status.trim().is_empty()
            && (gs.status.starts_with("Running")
                || gs.status.starts_with("Waiting")
                || gs.status.starts_with("Analyzing")
                || gs.status.starts_with("SSH password")
                || gs.status.starts_with("Streaming")
                || gs.status.starts_with("Regenerating"))
        {
            status_lbl.set_text(&gs.status);
            status_lbl.set_visible(true);
        }
        self.state.borrow_mut().syncing = false;

        self.apply_model_list(gs.models, &gs.model);
        self.refresh_history();
    }

    pub fn fetch_models_for_active(&self) {
        {
            let st = self.state.borrow();
            st.status_lbl.set_text("Fetching available models...");
            st.status_lbl.set_visible(true);
        }
        self.send_daemon(DaemonCmd::FetchModels);
    }

    pub fn new_chat(&self) {
        {
            let mut st = self.state.borrow_mut();
            st.active_conversation_id = None;
            st.messages.clear();
            st.current_streaming = false;
            st.pending_send = false;
            st.live_text.clear();
            st.live_label = None;
            clear_box(&st.msg_box);
            st.content_stack.set_visible_child_name("welcome");
            st.status_lbl.set_visible(false);
            st.stop_btn.set_visible(false);
            st.send_btn.set_visible(true);
            let buf = st.composer.buffer();
            let has_text = !buf
                .text(&buf.start_iter(), &buf.end_iter(), false)
                .trim()
                .is_empty();
            st.send_btn.set_sensitive(has_text && st.daemon.is_some());
        }
        self.emit_title("New chat");
        self.emit_conversation_opened();
        self.send_daemon(DaemonCmd::SelectConversation {
            conversation_id: None,
        });
        self.refresh_history();
        self.focus_input();
    }

    pub fn stop_streaming(&self) {
        let cid_opt = self.state.borrow().active_conversation_id;
        if let Some(cid) = cid_opt {
            self.send_daemon(DaemonCmd::StopStream {
                conversation_id: cid,
            });
        }
    }

    fn refresh_history(&self) {
        let (
            query,
            active_cid,
            list,
            cached_history,
            search_results,
            extra_pages,
            history_has_more,
            has_daemon,
            active_streams,
            db_search,
            welcome_recent_box,
            welcome_recent_flow,
        ) = {
            let st = self.state.borrow();
            (
                st.search_entry.text().to_string(),
                st.active_conversation_id,
                st.history_list.clone(),
                st.history.clone(),
                st.search_results.clone(),
                st.history_extra_pages.clone(),
                st.history_has_more,
                st.daemon.is_some(),
                st.active_streams.clone(),
                st.db_search.is_some(),
                st.welcome_recent_box.clone(),
                st.welcome_recent_flow.clone(),
            )
        };
        let today = chrono::Local::now().date_naive();
        self.refresh_welcome_recents(
            &welcome_recent_box,
            &welcome_recent_flow,
            &cached_history,
            &active_streams,
            today,
        );
        while let Some(child) = list.first_child() {
            list.remove(&child);
        }

        let (summaries, show_load_more): (Vec<WireConversation>, bool) = if !query.trim().is_empty()
        {
            if let Some(res) = search_results {
                (res, history_has_more && has_daemon)
            } else if db_search {
                let st = self.state.borrow();
                let (rows, more) = st
                    .db_search
                    .as_ref()
                    .and_then(|db| db.list_conversations_paged(&query, 100, 0).ok())
                    .unwrap_or_default();
                (
                    rows.into_iter().map(WireConversation::from).collect(),
                    more && has_daemon,
                )
            } else {
                (cached_history, false)
            }
        } else {
            let mut combined = cached_history;
            for extra in extra_pages {
                if !combined.iter().any(|c| c.id == extra.id) {
                    combined.push(extra);
                }
            }
            let more = has_daemon
                && (history_has_more || combined.len() >= 100 && combined.len() % 100 == 0);
            (combined, more)
        };
        let loaded_count = summaries.len();

        self.state.borrow_mut().row_titles =
            summaries.iter().map(|c| (c.id, c.title.clone())).collect();

        if summaries.is_empty() {
            let (heading, body) = if query.trim().is_empty() {
                ("No chats yet", "Your conversations will appear here.")
            } else {
                ("No matches", "Try a different search term.")
            };
            let empty = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            empty.add_css_class("hypr-recents-empty");
            let h = gtk4::Label::new(Some(heading));
            h.add_css_class("hypr-recents-empty-title");
            let b = gtk4::Label::new(Some(body));
            b.add_css_class("hypr-recents-empty-body");
            b.set_wrap(true);
            b.set_justify(gtk4::Justification::Center);
            empty.append(&h);
            empty.append(&b);
            let lb_row = gtk4::ListBoxRow::new();
            lb_row.set_activatable(false);
            lb_row.set_selectable(false);
            lb_row.set_focusable(false);
            lb_row.add_css_class("hypr-recents-static");
            lb_row.set_child(Some(&empty));
            list.append(&lb_row);
            self.emit_bg_activity();
            return;
        }

        let mut current_section: Option<&'static str> = None;
        for conv in summaries {
            let section_label = if conv.pinned {
                "Pinned"
            } else {
                recency_group(&conv.updated_at, today).label()
            };
            if current_section != Some(section_label) {
                current_section = Some(section_label);
                let header = gtk4::Label::new(Some(section_label));
                header.add_css_class("hypr-recents-group");
                header.set_xalign(0.0);
                let header_row = gtk4::ListBoxRow::new();
                header_row.set_activatable(false);
                header_row.set_selectable(false);
                header_row.set_focusable(false);
                header_row.add_css_class("hypr-recents-static");
                header_row.set_child(Some(&header));
                list.append(&header_row);
            }

            let is_streaming = active_streams.iter().any(|s| s.conversation_id == conv.id);
            let is_active = active_cid == Some(conv.id);

            let row_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
            row_box.add_css_class("hypr-recent-row-box");

            let is_branch = conv.is_branch || conv.title.ends_with(" (branch)");
            let display_title = conv.title.strip_suffix(" (branch)").unwrap_or(&conv.title);

            if is_active {
                let bar = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
                bar.add_css_class("hypr-recent-active-bar");
                bar.set_valign(gtk4::Align::Center);
                row_box.append(&bar);
            }
            if is_streaming {
                let dot = gtk4::Label::new(Some("●"));
                dot.add_css_class("hypr-recent-live-dot");
                dot.set_tooltip_text(Some("Generating a reply"));
                row_box.append(&dot);
            }
            if conv.pinned {
                let pin_ico = gtk4::Image::from_icon_name("hp-pin-symbolic");
                pin_ico.add_css_class("hypr-recent-pin-icon");
                pin_ico.set_tooltip_text(Some("Pinned conversation"));
                row_box.append(&pin_ico);
            }
            if is_branch {
                let branch_badge = gtk4::Label::new(Some("⑂"));
                branch_badge.add_css_class("hypr-recent-branch-badge");
                branch_badge.set_tooltip_text(Some("Branched conversation"));
                row_box.append(&branch_badge);
            }

            let title_lbl = gtk4::Label::new(Some(display_title));
            title_lbl.add_css_class("hypr-recent-title");
            title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            title_lbl.set_xalign(0.0);
            title_lbl.set_hexpand(true);
            row_box.append(&title_lbl);

            // Row overflow menu: Pin/Unpin, Rename, Delete (revealed on hover/focus/active).
            let row_menu_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
            row_menu_box.add_css_class("hypr-row-menu");
            let row_pop = gtk4::Popover::new();
            row_pop.set_child(Some(&row_menu_box));
            row_pop.set_has_arrow(false);

            let make_action = |icon: &str, label: &str, danger: bool| -> gtk4::Button {
                let btn = gtk4::Button::new();
                btn.add_css_class("flat");
                btn.add_css_class("hypr-menu-row");
                if danger {
                    btn.add_css_class("hypr-menu-row-danger");
                }
                let inner = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
                inner.append(&gtk4::Image::from_icon_name(icon));
                let l = gtk4::Label::new(Some(label));
                l.set_xalign(0.0);
                inner.append(&l);
                btn.set_child(Some(&inner));
                let pop_ref = row_pop.clone();
                btn.connect_clicked(move |_| pop_ref.popdown());
                row_menu_box.append(&btn);
                btn
            };

            let cid = conv.id;
            let title_owned = conv.title.clone();
            let pin_btn = make_action(
                "hp-pin-symbolic",
                if conv.pinned {
                    "Unpin chat"
                } else {
                    "Pin chat"
                },
                false,
            );
            {
                let pane_pin = self.clone();
                let next_pinned = !conv.pinned;
                pin_btn.connect_clicked(move |_| {
                    pane_pin.send_daemon(DaemonCmd::SetConversationPinned {
                        conversation_id: cid,
                        pinned: next_pinned,
                    });
                });
            }
            let rename_btn = make_action("hp-edit-symbolic", "Rename", false);
            {
                let pane_ren = self.clone();
                let t = title_owned.clone();
                rename_btn.connect_clicked(move |_| pane_ren.rename_conversation(cid, &t));
            }
            row_menu_box.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
            let del_item = make_action("hp-trash-symbolic", "Delete", true);
            {
                let pane_del = self.clone();
                let t = title_owned.clone();
                del_item.connect_clicked(move |_| pane_del.delete_conversation(cid, &t));
            }

            let more_btn = gtk4::MenuButton::new();
            more_btn.set_icon_name("hp-menu-symbolic");
            more_btn.add_css_class("flat");
            more_btn.add_css_class("hypr-row-delete");
            more_btn.set_valign(gtk4::Align::Center);
            more_btn.set_popover(Some(&row_pop));
            more_btn.set_tooltip_text(Some("Chat actions (Pin, Rename, Delete)"));
            more_btn.update_property(&[gtk4::accessible::Property::Label(&format!(
                "Actions for chat {}",
                conv.title
            ))]);
            row_box.append(&more_btn);

            let lb_row = gtk4::ListBoxRow::new();
            lb_row.set_widget_name(&format!("{RECENT_ROW_PREFIX}{}", conv.id));
            lb_row.add_css_class("hypr-recent-row");
            if is_active {
                lb_row.add_css_class("hypr-recent-active");
            }
            if is_streaming {
                lb_row.add_css_class("hypr-recent-streaming");
            }
            let mut tip = conv.title.clone();
            let mut meta: Vec<String> = Vec::new();
            if conv.pinned {
                meta.push("Pinned".to_string());
            }
            if is_branch {
                meta.push("Branch".to_string());
            }
            if is_streaming {
                meta.push("Generating…".to_string());
            }
            if !conv.model.trim().is_empty() {
                meta.push(conv.model.clone());
            }
            if let Some(when) = short_timestamp(&conv.updated_at, today) {
                meta.push(when);
            }
            if !meta.is_empty() {
                tip.push('\n');
                tip.push_str(&meta.join("  ·  "));
            }
            lb_row.set_tooltip_text(Some(&tip));
            lb_row.set_child(Some(&row_box));
            list.append(&lb_row);
        }
        if show_load_more {
            let more_btn = gtk4::Button::with_label("Load older chats…");
            more_btn.add_css_class("flat");
            more_btn.add_css_class("hypr-load-more-btn");
            more_btn.set_tooltip_text(Some("Fetch the next 100 matching conversations"));
            let pane_more = self.clone();
            let q_more = query.clone();
            more_btn.connect_clicked(move |btn| {
                btn.set_sensitive(false);
                btn.set_label("Loading…");
                pane_more.send_daemon(DaemonCmd::SearchConversations {
                    query: q_more.clone(),
                    limit: 100,
                    offset: loaded_count,
                });
            });
            let more_row = gtk4::ListBoxRow::new();
            more_row.set_activatable(false);
            more_row.set_selectable(false);
            more_row.add_css_class("hypr-recents-static");
            more_row.set_child(Some(&more_btn));
            list.append(&more_row);
        }
        self.emit_bg_activity();
    }

    fn refresh_welcome_recents(
        &self,
        container: &gtk4::Box,
        flow: &gtk4::FlowBox,
        history: &[WireConversation],
        active_streams: &[ActiveStreamSummary],
        today: chrono::NaiveDate,
    ) {
        while let Some(child) = flow.first_child() {
            flow.remove(&child);
        }
        if history.is_empty() || self.state.borrow().sidebar_open {
            container.set_visible(false);
            return;
        }
        container.set_visible(true);
        for conv in history.iter().take(3) {
            let is_streaming = active_streams.iter().any(|s| s.conversation_id == conv.id);

            let card_inner = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
            if is_streaming {
                let dot = gtk4::Label::new(Some("●"));
                dot.add_css_class("hypr-recent-live-dot");
                top_row.append(&dot);
            } else {
                let icon = gtk4::Image::from_icon_name("hp-chat-symbolic");
                icon.add_css_class("hypr-welcome-recent-icon");
                top_row.append(&icon);
            }

            let title_lbl = gtk4::Label::new(Some(&conv.title));
            title_lbl.add_css_class("hypr-welcome-recent-title");
            title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            title_lbl.set_xalign(0.0);
            title_lbl.set_hexpand(true);
            top_row.append(&title_lbl);
            card_inner.append(&top_row);

            let mut meta: Vec<String> = Vec::new();
            if is_streaming {
                meta.push("Generating…".to_string());
            }
            if let Some(when) = short_timestamp(&conv.updated_at, today) {
                meta.push(when);
            }
            if !conv.model.trim().is_empty() {
                meta.push(conv.model.clone());
            }
            let meta_text = if meta.is_empty() {
                "Saved chat".to_string()
            } else {
                meta.join(" · ")
            };
            let meta_lbl = gtk4::Label::new(Some(&meta_text));
            meta_lbl.add_css_class("hypr-welcome-recent-meta");
            meta_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            meta_lbl.set_xalign(0.0);
            card_inner.append(&meta_lbl);

            let card_btn = gtk4::Button::new();
            card_btn.add_css_class("flat");
            card_btn.add_css_class("hypr-welcome-recent-card");
            card_btn.set_child(Some(&card_inner));
            card_btn.set_tooltip_text(Some(&format!("Open chat: {}\n{}", conv.title, meta_text)));
            card_btn.update_property(&[gtk4::accessible::Property::Label(&format!(
                "Open recent chat {}",
                conv.title
            ))]);

            let pane = self.clone();
            let cid = conv.id;
            let title = conv.title.clone();
            card_btn.connect_clicked(move |_| pane.load_conversation(cid, &title));
            flow.insert(&card_btn, -1);
        }
    }

    fn load_conversation(&self, id: i64, title: &str) {
        let (connected, reconnecting) = {
            let mut st = self.state.borrow_mut();
            st.active_conversation_id = Some(id);
            (st.daemon.is_some(), st.reconnecting)
        };
        self.emit_title(title);
        self.emit_conversation_opened();
        if connected {
            // The daemon answers with a ConversationSync that renders the thread.
            self.send_daemon(DaemonCmd::SelectConversation {
                conversation_id: Some(id),
            });
        } else {
            // No daemon connection: render the saved thread straight from SQLite so the
            // click is never silently dropped, and try to reconnect in the background.
            if let Some(cv) = self.conversation_view_from_local_db(id, title) {
                self.apply_conversation_view(cv);
            }
            if !reconnecting {
                self.connect_daemon_in_background(false);
            }
        }
        self.refresh_history();
        self.focus_input();
    }

    /// Builds a read-only conversation view from the local history database.
    fn conversation_view_from_local_db(&self, id: i64, title: &str) -> Option<ConversationView> {
        let st = self.state.borrow();
        let db = st.db_search.as_ref()?;
        let title = db
            .get_conversation(id)
            .ok()
            .flatten()
            .map(|c| c.title)
            .unwrap_or_else(|| title.to_string());
        let messages = wire_messages_from_db(db.get_messages(id).ok()?);
        Some(ConversationView {
            conversation_id: Some(id),
            title,
            messages,
            streaming: false,
            streaming_model: None,
            streaming_reply: String::new(),
            tool_trace: Vec::new(),
        })
    }

    fn rename_conversation(&self, id: i64, current_title: &str) {
        let entry = gtk4::Entry::new();
        entry.set_text(current_title);
        entry.set_activates_default(true);
        entry.add_css_class("claude-sidebar-search");

        let dialog = adw::AlertDialog::builder()
            .heading("Rename conversation")
            .extra_child(&entry)
            .build();
        dialog.add_response("cancel", "Cancel");
        dialog.add_response("save", "Save");
        dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("save"));
        dialog.set_close_response("cancel");

        let pane = self.clone();
        let entry_ref = entry.clone();
        dialog.connect_response(None, move |_, resp| {
            if resp == "save" {
                let new_title = entry_ref.text().trim().to_string();
                if !new_title.is_empty() {
                    pane.send_daemon(DaemonCmd::RenameConversation {
                        conversation_id: id,
                        title: new_title,
                    });
                }
            }
        });
        let root_widget = self.root.clone();
        dialog.present(Some(&root_widget));
        entry.grab_focus();
        entry.select_region(0, -1);
    }

    fn delete_conversation(&self, id: i64, title: &str) {
        let dialog = adw::AlertDialog::builder()
            .heading("Delete conversation?")
            .body(format!("Remove \"{title}\" permanently from chat history?"))
            .build();
        dialog.add_response("cancel", "Cancel");
        dialog.add_response("delete", "Delete");
        dialog.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        let pane = self.clone();
        dialog.connect_response(None, move |_, resp| {
            if resp == "delete" {
                pane.send_daemon(DaemonCmd::DeleteConversation {
                    conversation_id: id,
                });
            }
        });
        let root_widget = self.root.clone();
        dialog.present(Some(&root_widget));
    }

    pub fn attach_file_path(&self, path: &std::path::Path) {
        let path = path.to_path_buf();
        let pane = self.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.state
            .borrow()
            .status_lbl
            .set_text("Preparing attachment...");
        self.state.borrow().status_lbl.set_visible(true);

        gtk4::glib::MainContext::default().spawn_local(async move {
            let Ok(result) = rx.await else {
                return;
            };
            match result {
                Ok(attachment) => {
                    {
                        let mut st = pane.state.borrow_mut();
                        st.pending_attachments.push(attachment);
                        st.send_btn.set_sensitive(true);
                        st.status_lbl.set_text("");
                        st.status_lbl.set_visible(false);
                    }
                    pane.refresh_attachment_chips();
                }
                Err(error) => {
                    let st = pane.state.borrow();
                    st.status_lbl
                        .set_text(&format!("Attachment error: {error}"));
                    st.status_lbl.set_visible(true);
                }
            }
        });

        std::thread::spawn(move || {
            let result = crate::storage::config::AppConfig::load().and_then(|config| {
                crate::attachments::load_attachment_with_ocria(
                    &path,
                    config.use_ocria_for_attachments,
                )
            });
            let _ = tx.send(result);
        });
    }

    fn refresh_attachment_chips(&self) {
        let (chips_box, names) = {
            let st = self.state.borrow();
            let names: Vec<(usize, String, bool)> = st
                .pending_attachments
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    (
                        i,
                        a.filename.clone(),
                        matches!(a.kind, crate::attachments::AttachmentKind::Image { .. }),
                    )
                })
                .collect();
            (st.attach_chips_box.clone(), names)
        };
        while let Some(child) = chips_box.first_child() {
            chips_box.remove(&child);
        }
        chips_box.set_visible(!names.is_empty());
        for (idx, name, _is_img) in names {
            let chip = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
            chip.add_css_class("hypr-attach-chip");
            let icon_img = gtk4::Image::from_icon_name("hp-file-symbolic");
            icon_img.add_css_class("hypr-attach-chip-icon");
            icon_img.set_valign(gtk4::Align::Center);
            let lbl = gtk4::Label::new(Some(&name));
            lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
            lbl.set_max_width_chars(24);
            let rm = gtk4::Button::from_icon_name("hp-close-symbolic");
            rm.add_css_class("flat");
            rm.add_css_class("hypr-attach-chip-rm");
            rm.set_tooltip_text(Some("Remove attachment"));
            let pane_c = self.clone();
            rm.connect_clicked(move |_| {
                {
                    let mut st = pane_c.state.borrow_mut();
                    if idx < st.pending_attachments.len() {
                        st.pending_attachments.remove(idx);
                    }
                }
                pane_c.refresh_attachment_chips();
            });
            chip.append(&icon_img);
            chip.append(&lbl);
            chip.append(&rm);
            chips_box.insert(&chip, -1);
        }
        let st = self.state.borrow();
        let buf = st.composer.buffer();
        let raw = buf.text(&buf.start_iter(), &buf.end_iter(), false);
        let has_content = !raw.trim().is_empty() || !st.pending_attachments.is_empty();
        st.send_btn.set_sensitive(
            has_content && st.daemon.is_some() && !st.current_streaming && !st.pending_send,
        );
    }

    fn send_current_prompt(&self) {
        let (text, attachments) = {
            let mut st = self.state.borrow_mut();
            if st.current_streaming || st.pending_send {
                return;
            }
            if st.daemon.is_none() {
                st.status_lbl
                    .set_text("Daemon offline — reconnecting before sending...");
                st.status_lbl.set_visible(true);
                return;
            }
            let buf = st.composer.buffer();
            let text = buf
                .text(&buf.start_iter(), &buf.end_iter(), false)
                .trim()
                .to_string();
            if text.is_empty() && st.pending_attachments.is_empty() {
                return;
            }
            let atts = std::mem::take(&mut st.pending_attachments);
            (text, atts)
        };
        self.refresh_attachment_chips();
        {
            let st = self.state.borrow();
            st.composer.buffer().set_text("");
        }
        let full_prompt = crate::attachments::compose_prompt_with_attachments(&text, &attachments);
        self.send_prompt_text(&full_prompt);
    }

    fn send_prompt_text(&self, text: &str) {
        let prompt = text.trim().to_string();
        if prompt.is_empty() {
            return;
        }
        let (conv_id, branch) = {
            let mut st = self.state.borrow_mut();
            if st.current_streaming || st.pending_send || st.daemon.is_none() {
                return;
            }
            if st.prompt_history.last().map(String::as_str) != Some(prompt.as_str()) {
                st.prompt_history.push(prompt.clone());
                if st.prompt_history.len() > 50 {
                    st.prompt_history.remove(0);
                }
            }
            st.prompt_history_idx = None;
            st.pending_send = true;
            st.send_btn.set_sensitive(false);
            (st.active_conversation_id, st.branch_target)
        };
        let cwd = std::env::current_dir()
            .ok()
            .map(|p| p.to_string_lossy().into_owned());
        match branch {
            Some((cid, keep)) if Some(cid) == conv_id => {
                self.set_branch_target(None);
                self.send_daemon(DaemonCmd::BranchFrom {
                    conversation_id: cid,
                    keep_messages: keep,
                    prompt,
                    cwd,
                });
            }
            _ => {
                self.set_branch_target(None);
                self.send_daemon(DaemonCmd::SendPrompt {
                    conversation_id: conv_id,
                    prompt,
                    cwd,
                });
            }
        }
    }

    fn regenerate_last(&self) {
        let conv_id = {
            let st = self.state.borrow();
            if st.current_streaming {
                return;
            }
            st.active_conversation_id
        };
        if let Some(cid) = conv_id {
            self.send_daemon(DaemonCmd::RegenerateLast {
                conversation_id: cid,
            });
        }
    }

    /// Replaces the visible thread with `cv` (daemon sync or local-DB fallback).
    fn apply_conversation_view(&self, cv: ConversationView) {
        let leaving_branch_chat = self
            .state
            .borrow()
            .branch_target
            .is_some_and(|(cid, _)| Some(cid) != cv.conversation_id);
        if leaving_branch_chat {
            self.set_branch_target(None);
        }
        {
            let mut st = self.state.borrow_mut();
            st.pending_send = false;
            st.active_conversation_id = cv.conversation_id;
            st.messages = cv.messages.clone();
            st.current_streaming = cv.streaming;
            st.live_text = cv.streaming_reply.clone();
            st.tool_trace = cv.tool_trace.clone();
            st.live_holotable = None;
            st.live_holo_slot = None;
            st.live_model = cv.streaming_model.clone().unwrap_or_default();
            st.live_model_chip = None;
            st.live_label = None;
            clear_box(&st.msg_box);
            if cv.conversation_id.is_none() && cv.messages.is_empty() && !cv.streaming {
                st.content_stack.set_visible_child_name("welcome");
                st.stop_btn.set_visible(false);
                st.send_btn.set_visible(true);
                st.status_lbl.set_visible(false);
            } else {
                st.content_stack.set_visible_child_name("thread");
            }
        }
        self.emit_title(&cv.title);
        let last_idx = cv.messages.len().saturating_sub(1);
        for (i, m) in cv.messages.iter().enumerate() {
            let show_regen = !cv.streaming && m.role == "assistant" && i == last_idx;
            self.append_rendered_message(
                &m.role,
                &m.content,
                m.model.as_deref(),
                m.stats.as_ref(),
                show_regen,
                Some(i),
            );
        }
        if cv.streaming {
            let model_name = cv.streaming_model.as_deref().unwrap_or("...");
            let live_lbl = self.append_streaming_placeholder("HyprPilot", model_name);
            let has_partial = !cv.streaming_reply.is_empty() || !cv.tool_trace.is_empty();
            {
                let mut st = self.state.borrow_mut();
                st.live_label = Some(live_lbl);
                st.live_model = model_name.to_string();
                st.send_btn.set_visible(false);
                st.stop_btn.set_visible(true);
                st.status_lbl
                    .set_text(&format!("Streaming ({model_name})..."));
                st.status_lbl.set_visible(true);
            }
            if !cv.tool_trace.is_empty() {
                self.sync_live_holotable();
            }
            if has_partial {
                self.render_live_now();
            }
        } else if cv.conversation_id.is_some() {
            let st = self.state.borrow();
            let toast_active = st
                .toast_until
                .is_some_and(|t| t > std::time::Instant::now());
            st.stop_btn.set_visible(false);
            st.send_btn.set_visible(true);
            if !toast_active {
                st.status_lbl.set_visible(false);
            }
        }
        self.refresh_history();
        if self.is_find_bar_visible() {
            self.run_find_in_thread();
        }
        self.scroll_to_bottom();
    }

    fn handle_daemon_event(&self, ev: DaemonEvent) {
        match ev {
            DaemonEvent::Hello { .. } | DaemonEvent::Shutdown | DaemonEvent::Disconnected => {}
            DaemonEvent::GlobalSnapshot(gs) => {
                self.apply_global_state(gs);
            }
            DaemonEvent::ConversationSync(cv) => {
                self.apply_conversation_view(cv);
            }
            DaemonEvent::SearchResults {
                query,
                results,
                has_more,
                offset,
            } => {
                let matches_active = {
                    let mut st = self.state.borrow_mut();
                    let cur = st.search_entry.text().to_string();
                    if cur != query {
                        false
                    } else {
                        st.history_has_more = has_more;
                        if query.trim().is_empty() {
                            if offset == 0 {
                                st.history = results;
                                st.history_extra_pages.clear();
                            } else {
                                for r in results {
                                    if !st.history.iter().any(|h| h.id == r.id)
                                        && !st.history_extra_pages.iter().any(|h| h.id == r.id)
                                    {
                                        st.history_extra_pages.push(r);
                                    }
                                }
                            }
                        } else if offset == 0 {
                            st.search_results = Some(results);
                        } else {
                            let dest = st.search_results.get_or_insert_with(Vec::new);
                            for r in results {
                                if !dest.iter().any(|h| h.id == r.id) {
                                    dest.push(r);
                                }
                            }
                        }
                        true
                    }
                };
                if matches_active {
                    self.refresh_history();
                }
            }
            DaemonEvent::StreamStarted {
                conversation_id,
                title,
                model,
                user_prompt,
                regenerate,
                auto_follow_idle,
            } => {
                let should_attach = {
                    let mut st = self.state.borrow_mut();
                    if !st
                        .active_streams
                        .iter()
                        .any(|s| s.conversation_id == conversation_id)
                    {
                        st.active_streams.push(ActiveStreamSummary {
                            conversation_id,
                            title: title.clone(),
                            model: model.clone(),
                        });
                    }
                    let idle_new_chat = auto_follow_idle
                        && st.active_conversation_id.is_none()
                        && st.messages.is_empty()
                        && !st.current_streaming;
                    st.active_conversation_id == Some(conversation_id) || idle_new_chat
                };

                if should_attach {
                    {
                        let mut st = self.state.borrow_mut();
                        st.pending_send = false;
                        st.active_conversation_id = Some(conversation_id);
                        st.current_streaming = true;
                        st.live_text.clear();
                        st.tool_trace.clear();
                        st.live_holotable = None;
                        st.live_holo_slot = None;
                        st.live_model = model.clone();
                        st.content_stack.set_visible_child_name("thread");
                        if regenerate {
                            if st.messages.last().is_some_and(|m| m.role == "assistant") {
                                st.messages.pop();
                                if let Some(last_w) = st.msg_box.last_child() {
                                    st.msg_box.remove(&last_w);
                                }
                            }
                        } else if !user_prompt.is_empty() {
                            st.messages.push(WireMessage {
                                role: "user".into(),
                                content: user_prompt.clone(),
                                model: Some(model.clone()),
                                stats: None,
                            });
                        }
                    }
                    self.emit_title(&title);
                    if !regenerate && !user_prompt.is_empty() {
                        let idx = self.state.borrow().messages.len().checked_sub(1);
                        self.append_rendered_message("user", &user_prompt, None, None, false, idx);
                    }
                    let live_lbl = self.append_streaming_placeholder("HyprPilot", &model);
                    {
                        let mut st = self.state.borrow_mut();
                        st.live_label = Some(live_lbl);
                        st.send_btn.set_visible(false);
                        st.stop_btn.set_visible(true);
                        st.status_lbl.set_text(&format!("Streaming ({model})..."));
                        st.status_lbl.set_visible(true);
                    }
                    self.scroll_to_bottom();
                }
                self.refresh_history();
            }
            DaemonEvent::ProfileUpdated { message, .. } => {
                self.show_status_banner(&message);
            }
            DaemonEvent::StreamDelta {
                conversation_id,
                chunk,
            } => {
                let live_update = {
                    let mut st = self.state.borrow_mut();
                    if st.active_conversation_id == Some(conversation_id) {
                        st.live_text.push_str(&chunk);
                        st.live_label
                            .as_ref()
                            .map(|lbl| (lbl.clone(), st.live_text.clone()))
                    } else {
                        None
                    }
                };
                if live_update.is_some() {
                    self.schedule_live_render();
                }
            }
            DaemonEvent::StreamProviderSwitched {
                conversation_id,
                provider_id: _,
                provider_name,
                model,
            } => {
                let should_sync_holo = {
                    let mut st = self.state.borrow_mut();
                    if let Some(entry) = st
                        .active_streams
                        .iter_mut()
                        .find(|s| s.conversation_id == conversation_id)
                    {
                        entry.model = model.clone();
                    }
                    if st.active_conversation_id == Some(conversation_id) {
                        st.live_model = model.clone();
                        if let Some(chip) = &st.live_model_chip {
                            chip.set_text(&model);
                        }
                        st.status_lbl
                            .set_text(&format!("Failover → {provider_name} ({model})..."));
                        st.status_lbl.set_visible(true);
                        !st.tool_trace.is_empty()
                    } else {
                        false
                    }
                };
                if should_sync_holo {
                    self.sync_live_holotable();
                }
            }
            DaemonEvent::ToolTraceUpdated {
                conversation_id,
                node,
            } => {
                let updated = {
                    let mut st = self.state.borrow_mut();
                    if st.active_conversation_id == Some(conversation_id) {
                        if let Some(existing) =
                            st.tool_trace.iter_mut().find(|item| item.step == node.step)
                        {
                            *existing = node;
                        } else {
                            st.tool_trace.push(node);
                        }
                        st.current_streaming
                    } else {
                        false
                    }
                };
                if updated {
                    self.sync_live_holotable();
                }
            }
            DaemonEvent::StreamFinished {
                conversation_id,
                model,
                final_text,
                stats,
                error,
            } => {
                let (was_viewing, old_lbl, completed_trace) = {
                    let mut st = self.state.borrow_mut();
                    st.active_streams
                        .retain(|s| s.conversation_id != conversation_id);
                    let viewing = st.active_conversation_id == Some(conversation_id);
                    if viewing {
                        let completed_trace = st.tool_trace.clone();
                        st.current_streaming = false;
                        st.live_text.clear();
                        st.tool_trace.clear();
                        st.live_holotable = None;
                        st.live_holo_slot = None;
                        st.live_model_chip = None;
                        (true, st.live_label.take(), completed_trace)
                    } else {
                        (false, None, Vec::new())
                    }
                };
                if was_viewing {
                    if let Some(lbl) = old_lbl {
                        if let Some(parent) = lbl.parent() {
                            self.state.borrow().msg_box.remove(&parent);
                        }
                    }
                    if error.is_some() {
                        self.append_error_bubble(&crate::agent::strip_tool_trace_blocks(
                            &final_text,
                        ));
                        if let Some(trace) = crate::agent::format_tool_trace_block(&completed_trace)
                        {
                            self.append_rendered_message(
                                "assistant",
                                &trace,
                                Some(&model),
                                None,
                                false,
                                None,
                            );
                        }
                    } else if final_text.trim().is_empty() {
                        // Stopped before the first token: no reply card.
                    } else {
                        self.state.borrow_mut().messages.push(WireMessage {
                            role: "assistant".into(),
                            content: final_text.clone(),
                            model: Some(model.clone()),
                            stats: stats.clone(),
                        });
                        self.append_rendered_message(
                            "assistant",
                            &final_text,
                            Some(&model),
                            stats.as_ref(),
                            true,
                            None,
                        );
                    }
                    {
                        let mut st = self.state.borrow_mut();
                        st.pending_send = false;
                        st.stop_btn.set_visible(false);
                        st.send_btn.set_visible(true);
                        let buf = st.composer.buffer();
                        let has_text = !buf
                            .text(&buf.start_iter(), &buf.end_iter(), false)
                            .trim()
                            .is_empty();
                        st.send_btn.set_sensitive(has_text && st.daemon.is_some());
                        st.status_lbl.set_visible(false);
                    }
                    if error.is_some() {
                        self.scroll_to_bottom();
                    } else {
                        self.scroll_to_bottom_if_following();
                    }
                }
                if self.is_find_bar_visible() {
                    self.run_find_in_thread();
                }
                self.refresh_history();
            }
        }
    }

    /// Avatar + name + model chip row shown above every assistant reply.
    fn assistant_header(model: Option<&str>) -> gtk4::Box {
        Self::assistant_header_with_chip(model, false).0
    }

    fn assistant_header_with_chip(
        model: Option<&str>,
        always_chip: bool,
    ) -> (gtk4::Box, Option<gtk4::Label>) {
        let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        header.add_css_class("hypr-reply-header");
        let avatar = gtk4::Label::new(Some("✦"));
        avatar.add_css_class("hypr-avatar");
        avatar.set_valign(gtk4::Align::Center);
        let name = gtk4::Label::new(Some("HyprPilot"));
        name.add_css_class("hypr-reply-name");
        name.set_valign(gtk4::Align::Center);
        header.append(&avatar);
        header.append(&name);
        let chip_opt = if always_chip || model.is_some_and(|m| !m.trim().is_empty()) {
            let text = model.unwrap_or("").trim();
            let chip = gtk4::Label::new(Some(text));
            chip.add_css_class("hypr-model-chip");
            chip.set_valign(gtk4::Align::Center);
            chip.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
            chip.set_max_width_chars(36);
            header.append(&chip);
            Some(chip)
        } else {
            None
        };
        (header, chip_opt)
    }

    fn append_streaming_placeholder(&self, _provider_name: &str, model: &str) -> gtk4::Label {
        let card = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        card.add_css_class("hypr-reply");
        card.add_css_class("hypr-reply-streaming");
        let (header, chip_opt) = Self::assistant_header_with_chip(Some(model), true);
        card.append(&header);

        // Persistent live Tactical Holotable mount (never torn down by text delta updates)
        let holo_slot = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        holo_slot.set_visible(false);

        // DeepSeek-style animated "Thinking" indicator until the first token arrives.
        let thinking = gtk4::Box::new(gtk4::Orientation::Horizontal, 3);
        thinking.add_css_class("hypr-thinking");
        let t_lbl = gtk4::Label::new(Some("Thinking"));
        thinking.append(&t_lbl);
        for i in 0..3 {
            let dot = gtk4::Label::new(Some("•"));
            dot.add_css_class("hypr-thinking-dot");
            dot.add_css_class(&format!("hypr-thinking-dot-{i}"));
            thinking.append(&dot);
        }

        // Hidden anchor label: StreamFinished locates (and removes) this card through it.
        let anchor = gtk4::Label::new(None);
        anchor.set_visible(false);
        // Markdown is rendered live into this box as tokens arrive (throttled).
        let live_md = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        live_md.add_css_class("hypr-reply-body");
        live_md.set_visible(false);

        card.append(&holo_slot);
        card.append(&thinking);
        card.append(&anchor);
        card.append(&live_md);
        {
            let mut st = self.state.borrow_mut();
            st.live_holo_slot = Some(holo_slot);
            st.live_model_chip = chip_opt;
        }
        self.state.borrow().msg_box.append(&card);
        anchor
    }

    fn sync_live_holotable(&self) {
        let (trace, model, slot, existing, anchor) = {
            let st = self.state.borrow();
            (
                st.tool_trace.clone(),
                st.live_model.clone(),
                st.live_holo_slot.clone(),
                st.live_holotable.clone(),
                st.live_label.clone(),
            )
        };
        if trace.is_empty() {
            return;
        }
        let Some(slot) = slot else { return };
        if let Some(handle) = existing {
            handle.update(&trace, Some(&model), true);
        } else {
            clear_box(&slot);
            let handle = crate::ui::holotable::build_live_holotable_card(&trace, &model);
            slot.append(&handle.root);
            slot.set_visible(true);
            self.state.borrow_mut().live_holotable = Some(handle);
        }
        if let Some(a) = anchor {
            if let Some(thinking) = a.prev_sibling() {
                if thinking.is_visible() {
                    thinking.set_visible(false);
                }
            }
        }
        self.scroll_to_bottom_if_following();
    }

    /// Schedules a throttled live Markdown render of the streaming reply.
    fn schedule_live_render(&self) {
        let delay_ms = {
            let mut st = self.state.borrow_mut();
            if st.live_render_pending {
                return;
            }
            st.live_render_pending = true;
            // Re-rendering is O(length); slow down for very long replies.
            if st.live_text.len() > 12_000 { 300 } else { 90 }
        };
        let pane = self.clone();
        gtk4::glib::timeout_add_local_once(Duration::from_millis(delay_ms), move || {
            pane.render_live_now();
        });
    }

    fn render_live_now(&self) {
        let (anchor, text, has_trace) = {
            let mut st = self.state.borrow_mut();
            st.live_render_pending = false;
            (
                st.live_label.clone(),
                st.live_text.clone(),
                !st.tool_trace.is_empty(),
            )
        };
        let Some(anchor) = anchor else { return };
        if let Some(thinking) = anchor.prev_sibling() {
            if thinking.is_visible() && (!text.is_empty() || has_trace) {
                thinking.set_visible(false);
            }
        }
        let Some(live_md) = anchor
            .next_sibling()
            .and_then(|w| w.downcast::<gtk4::Box>().ok())
        else {
            return;
        };
        while let Some(child) = live_md.first_child() {
            live_md.remove(&child);
        }
        // Artifacts stay as plain code cards until the reply is complete.
        // Live Holotable owns tool execution visualization in `live_holo_slot` above `live_md`.
        render_markdown_widgets_opts(&live_md, &text, None, false, has_trace);
        if !text.is_empty() {
            let cursor = gtk4::Label::new(Some("▍"));
            cursor.add_css_class("hypr-stream-cursor");
            cursor.set_halign(gtk4::Align::Start);
            live_md.append(&cursor);
        }
        live_md.set_visible(!text.is_empty());
        self.scroll_to_bottom_if_following();
    }

    fn append_error_bubble(&self, msg: &str) {
        let friendly = crate::ai::classify_friendly_error(msg);
        let card = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        card.add_css_class("hypr-error-card");
        let icon = gtk4::Label::new(Some("!"));
        icon.add_css_class("hypr-error-icon");
        icon.set_valign(gtk4::Align::Start);
        let col = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        col.set_hexpand(true);
        let title = gtk4::Label::new(Some(&friendly.headline));
        title.add_css_class("hypr-error-title");
        title.set_xalign(0.0);
        title.set_wrap(true);
        let guidance = gtk4::Label::new(Some(&friendly.guidance));
        guidance.add_css_class("hypr-error-guidance");
        guidance.set_wrap(true);
        guidance.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        guidance.set_xalign(0.0);
        let lbl = gtk4::Label::new(Some(msg));
        lbl.set_wrap(true);
        lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        lbl.set_selectable(true);
        lbl.set_xalign(0.0);
        lbl.add_css_class("hypr-error-body");
        col.append(&title);
        col.append(&guidance);
        col.append(&lbl);

        let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        actions.set_margin_top(4);
        match friendly.hint {
            crate::ai::ErrorRecoveryHint::OpenSettings => {
                let set_btn = gtk4::Button::with_label("Open Settings");
                set_btn.add_css_class("hypr-action-pill");
                set_btn.set_tooltip_text(Some("Verify API key & provider settings (Ctrl+,)"));
                let st_rc = self.state.clone();
                set_btn.connect_clicked(move |_| {
                    if let Some(cb) = st_rc.borrow().on_open_settings.clone() {
                        cb();
                    }
                });
                actions.append(&set_btn);
            }
            crate::ai::ErrorRecoveryHint::SwitchModel => {
                let mod_btn = gtk4::Button::with_label("Switch Model");
                mod_btn.add_css_class("hypr-action-pill");
                mod_btn.set_tooltip_text(Some("Choose another model (Ctrl+M)"));
                let pane_mod = self.clone();
                mod_btn.connect_clicked(move |_| pane_mod.open_model_picker());
                actions.append(&mod_btn);
            }
            crate::ai::ErrorRecoveryHint::CheckNetwork => {
                let set_btn = gtk4::Button::with_label("Provider Settings");
                set_btn.add_css_class("flat");
                set_btn.add_css_class("hypr-action-pill");
                let st_rc = self.state.clone();
                set_btn.connect_clicked(move |_| {
                    if let Some(cb) = st_rc.borrow().on_open_settings.clone() {
                        cb();
                    }
                });
                actions.append(&set_btn);
            }
            crate::ai::ErrorRecoveryHint::Retry => {}
        }
        let retry_btn = gtk4::Button::with_label("Retry");
        retry_btn.add_css_class("flat");
        retry_btn.add_css_class("hypr-action-pill");
        retry_btn.set_tooltip_text(Some("Retry last prompt (Ctrl+Shift+R)"));
        let pane_retry = self.clone();
        retry_btn.connect_clicked(move |_| pane_retry.regenerate_last_reply());
        actions.append(&retry_btn);
        col.append(&actions);

        card.append(&icon);
        card.append(&col);
        self.state.borrow().msg_box.append(&card);
    }

    fn append_rendered_message(
        &self,
        role: &str,
        content: &str,
        model_badge: Option<&str>,
        stats: Option<&ResponseStats>,
        is_latest_reply: bool,
        msg_index: Option<usize>,
    ) {
        if role == "error" {
            self.append_error_bubble(content);
            return;
        }
        if role == "user" {
            // Right-aligned bubble with hover actions (ChatGPT / Claude / DeepSeek / Kimi).
            let outer = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            outer.add_css_class("hypr-user-turn");
            outer.set_halign(gtk4::Align::End);

            let bubble = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
            bubble.add_css_class("hypr-user-bubble");
            bubble.set_halign(gtk4::Align::End);
            let display_text = crate::attachments::format_prompt_for_display(content);
            let lbl = gtk4::Label::new(Some(&display_text));
            lbl.set_wrap(true);
            lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
            lbl.set_max_width_chars(62);
            lbl.set_selectable(true);
            lbl.set_xalign(0.0);
            bubble.append(&lbl);

            let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 2);
            actions.add_css_class("hypr-msg-actions");
            actions.set_halign(gtk4::Align::End);
            actions.append(&copy_button(&display_text, "Copy message", false));
            let edit = icon_action_button("hp-edit-symbolic", "Edit and resend as a branch");
            {
                let pane = self.clone();
                let raw_content = content.to_string();
                edit.connect_clicked(move |_| {
                    let parsed = crate::attachments::extract_prompt_parts(&raw_content);
                    let cid = pane.state.borrow().active_conversation_id;
                    pane.set_branch_target(cid.zip(msg_index));
                    {
                        let mut st = pane.state.borrow_mut();
                        st.pending_attachments = parsed
                            .images
                            .into_iter()
                            .map(|img| crate::attachments::Attachment {
                                filename: img.filename,
                                kind: crate::attachments::AttachmentKind::Image {
                                    mime_type: img.mime_type,
                                    base64: img.base64,
                                },
                            })
                            .collect();
                    }
                    pane.refresh_attachment_chips();
                    pane.load_into_composer(&parsed.text);
                });
            }
            actions.append(&edit);

            outer.append(&bubble);
            outer.append(&actions);
            self.state.borrow().msg_box.append(&outer);
            return;
        }

        // Assistant reply: unboxed, full-width reading text (Claude), action bar (ChatGPT).
        if is_latest_reply {
            self.demote_previous_latest_reply();
        }
        let card = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        card.add_css_class("hypr-reply");
        if is_latest_reply {
            card.add_css_class("hypr-reply-latest");
        }
        card.append(&Self::assistant_header(model_badge));

        let body_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        body_box.add_css_class("hypr-reply-body");
        let preview_cb = self.on_preview.borrow().clone();
        render_markdown_widgets_with_preview(&body_box, content, preview_cb, is_latest_reply);
        card.append(&body_box);

        let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 2);
        actions.add_css_class("hypr-msg-actions");
        let clean_content = crate::agent::strip_tool_trace_blocks(content);
        actions.append(&copy_button(&clean_content, "Copy reply", false));
        if is_latest_reply {
            let regen = icon_action_button("hp-retry-symbolic", "Regenerate reply");
            regen.add_css_class("hypr-regen-btn");
            let pane_regen = self.clone();
            regen.connect_clicked(move |_| pane_regen.regenerate_last());
            actions.append(&regen);
        }
        if let Some(st) = stats {
            let compact = st.format_compact();
            if !compact.is_empty() {
                let stats_lbl = gtk4::Label::new(Some(&compact));
                stats_lbl.add_css_class("hypr-msg-stats");
                stats_lbl.set_margin_start(6);
                stats_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                actions.append(&stats_lbl);
            }
        }
        card.append(&actions);

        self.state.borrow().msg_box.append(&card);
    }

    /// Only the newest reply keeps its Regenerate button and always-visible action bar.
    fn demote_previous_latest_reply(&self) {
        let msg_box = self.state.borrow().msg_box.clone();
        let mut child = msg_box.first_child();
        while let Some(w) = child {
            if w.has_css_class("hypr-reply-latest") {
                w.remove_css_class("hypr-reply-latest");
                let mut stack = vec![w.clone()];
                while let Some(node) = stack.pop() {
                    if node.has_css_class("hypr-regen-btn") {
                        node.set_visible(false);
                    }
                    let mut c = node.first_child();
                    while let Some(cc) = c {
                        stack.push(cc.clone());
                        c = cc.next_sibling();
                    }
                }
            }
            child = w.next_sibling();
        }
    }

    /// Puts an earlier prompt back into the composer so it can be edited and re-sent.
    /// Arms (or clears) "edit earlier message" mode and its banner above the composer.
    fn set_branch_target(&self, target: Option<(i64, usize)>) {
        let mut st = self.state.borrow_mut();
        st.branch_target = target;
        st.edit_banner.set_visible(target.is_some());
    }

    fn load_into_composer(&self, text: &str) {
        let composer = self.state.borrow().composer.clone();
        let buf = composer.buffer();
        buf.set_text(text);
        buf.place_cursor(&buf.end_iter());
        composer.grab_focus();
    }

    pub fn scroll_to_bottom(&self) {
        let scrolled = self.state.borrow().scrolled.clone();
        let sc_idle = scrolled.clone();
        gtk4::glib::idle_add_local_once(move || {
            let adj = sc_idle.vadjustment();
            adj.set_value((adj.upper() - adj.page_size()).max(0.0));
        });
        // Re-snap after GTK's layout pass when newly appended error/Holotable cards grow `upper`.
        gtk4::glib::timeout_add_local_once(Duration::from_millis(45), move || {
            let adj = scrolled.vadjustment();
            adj.set_value((adj.upper() - adj.page_size()).max(0.0));
        });
    }

    pub fn scroll_to_bottom_if_following(&self) {
        let scrolled = self.state.borrow().scrolled.clone();
        let adj = scrolled.vadjustment();
        let prev_upper = adj.upper();
        let near_bottom = adj.value() + adj.page_size() >= prev_upper - 48.0;
        if near_bottom {
            let sc_idle = scrolled.clone();
            gtk4::glib::idle_add_local_once(move || {
                let adj = sc_idle.vadjustment();
                adj.set_value((adj.upper() - adj.page_size()).max(0.0));
            });
            // Re-snap after GTK's layout pass when newly-revealed Holotable / tool cards grow `upper`.
            gtk4::glib::timeout_add_local_once(Duration::from_millis(45), move || {
                let adj = scrolled.vadjustment();
                if adj.value() + adj.page_size() >= prev_upper - 48.0 {
                    adj.set_value((adj.upper() - adj.page_size()).max(0.0));
                }
            });
        }
    }

    pub fn self_test_render_and_reset(&self) {
        self.state
            .borrow()
            .content_stack
            .set_visible_child_name("thread");
        self.append_rendered_message("user", "how to find dir", None, None, false, Some(0));
        let demo_trace = crate::agent::format_tool_trace_block(&[
            crate::agent::ToolTraceNode {
                step: 1,
                tool: "run_shell".into(),
                summary: "wg show".into(),
                purpose: "Inspect active WireGuard tunnel".into(),
                status: "ok".into(),
                turn: 1,
                domain: "sys".into(),
                risk: "auto".into(),
                target: "localhost".into(),
                duration_ms: Some(48),
                output_preview: "interface: wg0".into(),
                output_bytes: 14,
                ..Default::default()
            },
            crate::agent::ToolTraceNode {
                step: 2,
                tool: "web_search".into(),
                summary: "Hyprland latest release".into(),
                purpose: "Check latest release notes".into(),
                status: "ok".into(),
                turn: 1,
                domain: "web".into(),
                risk: "auto".into(),
                target: "duckduckgo".into(),
                duration_ms: Some(412),
                ..Default::default()
            },
            crate::agent::ToolTraceNode {
                step: 3,
                tool: "ssh_run".into(),
                summary: "SSH ops@node01: uname -a".into(),
                purpose: "Verify remote kernel".into(),
                status: "ok".into(),
                turn: 2,
                domain: "ssh".into(),
                risk: "auto".into(),
                target: "ops@node01".into(),
                duration_ms: Some(320),
                ..Default::default()
            },
            crate::agent::ToolTraceNode {
                step: 4,
                tool: "analyze_dir".into(),
                summary: "Analyze directory ~/Downloads".into(),
                purpose: "Summarize directory footprint".into(),
                status: "ok".into(),
                turn: 3,
                domain: "fs".into(),
                risk: "auto".into(),
                target: "~/Downloads".into(),
                duration_ms: Some(95),
                ..Default::default()
            },
        ])
        .unwrap_or_default();
        self.append_rendered_message(
            "assistant",
            &format!(
                "# Directory Search\n\nUse **find** with `type <d>`:\n\n| Flag | Meaning |\n| --- | --- |\n| -type d | Directories |\n\n```bash\nfind . -type d -name foo\n```{demo_trace}"
            ),
            Some("test-model"),
            None,
            true,
            None,
        );
        let msg_box = self.state.borrow().msg_box.clone();
        assert!(
            msg_box.first_child().is_some(),
            "expected rendered user bubble"
        );
        assert!(
            msg_box.first_child() != msg_box.last_child(),
            "expected rendered assistant bubble"
        );
        self.sync_providers_from_config();
        self.new_chat();
        assert_eq!(
            self.state
                .borrow()
                .content_stack
                .visible_child_name()
                .as_deref(),
            Some("welcome")
        );
        assert!(
            msg_box.first_child().is_none(),
            "expected new_chat to clear bubbles"
        );
    }
}

fn clear_box(container: &gtk4::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, NaiveDate, TimeZone};

    fn rfc3339_local(y: i32, m: u32, d: u32, h: u32) -> String {
        Local
            .with_ymd_and_hms(y, m, d, h, 30, 0)
            .single()
            .expect("valid local time")
            .to_rfc3339()
    }

    #[test]
    fn recency_groups_follow_local_calendar_days() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let cases = [
            (rfc3339_local(2026, 11, 29, 0), RecencyGroup::Today),
            (rfc3339_local(2026, 11, 29, 23), RecencyGroup::Today),
            (rfc3339_local(2026, 11, 28, 23), RecencyGroup::Yesterday),
            (rfc3339_local(2026, 11, 27, 12), RecencyGroup::Previous7Days),
            (rfc3339_local(2026, 11, 22, 12), RecencyGroup::Previous7Days),
            (
                rfc3339_local(2026, 11, 21, 12),
                RecencyGroup::Previous30Days,
            ),
            (
                rfc3339_local(2026, 10, 30, 12),
                RecencyGroup::Previous30Days,
            ),
            (rfc3339_local(2026, 10, 29, 12), RecencyGroup::Older),
            // Clock skew (timestamp slightly in the future) still counts as today.
            (rfc3339_local(2026, 11, 30, 1), RecencyGroup::Today),
        ];
        for (ts, expected) in cases {
            assert_eq!(recency_group(&ts, today), expected, "for {ts}");
        }
    }

    #[test]
    fn thread_column_scales_with_window_within_readable_bounds() {
        assert_eq!(thread_column_width(600), 720); // small floating window: reading minimum
        assert_eq!(thread_column_width(1000), 840);
        assert_eq!(thread_column_width(1348), 880); // capped at comfortable editorial width
        assert_eq!(thread_column_width(1637), 880);
        assert_eq!(thread_column_width(3000), 880);
    }

    #[test]
    fn missing_or_bad_timestamps_are_grouped_as_older() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        assert_eq!(recency_group("", today), RecencyGroup::Older);
        assert_eq!(recency_group("yesterday-ish", today), RecencyGroup::Older);
        assert_eq!(short_timestamp("", today), None);
    }

    #[test]
    fn short_timestamps_use_time_today_and_dates_later() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        assert_eq!(
            short_timestamp(&rfc3339_local(2026, 11, 29, 14), today).as_deref(),
            Some("14:30")
        );
        assert_eq!(
            short_timestamp(&rfc3339_local(2026, 11, 28, 9), today).as_deref(),
            Some("Yesterday")
        );
        assert_eq!(
            short_timestamp(&rfc3339_local(2026, 9, 3, 9), today).as_deref(),
            Some("3 Sep 2026")
        );
    }
}
