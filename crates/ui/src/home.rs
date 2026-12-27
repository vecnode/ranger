//! Home: the short version of what ranger sees.
//!
//! It is deliberately a summary, not a verdict. Every number is a fact the scan produced,
//! and a clean-looking screen still says what this account could not see.

use egui::{Align, Layout, RichText, Sense, vec2};
use vnr_core::Snapshot;
use vnr_core::age;

use crate::widgets::Tone;
use crate::{Action, AntivirusTab, Ui, View, fonts, icons, look, theme, widgets};

#[derive(Default)]
struct HomeChoice {
    antivirus: bool,
    admin_scan: bool,
    finding_filter: Option<String>,
}

impl Ui {
    /// The Home screen: what was checked, what needs a look and where to go next.
    pub(crate) fn home(&mut self, ui: &mut egui::Ui, world: &crate::World, actions: &mut Vec<Action>) {
        let Some(snapshot) = world.snapshot() else {
            home_empty(ui, world, actions);
            return;
        };
        let signatures = &snapshot.signatures;
        let total_findings = world.findings.len();
        let signature_count = signatures.matches.len();
        let attention = world
            .findings
            .iter()
            .filter(|finding| finding.severity == vnr_core::Severity::Attention)
            .count();
        let needs_look = attention.saturating_add(signature_count);
        let processes = world.processes().len();
        let counts = snapshot.counts();
        let clean_bytes = world
            .clean
            .as_ref()
            .map(|report| report.surfaces.iter().map(|surface| surface.bytes()).sum::<u64>());
        let rules =
            vnr_core::builtin_rules().len() + world.packs.active.as_ref().map_or(0, |pack| pack.rules);
        let public = snapshot
            .listeners
            .iter()
            .filter(|listener| listener.public)
            .count();
        let counts_line = format!(
            "{} · {}",
            plural(rules, "rule", "rules"),
            plural(signatures.loaded, "signature", "signatures")
        );
        let mut choice = HomeChoice::default();

        widgets::card(ui, |ui| {
            if ui.available_width() < 820.0 {
                home_status(ui, world, snapshot, needs_look, total_findings, &counts_line);
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(12.0);
                home_stats(ui, clean_bytes, needs_look, processes);
            } else {
                ui.columns(2, |columns| {
                    home_status(
                        &mut columns[0],
                        world,
                        snapshot,
                        needs_look,
                        total_findings,
                        &counts_line,
                    );
                    home_stats(&mut columns[1], clean_bytes, needs_look, processes);
                });
            }
        });
        ui.add_space(14.0);

        let wide = ui.available_width() >= 860.0;
        if wide {
            let available = ui.available_width();
            let gap = 14.0;
            let left = ((available - gap) * 0.63).floor();
            let right = available - gap - left;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(left, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_max_width(left);
                    needs_look_card(ui, world, snapshot, needs_look, total_findings, &mut choice);
                });
                ui.add_space(gap);
                ui.allocate_ui_with_layout(vec2(right, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_max_width(right);
                    coverage_card(ui, world, snapshot, counts, processes, public, &mut choice);
                });
            });
        } else {
            needs_look_card(ui, world, snapshot, needs_look, total_findings, &mut choice);
            ui.add_space(14.0);
            coverage_card(ui, world, snapshot, counts, processes, public, &mut choice);
        }

        if choice.admin_scan {
            self.confirm_elevate = true;
        }
        if choice.antivirus {
            self.view = View::Antivirus;
            self.antivirus_tab = AntivirusTab::Findings;
            if let Some(query) = choice.finding_filter {
                self.finding_query = query;
                self.finding_severity = None;
            }
        }
    }
}

/// The first frame of a new profile: no numbers, because nothing has been measured.
fn home_empty(ui: &mut egui::Ui, world: &crate::World, actions: &mut Vec<Action>) {
    ui.add_space(4.0);
    let title = if world.busy() {
        "Checking what ranger can see…"
    } else {
        "Nothing checked yet"
    };
    widgets::empty(
        ui,
        title,
        "Run the first check to see what is running, what starts on its own, what is listening, \
         and which local signatures match. Ranger reads first; it does not change or remove anything.",
    );
    if world.busy() {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(
                RichText::new("A check is already running.")
                    .size(theme::BODY_SMALL)
                    .color(look::muted(ui)),
            );
        });
    } else if widgets::primary_button(ui, "Run the first check").clicked() {
        actions.push(Action::Scan);
    }
    ui.add_space(12.0);
    ui.label(
        RichText::new("Ranger checks on demand. It is not watching in the background.")
            .size(theme::CAPTION)
            .color(look::muted(ui)),
    );
}

fn home_status(
    ui: &mut egui::Ui,
    world: &crate::World,
    snapshot: &Snapshot,
    needs_look: usize,
    total_findings: usize,
    signatures: &str,
) {
    let palette = look::palette(ui);
    let headline = match needs_look {
        1 => "One thing needs a look.".to_owned(),
        n if n > 0 => format!("{n} things need a look."),
        _ if total_findings > 0 => "No rule finding needs attention.".to_owned(),
        _ => "No findings in this check.".to_owned(),
    };
    // A quiet result should not shout. The figure size is for something that needs a look;
    // the two zero states are a statement, sized with the card titles instead.
    let headline_size = if needs_look == 0 {
        theme::FIGURE_SMALL
    } else {
        theme::FIGURE
    };
    ui.label(
        RichText::new(headline)
            .size(headline_size)
            .family(fonts::semibold())
            .color(palette.text),
    );
    ui.add_space(4.0);
    let when = if snapshot.taken_at_unix == 0 {
        "Scan complete".to_owned()
    } else {
        format!("Checked {}", age(world.now_unix, snapshot.taken_at_unix))
    };
    let scope = if world.elevated {
        "with administrator rights"
    } else {
        "without elevation"
    };
    ui.label(
        RichText::new(format!(
            "{when} {scope}. Took {}.",
            duration(snapshot.duration_ms)
        ))
        .size(theme::BODY_SMALL)
        .color(palette.text_2),
    );
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        icons::inline(ui, icons::Icon::Activity, 14.0, palette.text_3);
        ui.label(
            RichText::new(plural(snapshot.collectors.len(), "collector", "collectors"))
                .size(theme::CAPTION)
                .color(palette.text_3),
        );
        ui.add_space(8.0);
        icons::inline(ui, icons::Icon::Shield, 14.0, palette.text_3);
        ui.label(
            RichText::new(signatures)
                .size(theme::CAPTION)
                .color(palette.text_3),
        );
    });
}

fn home_stats(ui: &mut egui::Ui, clean_bytes: Option<u64>, needs_look: usize, processes: usize) {
    ui.columns(3, |columns| {
        let (value, label) = match clean_bytes {
            Some(bytes) => (vn_core::bytes::format_bytes(bytes), "available to review"),
            None => ("Not measured".to_owned(), "run a dry run"),
        };
        home_stat(&mut columns[0], &value, label);
        home_stat(
            &mut columns[1],
            &needs_look.to_string(),
            if needs_look == 1 {
                "needs attention"
            } else {
                "need attention"
            },
        );
        home_stat(&mut columns[2], &processes.to_string(), "processes right now");
    });
}

/// A measured figure and its label. It is a fact, not a link: the rail is the way around
/// the application, and these numbers no longer carry a second navigation under them.
fn home_stat(ui: &mut egui::Ui, value: &str, label: &str) {
    let palette = look::palette(ui);
    ui.label(
        RichText::new(value)
            .size(theme::FIGURE_SMALL)
            .family(fonts::semibold())
            .color(palette.text),
    );
    ui.label(RichText::new(label).size(theme::CAPTION).color(palette.text_3));
}

fn needs_look_card(
    ui: &mut egui::Ui,
    world: &crate::World,
    snapshot: &Snapshot,
    needs_look: usize,
    total_findings: usize,
    choice: &mut HomeChoice,
) {
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Needs a look")
                    .size(theme::PAGE_TITLE)
                    .family(fonts::semibold()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{needs_look} {}",
                        if needs_look == 1 { "item" } else { "items" }
                    ))
                    .size(theme::CAPTION)
                    .color(look::muted(ui)),
                );
            });
        });
        ui.add_space(4.0);
        ui.separator();

        let mut shown = 0usize;
        for hit in snapshot.signatures.matches.iter().take(2) {
            if shown > 0 {
                ui.add_space(4.0);
            }
            if home_work_row(
                ui,
                Tone::Danger,
                icons::Icon::Shield,
                "Signature match",
                &hit.path,
                "File matches a local signature",
                &format!(
                    "The file's hash is in the local signature database as {}. A match is a fact \
                     about the file, not a diagnosis of the computer.",
                    hit.name
                ),
                "Review",
            ) {
                choice.antivirus = true;
                choice.finding_filter = Some(hit.name.clone());
            }
            shown += 1;
            ui.add_space(4.0);
        }
        let room = 3usize.saturating_sub(shown);
        for finding in world
            .findings
            .iter()
            .filter(|finding| finding.severity == vnr_core::Severity::Attention)
            .take(room)
        {
            if shown > 0 {
                ui.add_space(4.0);
            }
            let tone = match finding.severity {
                vnr_core::Severity::Attention => Tone::Warn,
                vnr_core::Severity::Notice => Tone::Accent,
                vnr_core::Severity::Info => Tone::Slate,
            };
            let body = format!("Likely benign: {}", finding.benign);
            if home_work_row(
                ui,
                tone,
                icons::Icon::Activity,
                finding.severity.label(),
                &finding.subject_label,
                &finding.title,
                &body,
                "Review",
            ) {
                choice.antivirus = true;
                choice.finding_filter = Some(finding.title.clone());
            }
            shown += 1;
            ui.add_space(4.0);
        }

        let observations = total_findings.saturating_add(snapshot.signatures.matches.len());
        if needs_look == 0 {
            let body = if total_findings > 0 {
                format!(
                    "{total_findings} lower-priority {} still in Antivirus for you to read.",
                    if total_findings == 1 {
                        "observation is"
                    } else {
                        "observations are"
                    }
                )
            } else {
                "No rule fired and no local signature matched in this check. That is what \
                 ranger saw, not a verdict that the machine is clean."
                    .to_owned()
            };
            ui.label(RichText::new(body).size(theme::BODY_SMALL).color(look::muted(ui)));
        }
        if observations > shown {
            let label = format!("View all {observations} findings in Antivirus");
            if home_link(ui, &label).clicked() {
                choice.antivirus = true;
            }
        }
    });
}

fn home_work_row(
    ui: &mut egui::Ui,
    tone: Tone,
    icon: icons::Icon,
    badge: &str,
    subject: &str,
    title: &str,
    body: &str,
    action: &str,
) -> bool {
    let mut clicked = false;
    ui.horizontal_top(|ui| {
        tone_tile(ui, icon, tone);
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                widgets::badge(ui, badge, tone);
                ui.label(
                    RichText::new(subject)
                        .size(theme::CAPTION)
                        .monospace()
                        .color(look::muted(ui)),
                );
            });
            ui.add_space(2.0);
            ui.label(
                RichText::new(title)
                    .size(theme::BODY)
                    .family(fonts::semibold())
                    .color(look::palette(ui).text),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(body)
                    .size(theme::BODY_SMALL)
                    .color(look::palette(ui).text_2),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::button(ui, action).clicked() {
                clicked = true;
            }
        });
    });
    clicked
}

fn coverage_card(
    ui: &mut egui::Ui,
    world: &crate::World,
    snapshot: &Snapshot,
    counts: vnr_core::model::Counts,
    processes: usize,
    public: usize,
    choice: &mut HomeChoice,
) {
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("What was checked")
                    .size(theme::PAGE_TITLE)
                    .family(fonts::semibold()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(if world.elevated {
                        "Administrator view"
                    } else {
                        "Without elevation"
                    })
                    .size(theme::CAPTION)
                    .color(look::muted(ui)),
                );
            });
        });
        ui.add_space(4.0);
        ui.separator();

        coverage_row(
            ui,
            icons::Icon::Check,
            "Files and signatures",
            &format!(
                "{} loaded · {}",
                plural(snapshot.signatures.loaded, "signature", "signatures"),
                plural(snapshot.signatures.matches.len(), "match", "matches")
            ),
        );
        coverage_row(
            ui,
            icons::Icon::Check,
            "Processes and startup",
            &format!(
                "{} · {}",
                plural(processes, "process", "processes"),
                plural(counts.autoruns, "startup item", "startup items")
            ),
        );
        coverage_row(
            ui,
            icons::Icon::Check,
            "Network listeners",
            &format!(
                "{} sockets · {public} listening on more than loopback",
                counts.listeners
            ),
        );
        let baseline = match &world.baseline {
            Some(baseline) => format!(
                "{} since the baseline accepted {} ago",
                plural(world.changes.len(), "change", "changes"),
                age(world.now_unix, baseline.taken_at_unix)
            ),
            None => "No baseline accepted yet".to_owned(),
        };
        coverage_row(ui, icons::Icon::Check, "Changes", &baseline);

        if !world.elevated {
            coverage_row(
                ui,
                icons::Icon::Alert,
                "Not elevated",
                "Some services and other users' sockets are not visible without elevation.",
            );
        }
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        if !world.elevated && world.can_elevate {
            if home_link(ui, "Run an administrator scan").clicked() {
                choice.admin_scan = true;
            }
            ui.add_space(2.0);
        }
        ui.label(
            RichText::new(
                "No real-time shield. Ranger checks when you ask, not in the background. \
                 Without elevation it sees fewer services and other users' sockets.",
            )
            .size(theme::CAPTION)
            .color(look::muted(ui)),
        );
    });
}

fn coverage_row(ui: &mut egui::Ui, icon: icons::Icon, title: &str, body: &str) {
    ui.add_space(7.0);
    ui.horizontal_top(|ui| {
        icons::inline(ui, icon, 15.0, look::muted(ui));
        ui.add_space(3.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(title)
                    .size(theme::BODY_SMALL)
                    .family(fonts::semibold())
                    .color(look::palette(ui).text),
            );
            ui.label(RichText::new(body).size(theme::CAPTION).color(look::muted(ui)));
        });
    });
}

fn tone_tile(ui: &mut egui::Ui, icon: icons::Icon, tone: Tone) {
    let palette = look::palette(ui);
    let (foreground, background, border) = widgets::colours(tone, &palette);
    let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(4), background);
    ui.painter().rect_stroke(
        rect,
        egui::CornerRadius::same(4),
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    icons::draw(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(17.0)),
        foreground,
        icon,
    );
}

fn home_link(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(format!("{text} →"))
                .size(theme::BODY_SMALL)
                .color(look::accent(ui)),
        )
        .frame(false)
        .min_size(vec2(0.0, 24.0)),
    )
}

fn duration(milliseconds: u64) -> String {
    if milliseconds < 1000 {
        format!("{milliseconds} ms")
    } else {
        #[allow(clippy::cast_precision_loss)]
        let seconds = milliseconds as f64 / 1000.0;
        format!("{seconds:.1} s")
    }
}

/// A count and its noun, without the "(s)" a template would leave.
fn plural(value: usize, one: &str, many: &str) -> String {
    format!("{value} {}", if value == 1 { one } else { many })
}
