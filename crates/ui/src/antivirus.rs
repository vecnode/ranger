//! Antivirus: the on-demand check and the local definitions behind it.
//!
//! The word is a job label, not a protection promise. The page says what was checked, what
//! matched, what the limits are, and what the local database contains.

use egui::{Align, Layout, RichText, vec2};
use vnr_core::age;
use vnr_core::{Finding, SignatureMatch, Snapshot};

use crate::widgets::Tone;
use crate::{Action, AntivirusTab, FindingSort, Ui, fonts, icons, look, theme, widgets};

impl Ui {
    /// The Antivirus page.
    pub(crate) fn antivirus(&mut self, ui: &mut egui::Ui, world: &crate::World, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            for tab in AntivirusTab::ALL {
                if widgets::chip(ui, self.antivirus_tab == tab, tab.label()).clicked() {
                    self.antivirus_tab = tab;
                }
            }
        });
        ui.add_space(10.0);

        match self.antivirus_tab {
            AntivirusTab::Findings => self.antivirus_findings(ui, world, actions),
            AntivirusTab::Definitions => self.antivirus_definitions(ui, world, actions),
        }
    }

    fn antivirus_findings(&mut self, ui: &mut egui::Ui, world: &crate::World, actions: &mut Vec<Action>) {
        let Some(snapshot) = world.snapshot() else {
            widgets::empty(
                ui,
                "Nothing checked yet",
                "Run a check to compare the files, processes, startup items and sockets this \
                 ranger can see with the local signatures and rules. Nothing is changed by a check.",
            );
            if widgets::primary_button(ui, "Run the first check").clicked() {
                actions.push(Action::Scan);
            }
            return;
        };

        let mut admin_scan = false;
        widgets::card(ui, |ui| {
            let wide = ui.available_width() >= 760.0;
            if wide {
                let available = ui.available_width();
                let gap = 18.0;
                let left = ((available - gap) * 0.63).floor();
                let right = available - gap - left;
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(vec2(left, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_max_width(left);
                        admin_scan |= antivirus_check_summary(ui, world, snapshot);
                    });
                    ui.add_space(gap);
                    ui.allocate_ui_with_layout(vec2(right, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_max_width(right);
                        ui.label(
                            RichText::new("Check on demand")
                                .size(theme::CAPTION)
                                .color(look::muted(ui)),
                        );
                        widgets::badge(ui, "ON-DEMAND ONLY", Tone::Slate);
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Ranger does not watch in the background. It checks when you \
                                     ask, and it does not download anything.",
                            )
                            .size(theme::CAPTION)
                            .color(look::muted(ui)),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Some services and other users' sockets need an administrator \
                                     scan on Windows.",
                            )
                            .size(theme::CAPTION)
                            .color(look::muted(ui)),
                        );
                    });
                });
            } else {
                admin_scan |= antivirus_check_summary(ui, world, snapshot);
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                widgets::badge(ui, "ON-DEMAND ONLY", Tone::Slate);
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Ranger does not watch in the background. It checks when you ask, and it \
                         does not download anything. Some services and other users' sockets need \
                         an administrator scan.",
                    )
                    .size(theme::CAPTION)
                    .color(look::muted(ui)),
                );
            }
            if !world.elevated && world.can_elevate && text_link(ui, "Run an administrator scan").clicked() {
                admin_scan = true;
            }
        });
        if admin_scan {
            self.confirm_elevate = true;
        }
        ui.add_space(14.0);

        let wide = ui.available_width() >= 860.0;
        let mut open_definitions = false;
        if wide {
            let available = ui.available_width();
            let gap = 14.0;
            let right = (available * 0.33).max(280.0);
            let left = (available - gap - right).max(360.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(left, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_max_width(left);
                    self.antivirus_finding_list(ui, world, snapshot, actions);
                });
                ui.add_space(gap);
                ui.allocate_ui_with_layout(vec2(right, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_max_width(right);
                    open_definitions |= antivirus_side(ui, world, snapshot);
                });
            });
        } else {
            self.antivirus_finding_list(ui, world, snapshot, actions);
            ui.add_space(12.0);
            open_definitions |= antivirus_side(ui, world, snapshot);
        }
        if open_definitions {
            self.antivirus_tab = AntivirusTab::Definitions;
        }
    }

    fn antivirus_finding_list(
        &mut self,
        ui: &mut egui::Ui,
        world: &crate::World,
        snapshot: &Snapshot,
        _actions: &mut Vec<Action>,
    ) {
        let needle = self.finding_query.trim().to_lowercase();
        let signatures: Vec<&SignatureMatch> = snapshot
            .signatures
            .matches
            .iter()
            .filter(|hit| signature_matches(hit, &needle))
            .collect();
        if !signatures.is_empty() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Signature matches")
                        .size(theme::PAGE_TITLE)
                        .family(fonts::semibold()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} file{}",
                            signatures.len(),
                            if signatures.len() == 1 { "" } else { "s" }
                        ))
                        .size(theme::CAPTION)
                        .color(look::muted(ui)),
                    );
                });
            });
            ui.add_space(4.0);
            for hit in signatures {
                signature_card(ui, hit);
                ui.add_space(8.0);
            }
            ui.add_space(2.0);
        }

        let mut shown: Vec<&Finding> = world
            .findings
            .iter()
            .filter(|finding| finding_matches(finding, &needle, self.finding_severity))
            .collect();
        match self.finding_sort {
            FindingSort::Severity => shown.sort_by(|a, b| {
                b.severity
                    .rank()
                    .cmp(&a.severity.rank())
                    .then_with(|| a.rule_id.cmp(&b.rule_id))
                    .then_with(|| a.subject.cmp(&b.subject))
            }),
            FindingSort::Rule => shown.sort_by(|a, b| {
                a.rule_id
                    .cmp(&b.rule_id)
                    .then_with(|| b.severity.rank().cmp(&a.severity.rank()))
                    .then_with(|| a.subject.cmp(&b.subject))
            }),
            FindingSort::Subject => shown.sort_by(|a, b| {
                a.subject_label
                    .to_lowercase()
                    .cmp(&b.subject_label.to_lowercase())
                    .then_with(|| a.rule_id.cmp(&b.rule_id))
            }),
        }

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Rule findings")
                    .size(theme::PAGE_TITLE)
                    .family(fonts::semibold()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} of {}", shown.len(), world.findings.len()))
                        .size(theme::CAPTION)
                        .color(look::muted(ui)),
                );
            });
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (label, value) in [
                ("All", None),
                ("Attention", Some(vnr_core::Severity::Attention)),
                ("Notice", Some(vnr_core::Severity::Notice)),
                ("Info", Some(vnr_core::Severity::Info)),
            ] {
                let count = world
                    .findings
                    .iter()
                    .filter(|finding| value.is_none_or(|severity| finding.severity == severity))
                    .count();
                if widgets::chip(ui, self.finding_severity == value, &format!("{label} ({count})")).clicked()
                {
                    self.finding_severity = value;
                }
            }
            ui.add_space(8.0);
            widgets::search_field(
                ui,
                &mut self.finding_query,
                "Filter by signature, rule, subject or evidence",
                240.0,
            );
            ui.add_space(8.0);
            egui::ComboBox::from_id_salt("finding-sort")
                .selected_text(format!("Sort: {}", self.finding_sort.label()))
                .width(120.0)
                .show_ui(ui, |ui| {
                    for sort in FindingSort::ALL {
                        ui.selectable_value(&mut self.finding_sort, sort, sort.label());
                    }
                });
        });
        ui.add_space(8.0);

        if shown.is_empty() {
            let body = if world.findings.is_empty() {
                "No rule finding fired in this check. That is what ranger saw, not a verdict that \
                 the machine is clean."
            } else {
                "No rule finding matches this filter. Clear the filter to see the rest of the scan."
            };
            widgets::empty(ui, "No rule findings here", body);
        } else {
            let total = shown.len();
            let limit = self.finding_limit.min(total);
            for finding in shown.iter().take(limit) {
                if finding_row(ui, finding) {
                    self.finding_review = Some((*finding).clone());
                }
                ui.add_space(6.0);
            }
            if limit < total {
                let more = (total - limit).min(24);
                ui.horizontal(|ui| {
                    if widgets::button(ui, &format!("Show {more} more")).clicked() {
                        self.finding_limit = self.finding_limit.saturating_add(24);
                    }
                    ui.label(
                        RichText::new(format!("Showing {limit} of {total}"))
                            .size(theme::CAPTION)
                            .color(look::muted(ui)),
                    );
                });
            } else {
                ui.label(
                    RichText::new(format!("Showing all {total}."))
                        .size(theme::CAPTION)
                        .color(look::muted(ui)),
                );
            }
        }

        if !world.suppressions.is_empty() {
            ui.label(
                RichText::new(format!(
                    "{} active suppression(s) may be hiding a finding for 30 days at a time.",
                    world.suppressions.len()
                ))
                .size(theme::CAPTION)
                .color(look::muted(ui)),
            );
        }

        if let Some(finding) = self.finding_review.clone() {
            let mut suppress = false;
            let (_, open) = crate::dialog(ui.ctx(), &finding.title, 560.0, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let tone = match finding.severity {
                        vnr_core::Severity::Attention => Tone::Warn,
                        vnr_core::Severity::Notice => Tone::Accent,
                        vnr_core::Severity::Info => Tone::Slate,
                    };
                    widgets::badge(ui, finding.severity.label(), tone);
                    widgets::badge(ui, finding.confidence.label(), Tone::Slate);
                    ui.label(
                        RichText::new(&finding.subject_label)
                            .size(theme::CAPTION)
                            .color(look::muted(ui)),
                    );
                });
                ui.add_space(8.0);
                for line in &finding.evidence {
                    ui.add(egui::Label::new(RichText::new(line).size(theme::BODY_SMALL).monospace()).wrap());
                }
                ui.add_space(8.0);
                dialog_section(ui, "Why this matters", &finding.why);
                dialog_section(ui, "Likely benign", &finding.benign);
                dialog_section(ui, "What to do", &finding.remediation);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("{} · {}", finding.rule_id, finding.subject))
                        .size(theme::CAPTION)
                        .color(look::muted(ui)),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, "Suppress for 30 days…").clicked() {
                        suppress = true;
                    }
                });
            });
            if suppress {
                self.suppress_target = Some(finding);
                self.suppress_reason.clear();
                self.finding_review = None;
            } else if !open {
                self.finding_review = None;
            }
        }
    }

    fn antivirus_definitions(&mut self, ui: &mut egui::Ui, world: &crate::World, actions: &mut Vec<Action>) {
        if let Some(snapshot) = world.snapshot() {
            widgets::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Local signature database")
                            .size(theme::PAGE_TITLE)
                            .family(fonts::semibold()),
                    );
                    widgets::badge(ui, &format!("{} LOADED", snapshot.signatures.loaded), Tone::Slate);
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(if snapshot.signatures.algorithms.is_empty() {
                        "No hash algorithms are loaded. Only the built-in rule checks are running.".to_owned()
                    } else {
                        format!(
                            "Hash signatures: {}. The built-in EICAR test signature is always present.",
                            snapshot.signatures.algorithms.join(", ")
                        )
                    })
                    .size(theme::BODY_SMALL)
                    .color(look::muted(ui)),
                );
                for note in snapshot.signatures.notes.iter().take(2) {
                    ui.label(
                        RichText::new(note.as_str())
                            .size(theme::CAPTION)
                            .color(look::muted(ui)),
                    );
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, "Self-test").clicked() {
                        actions.push(Action::SelfTest);
                    }
                    if widgets::button(ui, "Open signatures folder").clicked() {
                        actions.push(Action::OpenSignaturesDir);
                    }
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new(
                        "ClamAV-format .hdb and .hsb files are read from this folder. Nothing is \
                         downloaded, and no sample is uploaded.",
                    )
                    .size(theme::CAPTION)
                    .color(look::muted(ui)),
                );
            });
            ui.add_space(12.0);
        }
        self.packs(ui, world, actions);
    }
}

fn antivirus_check_summary(ui: &mut egui::Ui, world: &crate::World, snapshot: &Snapshot) -> bool {
    let palette = look::palette(ui);
    let when = if snapshot.taken_at_unix == 0 {
        "Scan complete".to_owned()
    } else {
        format!(
            "Last check completed {}",
            age(world.now_unix, snapshot.taken_at_unix)
        )
    };
    ui.label(
        RichText::new(when)
            .size(theme::FIGURE_SMALL)
            .family(fonts::semibold())
            .color(palette.text),
    );
    ui.add_space(4.0);
    let scope = if world.elevated {
        "With administrator rights"
    } else {
        "Without elevation"
    };
    ui.label(
        RichText::new(format!(
            "{scope} · {}. Ranger looked at the files, processes, startup items and listening \
             sockets it can see.",
            duration(snapshot.duration_ms)
        ))
        .size(theme::BODY_SMALL)
        .color(palette.text_2),
    );
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        let rules =
            vnr_core::builtin_rules().len() + world.packs.active.as_ref().map_or(0, |pack| pack.rules);
        ui.label(
            RichText::new(format!(
                "{} · {} hash {} · {} · {} overall",
                plural(rules, "rule", "rules"),
                snapshot.signatures.loaded,
                if snapshot.signatures.loaded == 1 {
                    "signature"
                } else {
                    "signatures"
                },
                plural(
                    snapshot.signatures.matches.len(),
                    "signature match",
                    "signature matches"
                ),
                plural(world.findings.len(), "finding", "findings")
            ))
            .size(theme::CAPTION)
            .color(palette.text_3),
        );
    });
    false
}

fn antivirus_side(ui: &mut egui::Ui, world: &crate::World, snapshot: &Snapshot) -> bool {
    let mut open = false;
    widgets::card(ui, |ui| {
        ui.label(
            RichText::new("Definitions on this computer")
                .size(theme::PAGE_TITLE)
                .family(fonts::semibold()),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("Local files only. Nothing is downloaded for a check.")
                .size(theme::BODY_SMALL)
                .color(look::muted(ui)),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(snapshot.signatures.loaded.to_string())
                    .size(theme::FIGURE)
                    .family(fonts::semibold()),
            );
            ui.label(
                RichText::new("hash signatures loaded")
                    .size(theme::CAPTION)
                    .color(look::muted(ui)),
            );
        });
        ui.add_space(4.0);
        plain_line(
            ui,
            "Hash formats",
            if snapshot.signatures.algorithms.is_empty() {
                "none loaded"
            } else {
                "ClamAV .hdb and .hsb"
            },
        );
        plain_line(ui, "Algorithms", &signature_algorithms(snapshot));
        plain_line(
            ui,
            "Rule pack",
            &match &world.packs.active {
                Some(pack) => format!(
                    "{} · {} rules · {}",
                    pack.id,
                    pack.rules,
                    if pack.signed { "signed" } else { "built in" }
                ),
                None => "none loaded".to_owned(),
            },
        );
        plain_line(ui, "Built-in test signature", "EICAR");
        ui.add_space(6.0);
        if widgets::button(ui, "Open Definitions").clicked() {
            open = true;
        }
    });
    ui.add_space(12.0);
    widgets::card(ui, |ui| {
        ui.label(
            RichText::new("What this check cannot do")
                .size(theme::PAGE_TITLE)
                .family(fonts::semibold()),
        );
        ui.add_space(4.0);
        limit_line(
            ui,
            icons::Icon::Alert,
            "It is not a real-time shield. It cannot block a file before it runs.",
        );
        limit_line(
            ui,
            icons::Icon::Lock,
            "Without elevation ranger cannot see every service, other users' startup items or their sockets.",
        );
        limit_line(
            ui,
            icons::Icon::Info,
            "A signature match is a fact about one file, not a diagnosis of the computer.",
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("Ranger gives no score, uses no cloud sandbox, and uploads no sample.")
                .size(theme::CAPTION)
                .color(look::muted(ui)),
        );
    });
    open
}

fn signature_algorithms(snapshot: &Snapshot) -> String {
    if snapshot.signatures.algorithms.is_empty() {
        "—".to_owned()
    } else {
        snapshot
            .signatures
            .algorithms
            .iter()
            .map(|algorithm| algorithm.to_ascii_uppercase())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn plain_line(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(theme::CAPTION).color(look::muted(ui)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(value)
                        .size(theme::CAPTION)
                        .color(look::palette(ui).text_2),
                )
                .truncate(),
            );
        });
    });
}

fn limit_line(ui: &mut egui::Ui, icon: icons::Icon, text: &str) {
    ui.horizontal_top(|ui| {
        icons::inline(ui, icon, 14.0, look::muted(ui));
        ui.add_space(3.0);
        let width = ui.available_width();
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_max_width(width);
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .size(theme::BODY_SMALL)
                        .color(look::palette(ui).text_2),
                )
                .wrap(),
            );
        });
    });
    ui.add_space(6.0);
}

fn signature_matches(hit: &SignatureMatch, needle: &str) -> bool {
    needle.is_empty()
        || hit.name.to_lowercase().contains(needle)
        || hit.path.to_lowercase().contains(needle)
        || hit.algorithm.to_lowercase().contains(needle)
        || hit.hash.to_lowercase().contains(needle)
}

fn finding_matches(finding: &Finding, needle: &str, severity: Option<vnr_core::Severity>) -> bool {
    let severity_ok = severity.is_none_or(|wanted| finding.severity == wanted);
    let text_ok = needle.is_empty()
        || finding.title.to_lowercase().contains(needle)
        || finding.subject_label.to_lowercase().contains(needle)
        || finding.rule_id.contains(needle)
        || finding
            .evidence
            .iter()
            .any(|line| line.to_lowercase().contains(needle));
    severity_ok && text_ok
}

fn signature_card(ui: &mut egui::Ui, hit: &SignatureMatch) {
    widgets::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            widgets::badge(ui, "SIGNATURE MATCH", Tone::Danger);
            ui.label(
                RichText::new(&hit.name)
                    .size(theme::BODY)
                    .family(fonts::semibold()),
            );
            ui.label(
                RichText::new(&hit.path)
                    .size(theme::CAPTION)
                    .monospace()
                    .color(look::muted(ui)),
            );
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Matched by {} · {} · the file's bytes match a signature in the local database.",
                hit.algorithm.to_ascii_uppercase(),
                hit.hash
            ))
            .size(theme::BODY_SMALL)
            .color(look::palette(ui).text_2),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "A hash match is a fact about one file. It is not a diagnosis of the computer \
                 and not evidence of malware by itself.",
            )
            .size(theme::CAPTION)
            .color(look::muted(ui)),
        );
    });
}

fn finding_row(ui: &mut egui::Ui, finding: &Finding) -> bool {
    let mut review = false;
    let tone = match finding.severity {
        vnr_core::Severity::Attention => Tone::Warn,
        vnr_core::Severity::Notice => Tone::Accent,
        vnr_core::Severity::Info => Tone::Slate,
    };
    widgets::card(ui, |ui| {
        let width = (ui.available_width() - 82.0).max(220.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_max_width(width);
                ui.horizontal_wrapped(|ui| {
                    widgets::badge(ui, finding.severity.label(), tone);
                    ui.add(
                        egui::Label::new(
                            RichText::new(&finding.title)
                                .size(theme::BODY)
                                .family(fonts::semibold()),
                        )
                        .wrap(),
                    );
                });
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&finding.subject_label)
                            .size(theme::CAPTION)
                            .color(look::muted(ui)),
                    )
                    .truncate(),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("Likely benign: {}", finding.benign))
                            .size(theme::CAPTION)
                            .color(look::palette(ui).text_2),
                    )
                    .truncate(),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::button(ui, "Review").clicked() {
                    review = true;
                }
            });
        });
    });
    review
}

fn dialog_section(ui: &mut egui::Ui, title: &str, body: &str) {
    ui.label(
        RichText::new(title)
            .size(theme::BODY_SMALL)
            .family(fonts::semibold()),
    );
    ui.add(
        egui::Label::new(
            RichText::new(body)
                .size(theme::BODY_SMALL)
                .color(look::palette(ui).text_2),
        )
        .wrap(),
    );
    ui.add_space(8.0);
}

fn text_link(ui: &mut egui::Ui, text: &str) -> egui::Response {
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
