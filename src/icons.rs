//! Unified crisp `currentColor` vector SVG icon catalog and extensible `PerchAssets`
//! `gpui::AssetSource` serving both Waldo and Quaker desktop interfaces.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString, Svg, prelude::*, svg};

use crate::{color::Color, theme::ui_length};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconName {
    Activity,
    Alert,
    ArrowDown,
    ArrowRight,
    Bell,
    Box,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    Clock,
    CmdClover,
    Code,
    CollapseAll,
    Copy,
    Cpu,
    Download,
    Edit,
    ExpandAll,
    Eye,
    EyeOff,
    FileText,
    Flow,
    Folder,
    FolderOpen,
    FolderPlus,
    Folders,
    Follow,
    Globe,
    History,
    Home,
    Info,
    Key,
    KeyDiagonal,
    Layers,
    Link,
    List,
    Lock,
    Moon,
    More,
    PanelLeft,
    Pause,
    Play,
    Plus,
    Pulse,
    Refresh,
    Search,
    Settings,
    Shield,
    ShieldCheck,
    Sliders,
    Stop,
    Sun,
    Terminal,
    Trash,
    Users,
    Warning,
    WinClose,
    WinMax,
    WinMin,
    WinRestore,
    X,
}

impl IconName {
    pub const ALL: &'static [IconName] = &[
        Self::Activity,
        Self::Alert,
        Self::ArrowDown,
        Self::ArrowRight,
        Self::Bell,
        Self::Box,
        Self::Check,
        Self::ChevronDown,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::Clock,
        Self::CmdClover,
        Self::Code,
        Self::CollapseAll,
        Self::Copy,
        Self::Cpu,
        Self::Download,
        Self::Edit,
        Self::ExpandAll,
        Self::Eye,
        Self::EyeOff,
        Self::FileText,
        Self::Flow,
        Self::Folder,
        Self::FolderOpen,
        Self::FolderPlus,
        Self::Folders,
        Self::Follow,
        Self::Globe,
        Self::History,
        Self::Home,
        Self::Info,
        Self::Key,
        Self::KeyDiagonal,
        Self::Layers,
        Self::Link,
        Self::List,
        Self::Lock,
        Self::Moon,
        Self::More,
        Self::PanelLeft,
        Self::Pause,
        Self::Play,
        Self::Plus,
        Self::Pulse,
        Self::Refresh,
        Self::Search,
        Self::Settings,
        Self::Shield,
        Self::ShieldCheck,
        Self::Sliders,
        Self::Stop,
        Self::Sun,
        Self::Terminal,
        Self::Trash,
        Self::Users,
        Self::Warning,
        Self::WinClose,
        Self::WinMax,
        Self::WinMin,
        Self::WinRestore,
        Self::X,
    ];

    #[inline]
    pub const fn path(self) -> &'static str {
        match self {
            Self::Activity => "icons/activity.svg",
            Self::Alert => "icons/alert.svg",
            Self::ArrowDown => "icons/arrow-down.svg",
            Self::ArrowRight => "icons/arrow-right.svg",
            Self::Bell => "icons/bell.svg",
            Self::Box => "icons/box.svg",
            Self::Check => "icons/check.svg",
            Self::ChevronDown => "icons/chevron-down.svg",
            Self::ChevronLeft => "icons/chevron-left.svg",
            Self::ChevronRight => "icons/chevron-right.svg",
            Self::Clock => "icons/clock.svg",
            Self::CmdClover => "icons/cmd-clover.svg",
            Self::Code => "icons/code.svg",
            Self::CollapseAll => "icons/collapse-all.svg",
            Self::Copy => "icons/copy.svg",
            Self::Cpu => "icons/cpu.svg",
            Self::Download => "icons/download.svg",
            Self::Edit => "icons/edit.svg",
            Self::ExpandAll => "icons/expand-all.svg",
            Self::Eye => "icons/eye.svg",
            Self::EyeOff => "icons/eye-off.svg",
            Self::FileText => "icons/file-text.svg",
            Self::Flow => "icons/flow.svg",
            Self::Folder => "icons/folder.svg",
            Self::FolderOpen => "icons/folder-open.svg",
            Self::FolderPlus => "icons/folder-plus.svg",
            Self::Folders => "icons/folders.svg",
            Self::Follow => "icons/follow.svg",
            Self::Globe => "icons/globe.svg",
            Self::History => "icons/history.svg",
            Self::Home => "icons/home.svg",
            Self::Info => "icons/info.svg",
            Self::Key => "icons/key.svg",
            Self::KeyDiagonal => "icons/key-diagonal.svg",
            Self::Layers => "icons/layers.svg",
            Self::Link => "icons/link.svg",
            Self::List => "icons/list.svg",
            Self::Lock => "icons/lock.svg",
            Self::Moon => "icons/moon.svg",
            Self::More => "icons/more.svg",
            Self::PanelLeft => "icons/panel-left.svg",
            Self::Pause => "icons/pause.svg",
            Self::Play => "icons/play.svg",
            Self::Plus => "icons/plus.svg",
            Self::Pulse => "icons/pulse.svg",
            Self::Refresh => "icons/refresh.svg",
            Self::Search => "icons/search.svg",
            Self::Settings => "icons/settings.svg",
            Self::Shield => "icons/shield.svg",
            Self::ShieldCheck => "icons/shield-check.svg",
            Self::Sliders => "icons/sliders.svg",
            Self::Stop => "icons/stop.svg",
            Self::Sun => "icons/sun.svg",
            Self::Terminal => "icons/terminal.svg",
            Self::Trash => "icons/trash.svg",
            Self::Users => "icons/users.svg",
            Self::Warning => "icons/warning.svg",
            Self::WinClose => "icons/win-close.svg",
            Self::WinMax => "icons/win-max.svg",
            Self::WinMin => "icons/win-min.svg",
            Self::WinRestore => "icons/win-restore.svg",
            Self::X => "icons/x.svg",
        }
    }

    /// Direct constant-time string dispatch avoiding linear scan over `Self::ALL`.
    #[inline]
    pub fn from_path(path: &str) -> Option<Self> {
        Some(match path {
            "icons/activity.svg" => Self::Activity,
            "icons/alert.svg" => Self::Alert,
            "icons/arrow-down.svg" => Self::ArrowDown,
            "icons/arrow-right.svg" => Self::ArrowRight,
            "icons/bell.svg" => Self::Bell,
            "icons/box.svg" => Self::Box,
            "icons/check.svg" => Self::Check,
            "icons/chevron-down.svg" => Self::ChevronDown,
            "icons/chevron-left.svg" => Self::ChevronLeft,
            "icons/chevron-right.svg" => Self::ChevronRight,
            "icons/clock.svg" => Self::Clock,
            "icons/cmd-clover.svg" => Self::CmdClover,
            "icons/code.svg" => Self::Code,
            "icons/collapse-all.svg" => Self::CollapseAll,
            "icons/copy.svg" => Self::Copy,
            "icons/cpu.svg" => Self::Cpu,
            "icons/download.svg" => Self::Download,
            "icons/edit.svg" => Self::Edit,
            "icons/expand-all.svg" => Self::ExpandAll,
            "icons/eye.svg" => Self::Eye,
            "icons/eye-off.svg" => Self::EyeOff,
            "icons/file-text.svg" => Self::FileText,
            "icons/flow.svg" => Self::Flow,
            "icons/folder.svg" => Self::Folder,
            "icons/folder-open.svg" => Self::FolderOpen,
            "icons/folder-plus.svg" => Self::FolderPlus,
            "icons/folders.svg" => Self::Folders,
            "icons/follow.svg" => Self::Follow,
            "icons/globe.svg" => Self::Globe,
            "icons/history.svg" => Self::History,
            "icons/home.svg" => Self::Home,
            "icons/info.svg" => Self::Info,
            "icons/key.svg" => Self::Key,
            "icons/key-diagonal.svg" => Self::KeyDiagonal,
            "icons/layers.svg" => Self::Layers,
            "icons/link.svg" => Self::Link,
            "icons/list.svg" => Self::List,
            "icons/lock.svg" => Self::Lock,
            "icons/moon.svg" => Self::Moon,
            "icons/more.svg" => Self::More,
            "icons/panel-left.svg" => Self::PanelLeft,
            "icons/pause.svg" => Self::Pause,
            "icons/play.svg" => Self::Play,
            "icons/plus.svg" => Self::Plus,
            "icons/pulse.svg" => Self::Pulse,
            "icons/refresh.svg" => Self::Refresh,
            "icons/search.svg" => Self::Search,
            "icons/settings.svg" => Self::Settings,
            "icons/shield.svg" => Self::Shield,
            "icons/shield-check.svg" => Self::ShieldCheck,
            "icons/sliders.svg" => Self::Sliders,
            "icons/stop.svg" => Self::Stop,
            "icons/sun.svg" => Self::Sun,
            "icons/terminal.svg" => Self::Terminal,
            "icons/trash.svg" => Self::Trash,
            "icons/users.svg" => Self::Users,
            "icons/warning.svg" => Self::Warning,
            "icons/win-close.svg" => Self::WinClose,
            "icons/win-max.svg" => Self::WinMax,
            "icons/win-min.svg" => Self::WinMin,
            "icons/win-restore.svg" => Self::WinRestore,
            "icons/x.svg" => Self::X,
            _ => return None,
        })
    }

    pub const fn svg_bytes(self) -> &'static [u8] {
        match self {
            Self::Activity => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12h4l2-7 4 14 2-7h6"/></svg>"#,
            Self::Alert | Self::Warning => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/><path d="M12 9v4"/><path d="M12 17h.01"/></svg>"#,
            Self::ArrowDown => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v16"/><path d="m6 14 6 6 6-6"/></svg>"#,
            Self::ArrowRight => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>"#,
            Self::Bell => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M6 10a6 6 0 0 1 12 0c0 4 2 5 2 7H4c0-2 2-3 2-7Z"/><path d="M10 20h4"/></svg>"#,
            Self::Box => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/></svg>"#,
            Self::Check => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#,
            Self::ChevronDown => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#,
            Self::ChevronLeft => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#,
            Self::ChevronRight => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="m9 6 6 6-6 6"/></svg>"#,
            Self::Clock => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9.5"/><path d="M12 6.5V12l3.8 2.2"/></svg>"#,
            Self::CmdClover => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round"><path d="M18 3a3 3 0 0 0-3 3v12a3 3 0 0 0 3 3 3 3 0 0 0 3-3 3 3 0 0 0-3-3H6a3 3 0 0 0-3 3 3 3 0 0 0 3 3 3 3 0 0 0 3-3V6a3 3 0 0 0-3-3 3 3 0 0 0-3 3 3 3 0 0 0 3 3h12a3 3 0 0 0 3-3 3 3 0 0 0-3-3z"/></svg>"#,
            Self::Code => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m8 6-6 6 6 6"/><path d="m16 6 6 6-6 6"/><path d="m14 3-4 18"/></svg>"#,
            Self::CollapseAll => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m7 20 5-5 5 5"/><path d="m7 4 5 5 5-5"/></svg>"#,
            Self::Copy => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><rect width="13" height="13" x="9" y="9" rx="2.2" ry="2.2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>"#,
            Self::Cpu => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 1v5M15 1v5M9 18v5M15 18v5M1 9h5M1 15h5M18 9h5M18 15h5"/></svg>"#,
            Self::Download => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12"/><path d="m8 11 4 4 4-4"/><path d="M4 20h16"/></svg>"#,
            Self::Edit => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg>"#,
            Self::ExpandAll => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/></svg>"#,
            Self::Eye => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M2.06 12.35a1 1 0 0 1 0-.7C3.42 7.5 7.36 4.5 12 4.5s8.58 3 9.94 7.15a1 1 0 0 1 0 .7C20.58 16.5 16.64 19.5 12 19.5s-8.58-3-9.94-7.15Z"/><circle cx="12" cy="12" r="3"/></svg>"#,
            Self::EyeOff => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M10.73 5.08A10.43 10.43 0 0 1 12 5c4.64 0 8.58 3 9.94 7.15a1 1 0 0 1 0 .7 10.6 10.6 0 0 1-3.16 4.59"/><path d="M6.61 6.61A11 11 0 0 0 2.06 11.65a1 1 0 0 0 0 .7C3.42 16.5 7.36 19.5 12 19.5a10.4 10.4 0 0 0 5.39-1.48"/><path d="M14.12 14.12a3 3 0 0 1-4.24-4.24"/><path d="m2 2 20 20"/></svg>"#,
            Self::FileText => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/></svg>"#,
            Self::Flow => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="6" height="6" rx="1"/><rect x="15" y="15" width="6" height="6" rx="1"/><path d="M9 6h5a4 4 0 0 1 4 4v5"/><path d="M6 9v6a3 3 0 0 0 3 3h6"/></svg>"#,
            Self::Folder => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#,
            Self::FolderOpen => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/></svg>"#,
            Self::FolderPlus => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 10v6"/><path d="M9 13h6"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#,
            Self::Folders => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 17a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3.9a2 2 0 0 1-1.69-.9l-.81-1.2a2 2 0 0 0-1.67-.9H8a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2Z"/><path d="M2 8v11a2 2 0 0 0 2 2h14"/></svg>"#,
            Self::Follow => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h7"/><path d="M3 12h5"/><path d="M3 18h7"/><path d="M17 4v16"/><path d="m13 16 4 4 4-4"/></svg>"#,
            Self::Globe => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>"#,
            Self::History => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 2"/></svg>"#,
            Self::Home => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"#,
            Self::Info => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 11v6"/><path d="M12 7h.01"/></svg>"#,
            Self::Key => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><circle cx="7.5" cy="15.5" r="5.5"/><path d="m21 2-9.6 9.6"/><path d="m15.5 7.5 3 3L22 7l-3-3"/></svg>"#,
            Self::KeyDiagonal => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="7.5" cy="16.5" r="3.9"/><path d="M10.3 13.7 19.2 4.8"/><path d="M17.8 6.2 20.1 8.5"/><path d="M15.0 9.0 17.2 11.2"/></svg>"#,
            Self::Layers => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m12 3 9 4.5-9 4.5-9-4.5L12 3Z"/><path d="m3 12 9 4.5 9-4.5"/><path d="m3 16.5 9 4.5 9-4.5"/></svg>"#,
            Self::Link => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7 0l2-2a5 5 0 0 0-7-7l-1 1"/><path d="M14 11a5 5 0 0 0-7 0l-2 2a5 5 0 0 0 7 7l1-1"/></svg>"#,
            Self::List => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M8 6h13"/><path d="M8 12h13"/><path d="M8 18h13"/><path d="M3 6h.01"/><path d="M3 12h.01"/><path d="M3 18h.01"/></svg>"#,
            Self::Lock => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>"#,
            Self::Moon => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>"#,
            Self::More => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="5" cy="12" r="1.5"/><circle cx="12" cy="12" r="1.5"/><circle cx="19" cy="12" r="1.5"/></svg>"#,
            Self::PanelLeft => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/></svg>"#,
            Self::Pause => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.95" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="4" width="4" height="16" rx="1"/><rect x="14" y="4" width="4" height="16" rx="1"/></svg>"#,
            Self::Play => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polygon points="6 3 20 12 6 21 6 3"/></svg>"#,
            Self::Plus => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#,
            Self::Pulse => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round"><path d="M1.5 8.5 L4.3 8.5 L6.2 3.4 L9.4 12.6 L11.4 7.2 L12.6 8.5 L14.5 8.5"/></svg>"#,
            Self::Refresh => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/></svg>"#,
            Self::Search => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#,
            Self::Settings => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/></svg>"#,
            Self::Shield => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/></svg>"#,
            Self::ShieldCheck => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/></svg>"#,
            Self::Sliders => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 21v-7"/><path d="M4 10V3"/><path d="M12 21v-9"/><path d="M12 8V3"/><path d="M20 21v-5"/><path d="M20 12V3"/><path d="M1 14h6"/><path d="M9 8h6"/><path d="M17 16h6"/></svg>"#,
            Self::Stop => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12" rx="2"/></svg>"#,
            Self::Sun => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2.5v2.2"/><path d="M12 19.3v2.2"/><path d="m5.28 5.28 1.56 1.56"/><path d="m17.16 17.16 1.56 1.56"/><path d="M2.5 12h2.2"/><path d="M19.3 12h2.2"/><path d="m5.28 18.72 1.56-1.56"/><path d="m17.16 6.84 1.56-1.56"/></svg>"#,
            Self::Terminal => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><polyline points="4 17 10 11 4 5"/><line x1="12" x2="20" y1="19" y2="19"/></svg>"#,
            Self::Trash => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#,
            Self::Users => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>"#,
            Self::WinClose => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"><path d="M2.5 2.5 9.5 9.5"/><path d="M9.5 2.5 2.5 9.5"/></svg>"#,
            Self::WinMax => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><rect x="2.3" y="2.3" width="7.4" height="7.4"/></svg>"#,
            Self::WinMin => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"><path d="M1.8 6.0 H10.2"/></svg>"#,
            Self::WinRestore => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.22" stroke-linecap="round" stroke-linejoin="round"><rect x="1.9" y="4.1" width="6.2" height="6.0"/><path d="M4.1 4.1 V1.9 H10.1 V8.1 H8.1"/></svg>"#,
            Self::X => br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.95" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#,
        }
    }
}

/// Extensible `AssetSource` serving all built-in `IconName` SVGs plus any app-specific embedded assets.
#[derive(Default)]
pub struct PerchAssets {
    extras: Vec<(&'static str, &'static [u8])>,
}

impl PerchAssets {
    pub const fn new() -> Self {
        Self { extras: Vec::new() }
    }

    /// Registers an app-specific embedded asset (e.g. `"icon.png"` or `"quaker-icon-stack.svg"`).
    /// App-registered paths take precedence over built-in icon paths if overridden.
    pub fn with_extra_asset(mut self, path: &'static str, bytes: &'static [u8]) -> Self {
        self.extras.push((path, bytes));
        self
    }

    /// Registers multiple app-specific embedded assets at once.
    pub fn with_extra_assets(
        mut self,
        assets: impl IntoIterator<Item = (&'static str, &'static [u8])>,
    ) -> Self {
        self.extras.extend(assets);
        self
    }
}

impl AssetSource for PerchAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        for &(extra_path, bytes) in &self.extras {
            if extra_path == path {
                return Ok(Some(Cow::Borrowed(bytes)));
            }
        }
        if let Some(icon) = IconName::from_path(path) {
            return Ok(Some(Cow::Borrowed(icon.svg_bytes())));
        }
        Ok(None)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let normalized = path.trim_matches('/');
        if normalized.is_empty() {
            return Ok(Vec::new());
        }
        let prefix = format!("{normalized}/");
        let mut results: Vec<SharedString> = Vec::new();
        for &(extra_path, _) in &self.extras {
            if let Some(rest) = extra_path.strip_prefix(&prefix)
                && !rest.is_empty()
                && !rest.contains('/')
            {
                let item = SharedString::from(rest);
                if !results.contains(&item) {
                    results.push(item);
                }
            }
        }
        if normalized == "icons" {
            for &icon in IconName::ALL {
                if let Some(rest) = icon.path().strip_prefix("icons/") {
                    let item = SharedString::from(rest);
                    if !results.contains(&item) {
                        results.push(item);
                    }
                }
            }
        }
        Ok(results)
    }
}

/// Renders a typed `IconName` scaled with `ui_length(size_px)`.
#[inline]
pub fn svg_icon(icon: IconName, size_px: f32, color: impl Into<Color>) -> Svg {
    svg_icon_path(icon.path(), size_px, color)
}

/// Renders an SVG by asset path scaled with `ui_length(size_px)`.
#[inline]
pub fn svg_icon_path(path: &'static str, size_px: f32, color: impl Into<Color>) -> Svg {
    svg()
        .path(path)
        .w(ui_length(size_px))
        .h(ui_length(size_px))
        .flex_none()
        .text_color(color.into().to_hsla())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_icons_load_valid_svg_markup_and_extra_assets_override() {
        let assets = PerchAssets::new()
            .with_extra_asset("logo.png", b"png-bytes")
            .with_extra_asset("icons/custom-brand.svg", b"<svg/>")
            .with_extra_asset("icons/check.svg", b"<svg id='override'/>");
        assert_eq!(
            assets.load("logo.png").unwrap().as_deref(),
            Some(b"png-bytes".as_slice())
        );
        assert_eq!(
            assets.load("icons/check.svg").unwrap().as_deref(),
            Some(b"<svg id='override'/>".as_slice())
        );
        let icon_list = assets.list("icons").unwrap();
        assert!(icon_list.contains(&SharedString::from("custom-brand.svg")));
        assert_eq!(
            icon_list
                .iter()
                .filter(|name| name.as_ref() == "check.svg")
                .count(),
            1
        );
        for &icon in IconName::ALL {
            assert_eq!(IconName::from_path(icon.path()), Some(icon));
            let loaded = assets
                .load(icon.path())
                .unwrap()
                .expect("built-in icon must exist");
            assert!(loaded.starts_with(b"<svg"));
        }
        assert_eq!(IconName::from_path("icons/nonexistent.svg"), None);
    }
}
