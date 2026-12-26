//! 任务栏通知和短提示与常驻组件共用同一个裁剪区域、基线和左右锚点。
use super::*;
use crate::extras::AlertSource;

const TITLE: f32 = 12.5;
const BODY: f32 = 12.0;
const GAP: f32 = 8.0;

#[derive(Clone, Copy, PartialEq)]
enum Action { View, Confirm, Copy, Join, Image, Dismiss }

#[derive(Clone)]
struct Line {
    alert: Option<Alert>,
    title: String,
    detail: String,
    actions: Vec<(Action, &'static str)>,
    width: f32,
}

impl Line {
    fn same_event(&self, next: &Self) -> bool {
        match (&self.alert, &next.alert) {
            // 音量连按只更新读数，不重新播放进入动画。
            (Some(a), Some(b)) => a.source == b.source && a.title == b.title
                && (a.is_hud() || a.at == b.at),
            (None, None) => self.title == next.title,
            _ => false,
        }
    }

    fn volume(&self) -> bool {
        self.alert.as_ref().is_some_and(|a| a.is_hud() && a.title == "系统音量")
    }

    fn measure(&self, c: &Card) -> f32 {
        if self.volume() { return 228.0; }
        // 包含图标后的起点、右边距和字体像素取整余量。
        let mut w = if self.alert.is_some() { 36.0 + 9.0 + 2.0 } else { 24.0 };
        w += c.text_w(&self.title, TITLE, W::Semibold);
        if !self.detail.is_empty() { w += GAP + c.text_w(&self.detail, BODY, W::Regular); }
        for &(action, label) in &self.actions { w += button_width(c, action, label) + GAP; }
        w.ceil().clamp(72.0, 414.0)
    }
}

fn button_width(c: &Card, action: Action, label: &str) -> f32 {
    if action == Action::Dismiss { 20.0 } else { c.text_w(label, 11.0, W::Semibold).ceil() + 16.0 }
}

#[derive(Default)]
pub(super) struct Transition {
    line: Option<Line>,
    progress: f32,
    leaving: bool,
    switching: bool,
}

impl Transition {
    pub(super) fn visible(&self) -> bool { self.line.is_some() }
    pub(super) fn moving(&self) -> bool { self.visible() && (self.progress < 1.0 || self.leaving) }
    pub(super) fn resident_alpha(&self) -> f32 {
        if self.switching { 0.0 } else { 1.0 - smoothstep(0.0, 0.64, self.progress) }
    }
    pub(super) fn width(&self) -> f32 {
        // 退场初段仍保留文字所需的空间，随后才让宽度弹簧复位。
        if self.leaving && !self.switching && self.progress < 0.65 { return 0.0; }
        self.line.as_ref().map_or(0.0, |line| line.width)
    }

    fn step(&mut self, next: Option<Line>, dt: f32, animate: bool) {
        if !animate {
            self.progress = if next.is_some() { 1.0 } else { 0.0 };
            self.line = next;
            self.leaving = false;
            self.switching = false;
            return;
        }
        let replacing = self.line.as_ref().zip(next.as_ref()).is_some_and(|(a,b)| !a.same_event(b));
        self.leaving = next.is_none() || replacing;
        if self.leaving {
            self.switching = replacing;
            self.progress = (self.progress - dt / if replacing { 0.14 } else { 0.26 }).max(0.0);
            if self.progress <= 0.0 || replacing && self.progress <= 0.18 {
                self.line = next;
                self.leaving = false;
                self.progress = if replacing { 0.18 } else { 0.0 };
            }
        } else {
            self.line = next;
            self.progress = (self.progress + dt / 0.27).min(1.0);
            if self.progress >= 0.64 { self.switching = false; }
        }
    }
}

impl App {
    pub(super) fn taskbar_fill(&self) -> Option<Color32> {
        self.taskbar_lane?;
        let slot = self.taskbar_slot?;
        let [r,g,b] = slot.background.unwrap_or(if slot.light { [242,243,245] } else { [35,35,37] });
        let color = Color32::from_rgb(r,g,b);
        if !self.settings.taskbar_pill { return Some(color); }
        let amount = smoothstep(0.0, 0.80, self.taskbar_lift.pos);
        (amount > 0.001).then(|| paint::mix(self.glass_fill(), color, amount))
    }

    fn taskbar_line(&self, c: &Card) -> Option<Line> {
        let mut line = if let Some(a) = &self.notice {
            let mut title = a.display_title().to_owned();
            let mut detail = a.display_body().into_owned();
            let mut actions = Vec::new();
            let view = (Action::View, crate::tr!("查看", "View"));
            let dismiss = (Action::Dismiss, crate::tr!("关闭", "Dismiss"));
            match &a.source {
                AlertSource::MailCode(account, uid) => {
                    let item = self.mail.alert_code_item(account, *uid, self.t, self.settings.mail_code_hide_seconds)?;
                    title = item.code.clone()?;
                    detail = item.from.clone();
                    actions.push((Action::Copy, crate::tr!("复制", "Copy")));
                }
                #[cfg(windows)]
                AlertSource::Plugin { source, id } => {
                    detail = self.taskbar_plugin_caption(source,id)?.to_owned();
                    actions.extend([view, dismiss]);
                }
                _ if a.messenger().is_some() => actions.extend([view, dismiss]),
                AlertSource::External(_) => actions.push(dismiss),
                _ if a.is_hud() => {
                    if a.title == "键盘输入语言" { title = crate::tr!("输入语言","Input Language").into(); }
                    if a.title == "蓝牙设备" { title.clear(); }
                }
                _ if a.meeting.is_some() => {
                    if let Some((meeting,_)) = &a.meeting {
                        title = chrono::DateTime::from_timestamp(meeting.start,0)
                            .map(|time| time.with_timezone(&chrono::Local).format("%H:%M").to_string()).unwrap_or(title);
                        detail = meeting.title.clone();
                        if meeting.join.as_deref().and_then(crate::meeting_link::service).is_some() {
                            actions.push((Action::Join, crate::tr!("加入", "Join")));
                        }
                    }
                    actions.extend([view, dismiss]);
                }
                _ if a.health().is_some() => {
                    let label = if a.health() == Some(HealthReminder::Water) {
                        crate::tr!("喝一口","Log Drink")
                    } else { crate::tr!("起身了","Stood Up") };
                    actions.extend([(Action::Confirm,label),dismiss]);
                }
                _ => {
                    actions.push(if a.page == FOCUS_PAGE { (Action::View,crate::tr!("开始", "Start")) }
                        else if a.title == "电量偏低" { (Action::View,crate::tr!("知道了","Got it")) } else { view });
                    if self.notice_image(a).is_some() { actions.push((Action::Image,crate::tr!("原图","Image"))); }
                }
            }
            Line { alert: Some(a.clone()), title, detail, actions, width: 0.0 }
        } else {
            let (message,_) = self.toast.as_ref()?;
            Line { alert: None, title: message.clone(), detail: String::new(), actions: Vec::new(), width: 0.0 }
        };
        line.title = line.title.split_whitespace().collect::<Vec<_>>().join(" ");
        line.detail = line.detail.split_whitespace().collect::<Vec<_>>().join(" ");
        line.width = line.measure(c);
        Some(line)
    }

    pub(super) fn update_taskbar_notice(&mut self, ui: &egui::Ui, win: Rect, dt: f32, hidden: bool) {
        if self.taskbar_lane.is_none() || self.open || hidden {
            self.taskbar_notice = Transition::default();
            return;
        }
        let next = self.taskbar_line(&Card::new(ui, win.min, win));
        let animate = ui.style().animation_time > 0.0 && bar::animations_enabled();
        // 失效的验证码或关闭的预览不能留在退场缓存中。
        let expired = self.taskbar_notice.line.as_ref().is_some_and(|line| line.alert.as_ref().is_some_and(|a| {
            matches!(a.source, AlertSource::MailCode(..)) && next.is_none()
                || matches!(a.source, AlertSource::External(_)) && !self.settings.notification_preview
                    && line.detail != crate::tr!("收到新通知 · 内容已隐藏", "New notification · Preview hidden")
        }));
        self.taskbar_notice.step(next, dt.min(0.05), animate && !expired);
    }

    pub(super) fn draw_taskbar_notice(&mut self, base: &Card, panel: Rect, cmds: &mut Vec<Cmd>) -> bool {
        let state = &self.taskbar_notice;
        let Some(line) = state.line.as_ref() else { return false; };
        let opacity = smoothstep(0.18, 0.90, state.progress);
        if opacity < 0.002 { return false; }
        let live = !state.leaving && opacity >= 0.90 && line.alert.is_some();
        let dy = (1.0-opacity) * 4.0;
        let c = base.shifted(0.0, panel.height()*0.5 - 15.0 + dy).faded(opacity);
        let c = if live {c} else {c.ghost()};
        // 按目标宽度排一次版，扩展过程由岛体裁剪，避免文字逐帧重排。
        let width = line.width.min(self.resident_limit());
        let c = c.shifted((panel.width()-width)*0.5,0.0).clipped(0.0,0.0,width,30.0);
        let Some(a) = line.alert.as_ref() else {
            c.centered_text(width*0.5,15.0,&c.fit(&line.title,TITLE,W::Semibold,(width-18.0).max(1.0)),
                TITLE,W::Semibold,theme::WHITE,H::Center);
            return false;
        };
        if line.volume() && width >= 120.0 {
            let c = c.shifted(0.0,-4.0);
            if self.volume_ui.is_some_and(|(_,muted)| muted) {
                c.poly(&[(17.,16.),(21.,16.),(26.,12.),(26.,26.),(21.,22.),(17.,22.)],theme::WHITE);
                c.seg((29.,16.),(34.,22.),1.4,theme::WHITE);
                c.seg((34.,16.),(29.,22.),1.4,theme::WHITE);
            } else { crate::extras::notice_badge(&c,26.0,19.0,a); }
            self.volume_track(&c,width,width-100.0);
            return live;
        }
        let left = if width >= 68.0 {
            if let Some(client) = a.messenger() {
                crate::extras::messenger_icon(&c.scaled(19.,15.,0.88),19.,15.,client);
            } else { crate::extras::notice_badge(&c,19.,15.,a); }
            36.0
        } else { 5.0 };
        let mut right = width - if width >= 100.0 { 9.0 } else { 5.0 };
        let mut clicked = None;
        let mut shown = Vec::new();
        for &(action,label) in &line.actions {
            let w = button_width(&c,action,label);
            if right - left - w - GAP < 44.0 { break; }
            right -= w + GAP;
            shown.push((action,label,w));
        }
        let confirm_visible = shown.iter().any(|(action,_,_)| *action == Action::Confirm);
        let mut x = right + GAP;
        for (action,label,w) in shown {
            let response = c.hit(x,3.0,w,24.0,("taskbar-notice",action as u8));
            let (hover,press) = c.hover_t(&response);
            c.fill(x,5.,w,20.,10.,Color32::from_white_alpha((22.0+hover*19.0+press*12.0) as u8));
            let mid = x+w*0.5;
            if action == Action::Dismiss {
                c.seg((mid-3.,12.),(mid+3.,18.),1.3,theme::WHITE);
                c.seg((mid-3.,18.),(mid+3.,12.),1.3,theme::WHITE);
            } else { c.centered_text(mid,15.0,label,11.0,W::Semibold,theme::WHITE,H::Center); }
            if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { clicked = Some(action); }
            x += w + GAP;
        }
        let room = (right-left).max(1.0);
        let show_detail = !line.detail.is_empty() && (room >= 74.0 || line.title.is_empty() || a.is_hud());
        let title_limit = if !show_detail {
            room
        } else if c.text_w(&line.title,TITLE,W::Semibold) + GAP + c.text_w(&line.detail,BODY,W::Regular) <= room {
            room
        } else if room < 74.0 {
            0.0
        } else {
            (room-38.0).min(room*0.54)
        };
        let mut text_x = left;
        if !line.title.is_empty() && title_limit > 0.0 {
            let text = c.fit(&line.title,TITLE,W::Semibold,title_limit);
            let ink = if matches!(a.source,AlertSource::MailCode(..)) {theme::GREEN} else {theme::WHITE};
            c.centered_text(left,15.0,&text,TITLE,W::Semibold,ink,H::Left);
            text_x += c.text_w(&text,TITLE,W::Semibold) + GAP;
        }
        if show_detail && right-text_x >= 12.0 {
            let text = c.fit(&line.detail,BODY,W::Regular,right-text_x);
            let ink = if text_x == left { theme::WHITE } else { Color32::from_gray(193) };
            c.centered_text(text_x,15.0,&text,BODY,W::Regular,ink,H::Left);
        }
        if live && !line.actions.is_empty() {
            let hit = c.hit(0.,0.,right,30.,"taskbar-notice-body").on_hover_cursor(egui::CursorIcon::PointingHand);
            if hit.clicked() {
                clicked = Some(if a.health().is_some() {
                    if confirm_visible { Action::Dismiss } else { Action::Confirm }
                } else {Action::View});
            }
            if hit.secondary_clicked() { clicked = Some(Action::Dismiss); }
        }
        if let Some(action) = clicked.filter(|_|live) {
            self.taskbar_action(&a.clone(),action,cmds);
        }
        live
    }

    fn taskbar_action(&mut self, a:&Alert, action:Action, cmds:&mut Vec<Cmd>) {
        self.touch_consume_notice_click();
        if action == Action::Dismiss {
            if let Some(kind) = a.health() { self.confirm_health_reminder(kind); }
            if a.messenger().is_some_and(|m|m.adapter().dismiss_unread) {
                if let Some(unread) = a.unread { self.discard_unread(unread); }
            }
            self.notification_bell_until = 0.0;
            self.notice = None;
        } else if let Some(source) = a.messenger() {
            cmds.push(Cmd::ViewMessenger(a.unread.unwrap_or_else(||self.latest_unread(source))));
        } else if let AlertSource::MailCode(account,uid) = &a.source {
            if let Some(item) = self.mail.alert_code_item(account,*uid,self.t,self.settings.mail_code_hide_seconds) {
                if let Some(code) = item.code.clone() { cmds.push(Cmd::CopyCode(code)); }
            }
            self.notice = None;
        } else if let Some((meeting,_)) = &a.meeting {
            self.notice = None;
            if let Some(link) = meeting.join.as_ref().filter(|link|action==Action::Join && crate::meeting_link::service(link).is_some()) {
                self.pending.push(Cmd::OpenUrl(link.clone()));
            } else { self.open_calendar(Some(meeting.clone())); }
        } else if let Some(kind) = a.health() {
            self.notice = None;
            match kind { HealthReminder::Water => self.drink_water(), HealthReminder::Sit => self.stood_up() }
        } else if action == Action::Image {
            if let Some(path) = self.notice_image(a) { cmds.push(Cmd::Reveal(path)); }
            self.notice = None;
        } else if a.source == AlertSource::Internal {
            self.activate_internal_notice(a);
        } else {
            #[cfg(windows)]
            if let AlertSource::Plugin { source, id } = &a.source {
                self.open_plugin_notice(source,id,cmds);
                return;
            }
            self.notice = None;
        }
    }
}
