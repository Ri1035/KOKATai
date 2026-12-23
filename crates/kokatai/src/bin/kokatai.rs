#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! KOKATai 轻量桌面界面：只读展示本地 SQLite 中的今日与近 7 天用时。

use chrono::NaiveDate;
use eframe::egui;
use egui::{
    Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Layout, Margin, RichText,
    Stroke, TextStyle, Ui,
};
use kokatai::query::{
    format_duration, format_duration_short, short_date, truncate_label, weekday_label, Overview,
};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

const ACCENT: Color32 = Color32::from_rgb(54, 116, 211);
const ACCENT_SOFT: Color32 = Color32::from_rgb(231, 240, 253);
const ACCENT_LIGHT: Color32 = Color32::from_rgb(156, 187, 236);
const TEXT: Color32 = Color32::from_rgb(31, 41, 55);
const MUTED: Color32 = Color32::from_rgb(107, 114, 128);
const BORDER: Color32 = Color32::from_rgb(226, 231, 238);
const BG: Color32 = Color32::from_rgb(246, 247, 249);
const OK: Color32 = Color32::from_rgb(22, 130, 93);
const WARN: Color32 = Color32::from_rgb(154, 82, 10);

type RefreshResult = Result<(Overview, bool), String>;

fn main() -> eframe::Result {
    let root = kokatai::data_root(std::env::args().skip(1));
    kokatai::logging::init(&root, "kokatai");
    log::info!("KOKATai {} 界面启动，数据目录：{}", kokatai::version(), root.display());

    let [window_w, window_h] = initial_window_size();
    let options = eframe::NativeOptions {
        centered: true,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([window_w, window_h])
            .with_min_inner_size([780.0, 500.0])
            .with_title("KOKATai"),
        ..Default::default()
    };

    eframe::run_native(
        "KOKATai",
        options,
        Box::new(move |cc| {
            install_look(&cc.egui_ctx);
            Ok(Box::new(KokataiApp::new(root)))
        }),
    )
}

#[cfg(windows)]
fn initial_window_size() -> [f32; 2] {
    use windows::Win32::UI::HiDpi::GetDpiForSystem;
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    // 按系统缩放换算成逻辑像素，给标题栏留空间；避免高 DPI 下窗口越出屏幕。
    unsafe {
        let dpi = GetDpiForSystem();
        let scale = if dpi >= 96 { dpi as f32 / 96.0 } else { 1.0 };
        let screen_w = GetSystemMetrics(SM_CXSCREEN) as f32 / scale;
        let screen_h = GetSystemMetrics(SM_CYSCREEN) as f32 / scale;
        let width = (screen_w - 64.0).clamp(800.0, 1040.0);
        let height = (screen_h - 80.0).clamp(500.0, 720.0);
        [width, height]
    }
}

#[cfg(not(windows))]
fn initial_window_size() -> [f32; 2] {
    [960.0, 640.0]
}

fn install_look(ctx: &egui::Context) {
    // 优先使用 Windows 自带的中文字体；缺失时保留 egui 默认字体。
    for path in ["C:\\Windows\\Fonts\\Deng.ttf", "C:\\Windows\\Fonts\\simhei.ttf"] {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts.font_data.insert("cjk".to_owned(), std::sync::Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "cjk".to_owned());
            fonts.families.entry(FontFamily::Monospace).or_default().push("cjk".to_owned());
            ctx.set_fonts(fonts);
            break;
        }
    }

    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BG;
    visuals.window_fill = Color32::WHITE;
    visuals.extreme_bg_color = Color32::from_rgb(238, 241, 245);
    visuals.selection.bg_fill = ACCENT;
    visuals.widgets.inactive.bg_fill = Color32::WHITE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.hovered.bg_fill = ACCENT_SOFT;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_LIGHT);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(TextStyle::Body, FontId::proportional(15.0));
    style.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
    style.text_styles.insert(TextStyle::Heading, FontId::proportional(23.0));
    style.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    ctx.set_style(style);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Apps,
    Sites,
    Days,
}

struct KokataiApp {
    root: PathBuf,
    db_path: PathBuf,
    tab: Tab,
    overview: Option<Overview>,
    error: Option<String>,
    online: bool,
    loading: bool,
    last_request: Instant,
    tx: Sender<RefreshResult>,
    rx: Receiver<RefreshResult>,
    daemon_msg: Option<String>,
}

impl KokataiApp {
    fn new(root: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();
        let db_path = kokatai::paths::data_db(&root);
        let mut app = Self {
            root,
            db_path,
            tab: Tab::Apps,
            overview: None,
            error: None,
            online: false,
            loading: false,
            last_request: Instant::now() - Duration::from_secs(5),
            tx,
            rx,
            daemon_msg: None,
        };

        app.online = daemon_online();
        if !app.online {
            app.spawn_daemon();
        } else {
            app.daemon_msg = Some("后台服务已在运行".to_owned());
        }
        app.request_refresh();
        app
    }

    fn request_refresh(&mut self) {
        if self.loading {
            return;
        }
        self.loading = true;
        self.last_request = Instant::now();
        let tx = self.tx.clone();
        let db_path = self.db_path.clone();
        std::thread::spawn(move || {
            let online = daemon_online();
            let result = kokatai::query::load_overview(&db_path)
                .map(|overview| (overview, online))
                .map_err(|err| format!("{err:#}"));
            let _ = tx.send(result);
        });
    }

    fn spawn_daemon(&mut self) {
        let Some(daemon_path) = daemon_path() else {
            self.daemon_msg = Some("同目录下未找到 kokataid.exe".to_owned());
            return;
        };
        let mut command = std::process::Command::new(&daemon_path);
        command.arg("--data").arg(&self.root);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        match command.spawn() {
            Ok(_) => {
                self.daemon_msg = Some("已启动后台服务".to_owned());
                self.last_request = Instant::now() - Duration::from_secs(5);
                log::info!("已启动后台服务：{}", daemon_path.display());
            }
            Err(err) => {
                self.daemon_msg = Some(format!("启动后台服务失败：{err}"));
                log::error!("启动后台服务失败：{err}");
            }
        }
    }

    fn handle_results(&mut self) {
        while let Ok(result) = self.rx.try_recv() {
            self.loading = false;
            match result {
                Ok((overview, online)) => {
                    self.overview = Some(overview);
                    self.online = online;
                    self.error = None;
                }
                Err(err) => {
                    self.online = daemon_online();
                    self.error = Some(err);
                }
            }
        }
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        let mut refresh = false;
        let mut start_daemon = false;
        let online = self.online;
        let root = self.root.display().to_string();
        let daemon_msg = self.daemon_msg.clone();

        egui::TopBottomPanel::top("header")
            .frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(Margin::symmetric(24, 14)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("KOKATai").size(24.0).strong().color(TEXT));
                    ui.label(RichText::new(kokatai::version()).size(13.0).color(MUTED));
                    ui.label(RichText::new("本机应用与网站用时").size(13.0).color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("刷新").clicked() {
                            refresh = true;
                        }
                        if !online && ui.button("启动后台服务").clicked() {
                            start_daemon = true;
                        }
                        let (label, color) = if online { ("后台运行中", OK) } else { ("后台未运行", WARN) };
                        ui.label(RichText::new(label).size(13.0).color(color));
                    });
                });
                ui.add_space(2.0);
                let mut footer = format!("数据目录：{root}");
                if let Some(msg) = daemon_msg {
                    footer.push_str(&format!("  ·  {msg}"));
                }
                ui.label(RichText::new(footer).size(12.0).color(MUTED));
            });

        if refresh {
            self.last_request = Instant::now() - Duration::from_secs(5);
        }
        if start_daemon {
            self.spawn_daemon();
        }
    }

    fn center(&mut self, ctx: &egui::Context) {
        let overview = self.overview.as_ref();
        let error = self.error.as_ref();
        let mut tab = self.tab;

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(24, 18)))
            .show(ctx, |ui| {
                if let Some(err) = error {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(255, 248, 235))
                        .corner_radius(CornerRadius::same(8))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(242, 205, 150)))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.label(RichText::new("读取本地数据时遇到问题").strong().color(WARN));
                            ui.label(RichText::new(err).color(WARN));
                            ui.label(RichText::new("稍后会自动重试；若持续出现，请查看 logs 目录下今天的日志。").size(12.0).color(MUTED));
                        });
                    ui.add_space(12.0);
                }

                let Some(data) = overview else {
                    ui.vertical_centered(|ui| {
                        ui.add_space(120.0);
                        ui.spinner();
                        ui.add_space(8.0);
                        ui.label(RichText::new("正在读取本地数据…").color(MUTED));
                    });
                    return;
                };

                let date = NaiveDate::parse_from_str(&data.date, "%Y-%m-%d").ok();
                let day_title = match date {
                    Some(d) => format!("{} {}", d.format("%Y-%m-%d"), weekday_label(d)),
                    None => data.date.clone(),
                };

                let gap = 12.0;
                let card_width = (ui.available_width() - gap * 3.0) / 4.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    stat_card(ui, card_width, "今日应用用时", &format_duration(data.total_seconds), &day_title);
                    stat_card(ui, card_width, "今日网站用时", &format_duration(data.site_total_seconds), "来自浏览器扩展");
                    stat_card(ui, card_width, "活跃应用", &format!("{}", data.app_count), "今日有记录");
                    stat_card(ui, card_width, "活跃网站", &format!("{}", data.site_count), &format!("更新于 {}", time_part(&data.generated_at)));
                });
                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    if tab_button(ui, "应用排行", tab == Tab::Apps) {
                        tab = Tab::Apps;
                    }
                    if tab_button(ui, "网站排行", tab == Tab::Sites) {
                        tab = Tab::Sites;
                    }
                    if tab_button(ui, "近 7 天", tab == Tab::Days) {
                        tab = Tab::Days;
                    }
                });
                ui.add_space(8.0);

                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::same(18))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        match tab {
                            Tab::Apps => {
                                ui.label(RichText::new("今日应用排行").size(16.0).strong().color(TEXT));
                                ui.add_space(8.0);
                                if data.apps.is_empty() {
                                    empty_state(ui, "今天还没有应用记录", "后台服务会持续采集前台窗口用时；稍等片刻再刷新。");
                                } else {
                                    let max = data.apps.iter().map(|row| row.seconds).max().unwrap_or(1).max(1) as f32;
                                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                                        for (index, row) in data.apps.iter().enumerate() {
                                            usage_row(ui, index + 1, &row.name, row.seconds, max);
                                        }
                                    });
                                }
                            }
                            Tab::Sites => {
                                ui.label(RichText::new("今日网站排行").size(16.0).strong().color(TEXT));
                                ui.add_space(8.0);
                                if data.sites.is_empty() {
                                    empty_state(ui, "今天还没有网站记录", "在 Chrome 或 Edge 中加载 extension/chrome 扩展后，这里会显示网站用时。");
                                } else {
                                    let max = data.sites.iter().map(|row| row.seconds).max().unwrap_or(1).max(1) as f32;
                                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                                        for (index, row) in data.sites.iter().enumerate() {
                                            usage_row(ui, index + 1, &row.name, row.seconds, max);
                                        }
                                    });
                                }
                            }
                            Tab::Days => {
                                let week_total: i64 = data.days.iter().map(|day| day.seconds).sum();
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("近 7 天应用用时").size(16.0).strong().color(TEXT));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(RichText::new(format!("合计 {}  ·  日均 {}", format_duration(week_total), format_duration(week_total / data.days.len().max(1) as i64))).size(13.0).color(MUTED));
                                    });
                                });
                                ui.add_space(10.0);
                                seven_day_chart(ui, &data.days);
                            }
                        }
                    });
            });

        self.tab = tab;
    }
}

impl eframe::App for KokataiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_results();
        if self.last_request.elapsed() >= Duration::from_secs(2) {
            self.request_refresh();
        }
        self.top_bar(ctx);
        self.center(ctx);
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

fn daemon_online() -> bool {
    let addr: SocketAddr = SocketAddr::from(([127, 0, 0, 1], 8908));
    TcpStream::connect_timeout(&addr, Duration::from_millis(150)).is_ok()
}

fn daemon_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let candidate = exe.parent()?.join("kokataid.exe");
    candidate.is_file().then_some(candidate)
}

fn time_part(timestamp: &str) -> &str {
    timestamp.get(11..19).unwrap_or(timestamp)
}

fn stat_card(ui: &mut Ui, outer_width: f32, title: &str, value: &str, subtitle: &str) {
    egui::Frame::new()
        .fill(Color32::WHITE)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width((outer_width - 32.0).max(80.0));
            ui.set_min_height(76.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(title).size(13.0).color(MUTED));
                ui.add_space(2.0);
                ui.label(RichText::new(value).size(23.0).strong().color(TEXT));
                ui.add_space(2.0);
                ui.add(egui::Label::new(RichText::new(truncate_label(subtitle, 22)).size(12.0).color(MUTED)).truncate());
            });
        });
}

fn tab_button(ui: &mut Ui, label: &str, selected: bool) -> bool {
    let text = RichText::new(label).size(14.0).color(if selected { ACCENT } else { TEXT });
    let button = egui::Button::new(text)
        .fill(if selected { ACCENT_SOFT } else { Color32::WHITE })
        .stroke(Stroke::new(1.0_f32, if selected { ACCENT_LIGHT } else { BORDER }))
        .corner_radius(CornerRadius::same(8));
    ui.add(button).clicked()
}

fn usage_row(ui: &mut Ui, rank: usize, name: &str, seconds: i64, max_seconds: f32) {
    ui.horizontal(|ui| {
        let rank_color = if rank <= 3 { ACCENT } else { MUTED };
        ui.add_sized([28.0, 20.0], egui::Label::new(RichText::new(format!("{rank:02}")).color(rank_color).strong()));
        ui.add_sized([250.0, 20.0], egui::Label::new(RichText::new(truncate_label(name, 26)).color(TEXT)));
        ui.add(
            egui::ProgressBar::new((seconds as f32 / max_seconds).clamp(0.0, 1.0))
                .desired_width(260.0)
                .fill(ACCENT_LIGHT),
        );
        ui.allocate_ui_with_layout(
            egui::vec2(84.0, 20.0),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.label(RichText::new(format_duration(seconds)).strong().color(TEXT));
            },
        );
    });
    ui.add_space(3.0);
}

fn empty_state(ui: &mut Ui, title: &str, detail: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(56.0);
        ui.label(RichText::new(title).size(18.0).strong().color(TEXT));
        ui.add_space(6.0);
        ui.label(RichText::new(detail).size(13.0).color(MUTED));
        ui.add_space(56.0);
    });
}

fn seven_day_chart(ui: &mut Ui, days: &[kokatai::query::DayUsage]) {
    if days.is_empty() {
        empty_state(ui, "暂无趋势数据", "有应用记录后这里会显示每天的总用时。");
        return;
    }
    let max = days.iter().map(|day| day.seconds).max().unwrap_or(0).max(1) as f32;
    let chart_height = 230.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), chart_height + 38.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let baseline_y = rect.bottom() - 24.0;
    let top_y = rect.top() + 18.0;
    let left = rect.left() + 8.0;
    let right = rect.right() - 8.0;
    let slot = (right - left) / days.len() as f32;
    let bar_width = (slot - 18.0).clamp(12.0, 54.0);

    for (index, day) in days.iter().enumerate() {
        let center_x = left + slot * (index as f32 + 0.5);
        let height = (day.seconds as f32 / max) * (baseline_y - top_y);
        let bar_rect = egui::Rect::from_min_max(
            egui::pos2(center_x - bar_width / 2.0, baseline_y - height),
            egui::pos2(center_x + bar_width / 2.0, baseline_y),
        );
        let color = if index + 1 == days.len() { ACCENT } else { ACCENT_LIGHT };
        painter.rect_filled(bar_rect, CornerRadius::same(4), color);
        painter.text(
            egui::pos2(center_x, baseline_y - height - 4.0),
            Align2::CENTER_BOTTOM,
            format_duration_short(day.seconds),
            FontId::proportional(12.0),
            if day.seconds > 0 { TEXT } else { MUTED },
        );
        painter.text(
            egui::pos2(center_x, baseline_y + 8.0),
            Align2::CENTER_TOP,
            short_date(&day.date),
            FontId::proportional(12.0),
            MUTED,
        );
    }

    let baseline = egui::Rect::from_min_max(egui::pos2(left, baseline_y), egui::pos2(right, baseline_y + 1.0));
    painter.rect_filled(baseline, CornerRadius::same(0), BORDER);
    painter.text(
        egui::pos2(left, top_y - 6.0),
        Align2::LEFT_TOP,
        "单位：应用用时（小时/分钟/秒）",
        FontId::proportional(11.0),
        MUTED,
    );
}
