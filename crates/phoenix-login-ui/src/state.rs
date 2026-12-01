use gpui::{Entity, SharedString};
use gpui_component::input::{InputState, TextareaState};
use phoenix_backend::{
    backend::{AccountStatus, SuspendedHub, Violation},
    types::auth::{MfaMethod, MfaOptions, MfaSlide},
};

pub const BACKUP_WAIT: u8 = 10;

pub fn clamp_code(code: &str, max: usize) -> Option<String> {
    let mut units = 0;
    let mut out = String::new();
    for ch in code.chars() {
        units += ch.len_utf16();
        if units > max {
            return Some(out);
        }
        out.push(ch);
    }
    None
}

#[derive(Default)]
pub struct MfaFlow {
    pub methods: Vec<MfaMethod>,
    pub slide: MfaSlide,
    pub error: Option<SharedString>,
    pub submitting: bool,
    pub sms_phone: Option<SharedString>,
    pub sms_sending: bool,
    pub backup_wait: u8,
    pub pending_input: bool,
    pub generation: u64,
}

impl MfaFlow {
    pub fn new(opts: MfaOptions) -> Self {
        let methods = opts.methods();
        let slide = methods.first().map_or(MfaSlide::Select, |m| m.slide());
        Self { methods, slide, ..Default::default() }
    }

    pub fn can_choose(&self) -> bool {
        self.methods.len() > 1
    }

    pub fn enter(&mut self, slide: MfaSlide) {
        self.slide = slide;
        self.error = None;
        self.submitting = false;
        self.sms_phone = None;
        self.sms_sending = false;
        self.backup_wait = if slide == MfaSlide::Backup { BACKUP_WAIT } else { 0 };
        self.pending_input = slide.has_input();
        self.generation += 1;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum QrState {
    #[default]
    Idle,
    Connecting,
    Code {
        url: String,
        modules: Vec<bool>,
        size: usize,
    },
    Scanned { name: String, avatar: String },
    Unavailable(String),
}

pub struct LoginForm {
    pub email: Entity<InputState>,
    pub password: Entity<InputState>,
    pub token: Entity<InputState>,
    pub with_token: bool,
    pub mfa: Entity<InputState>,
    pub phone: Entity<InputState>,
    pub mfa_step: bool,
    pub error: Option<SharedString>,
    pub account: Option<AccountStatus>,
    pub busy: bool,
}

#[derive(Default)]
pub struct LoginUi {
    pub mfa: MfaFlow,
    pub phone: PhoneForm,
    pub suspended: SuspendedView,
    pub qr: QrState,
    pub qr_backoff_ms: u64,
    pub qr_retry_gen: u64,
    pub reveal_password: bool,
    pub adding: bool,
    pub clear_fields: bool,
}

pub const QR_BACKOFF_MIN_MS: u64 = 1500;
pub const QR_BACKOFF_MAX_MS: u64 = 30_000;

pub fn next_backoff(prev: u64) -> u64 {
    if prev == 0 { QR_BACKOFF_MIN_MS } else { (prev * 2).min(QR_BACKOFF_MAX_MS) }
}

pub const CODE_LEN: usize = 6;
pub const PAGE: usize = 3;
pub const HELP_LINK: &str = "https://support.discord.com/hc/articles/18210965981847";
pub const APPEALS_LINK: &str = "https://support.discord.com/hc/requests/new?ticket_form_id=360000029731";
pub const TOS_LINK: &str = "https://discord.com/terms";
pub const GUIDELINES_LINK: &str = "https://discord.com/guidelines";
pub const AGE_VERIFICATION_LINK: &str = "https://support.discord.com/hc/requests/new?ticket_form_id=360000029731";
pub const DSA_LINK: &str = "https://support.discord.com/hc/articles/17861767909527";
pub const SOMETHING_ELSE: u8 = 3;
pub const NOTE_MAX: usize = 1024;

#[derive(Default)]
pub struct PhoneForm {
    pub error: Option<SharedString>,
    pub submitting: bool,
    pub pending_focus: bool,
    pub generation: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum HubState {
    #[default]
    Loading,
    Failed,
    Expired,
    Ready(SuspendedHub),
}

#[derive(Default)]
pub struct SuspendedView {
    pub hub: HubState,
    pub open: [bool; 2],
    pub shown: [usize; 2],
    pub detail: Option<u64>,
    pub appeal: Option<Appeal>,
    pub generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppealStep {
    SpeedBump,
    Signal,
    Confirm,
    Sent,
}

impl AppealStep {
    pub fn next(self) -> Option<Self> {
        match self {
            Self::SpeedBump => Some(Self::Signal),
            Self::Signal => Some(Self::Confirm),
            Self::Confirm => Some(Self::Sent),
            Self::Sent => None,
        }
    }

    pub fn prev(self) -> Option<Self> {
        match self {
            Self::Signal => Some(Self::SpeedBump),
            Self::Confirm => Some(Self::Signal),
            Self::SpeedBump | Self::Sent => None,
        }
    }
}

pub const SIGNALS: [u8; 4] = [0, 1, 2, 3];

pub fn signal_label(signal: u8) -> SharedString {
    match signal {
        0 => phoenix_i18n::t!("login.appeal.signal_didnt_violate"),
        1 => phoenix_i18n::t!("login.appeal.signal_too_strict"),
        2 => phoenix_i18n::t!("login.appeal.signal_penalty"),
        _ => phoenix_i18n::t!("login.appeal.signal_else"),
    }
}

#[derive(Clone)]
pub struct Appeal {
    pub violation: u64,
    pub step: AppealStep,
    pub signal: Option<u8>,
    pub submitting: bool,
    pub error: Option<SharedString>,
    pub note: Option<Entity<TextareaState>>,
    pub editing_note: bool,
}

impl Appeal {
    pub fn note_text(&self, cx: &gpui::App) -> String {
        self.note.as_ref().map(|n| n.read(cx).value().chars().take(NOTE_MAX).collect()).unwrap_or_default()
    }
}

pub fn dsa_eligible(ui: &LoginUi) -> bool {
    matches!(&ui.suspended.hub, HubState::Ready(h) if h.dsa_eligible)
}

pub fn age_verify(ui: &LoginUi, v: &Violation) -> bool {
    v.coppa && matches!(&ui.suspended.hub, HubState::Ready(h) if h.age_verify)
}

pub fn underage_decided(ui: &LoginUi, v: &Violation) -> bool {
    v.coppa && matches!(&ui.suspended.hub, HubState::Ready(h) if h.underage_decided)
}

impl SuspendedView {
    pub fn shown(&self, list: usize, total: usize) -> usize {
        (PAGE + self.shown[list]).min(total)
    }

    pub fn next_page(&self, list: usize, total: usize) -> usize {
        total.saturating_sub(self.shown(list, total)).min(PAGE)
    }
}

pub fn violation(ui: &LoginUi, id: u64) -> Option<&Violation> {
    let HubState::Ready(hub) = &ui.suspended.hub else { return None };
    hub.violations.iter().find(|v| v.id == id)
}
