//! The clean surface: an allowlisted walk, laid out so it can be read before it happens.
//!
//! Cleaning is the one act whose object is a list, so the list is the interface. Each
//! surface shows its own count and size, each entry can be unticked, and the removal asks
//! once, naming the totals and the surfaces they come from. What the card draws is the
//! result of a dry run: the walk behind it writes nothing, and the shell walks again after
//! a clean, so what is left on screen is what is left on disk.

use std::collections::BTreeSet;

use egui::{Align, Layout, RichText, vec2};

use crate::widgets::Tone;
use crate::world::{Action, CleanChoice, CleanItem, CleanReport, CleanSurface, World};
use crate::{fonts, icons, look, theme, widgets};

/// What the clean card remembers between frames.
#[derive(Default)]
pub(crate) struct CleanState {
    /// Which dry run the selection belongs to, so a new walk starts from its own list.
    run: Option<u64>,
    /// The id and item count of each surface the caches were built from. A clean keeps the
    /// run number so the ticks survive, but replaces the list with a shorter one; this is
    /// what notices that the list changed.
    shape: Vec<(String, usize)>,
    /// The paths the person has ticked.
    selected: BTreeSet<String>,
    /// The surfaces whose entry list is open.
    open: BTreeSet<String>,
    /// Whether the confirmation is on screen.
    asking: bool,
    /// What the whole list adds up to, measured once per dry run.
    found: Totals,
    /// What each surface listed, measured once per dry run.
    summaries: Vec<SurfaceSummary>,
    /// How many entries of each surface are ticked. Rebuilt when a tick changes, never
    /// asked for once per frame.
    ticked_per_surface: Vec<usize>,
    /// The ticked totals, cached until the next tick.
    ticked: Totals,
    /// Whether the two tick caches above must be rebuilt before they are read.
    dirty: bool,
}

/// The measured shape of one surface, kept so the page does not re-add a million entries
/// on every frame.
#[derive(Clone, Copy, Debug, Default)]
struct SurfaceSummary {
    bytes: u64,
    files: usize,
    folders: usize,
}

impl SurfaceSummary {
    fn of(surface: &CleanSurface) -> Self {
        let files = surface.items.iter().filter(|item| !item.is_dir).count();
        Self {
            bytes: surface.bytes(),
            files,
            folders: surface.items.len().saturating_sub(files),
        }
    }
}

impl CleanState {
    /// Take a new dry run's list, and forget the last one's selection.
    ///
    /// A selection belongs to the list it was made against. Keeping it across a new walk
    /// would let a tick outlive the entry it was made for, and the entry under that path
    /// may now be a different file.
    pub(crate) fn begin(&mut self, report: &CleanReport) {
        let same_run = self.run == Some(report.run);
        let same_shape = self.shape.len() == report.surfaces.len()
            && self
                .shape
                .iter()
                .zip(report.surfaces.iter())
                .all(|((id, len), surface)| *len == surface.items.len() && id == &surface.id);
        if same_run && same_shape {
            return;
        }
        self.run = Some(report.run);
        if !same_run {
            self.selected = report
                .surfaces
                .iter()
                .filter(|surface| !surface.opt_in)
                .flat_map(|surface| surface.items.iter().map(|item| item.path.clone()))
                .collect();
            self.open.clear();
            self.asking = false;
        }
        self.shape = report
            .surfaces
            .iter()
            .map(|surface| (surface.id.clone(), surface.items.len()))
            .collect();
        self.found = found(report);
        self.summaries = report.surfaces.iter().map(SurfaceSummary::of).collect();
        self.ticked_per_surface = vec![0; report.surfaces.len()];
        self.ticked = Totals::default();
        self.dirty = true;
    }

    fn is_selected(&self, path: &str) -> bool {
        self.selected.contains(path)
    }

    fn set(&mut self, path: &str, on: bool) {
        self.dirty = true;
        if on {
            self.selected.insert(path.to_owned());
        } else {
            self.selected.remove(path);
        }
    }

    fn set_surface(&mut self, surface: &CleanSurface, on: bool) {
        for item in &surface.items {
            self.set(&item.path, on);
        }
        self.dirty = true;
    }

    fn surface_selected(&mut self, report: &CleanReport, index: usize) -> bool {
        self.refresh(report);
        let Some(surface) = report.surfaces.get(index) else {
            return false;
        };
        !surface.items.is_empty()
            && self.ticked_per_surface.get(index).copied().unwrap_or(0) == surface.items.len()
    }

    /// Open the confirmation, which is the only step between a selection and an act.
    pub(crate) fn ask(&mut self) {
        self.asking = true;
    }

    pub(crate) fn toggle_open(&mut self, id: &str) {
        if !self.open.remove(id) {
            self.open.insert(id.to_owned());
        }
    }

    /// Rebuild the tick caches after a selection change.
    ///
    /// This is the one O(entries) pass over a selection, and it runs on a click rather
    /// than on every frame. A dry run of several hundred thousand entries otherwise made
    /// the page redraw at a crawl.
    fn refresh(&mut self, report: &CleanReport) {
        if !self.dirty {
            return;
        }
        let mut totals = Totals::default();
        self.ticked_per_surface.clear();
        self.ticked_per_surface.resize(report.surfaces.len(), 0);
        for (index, surface) in report.surfaces.iter().enumerate() {
            let mut count = 0usize;
            for item in &surface.items {
                if self.is_selected(&item.path) {
                    count = count.saturating_add(1);
                    totals.add(item);
                }
            }
            if let Some(slot) = self.ticked_per_surface.get_mut(index) {
                *slot = count;
            }
        }
        self.ticked = totals;
        self.dirty = false;
    }

    /// What the ticked entries add up to.
    fn totals(&mut self, report: &CleanReport) -> Totals {
        self.refresh(report);
        self.ticked
    }

    /// What the shell is asked to remove: one choice per surface, and no surface with
    /// nothing ticked in it.
    fn choices(&self, report: &CleanReport) -> Vec<CleanChoice> {
        report
            .surfaces
            .iter()
            .filter_map(|surface| {
                let paths: Vec<String> = surface
                    .items
                    .iter()
                    .filter(|item| self.is_selected(&item.path))
                    .map(|item| item.path.clone())
                    .collect();
                if paths.is_empty() {
                    None
                } else {
                    Some(CleanChoice {
                        surface: surface.id.clone(),
                        paths,
                    })
                }
            })
            .collect()
    }

    /// The surfaces a selection reaches, by the name a person calls them.
    fn labels<'a>(&self, report: &'a CleanReport) -> Vec<&'a str> {
        report
            .surfaces
            .iter()
            .filter(|surface| surface.items.iter().any(|item| self.is_selected(&item.path)))
            .map(|surface| surface.label.as_str())
            .collect()
    }
}

/// What a set of entries adds up to, in the terms the confirmation uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Totals {
    files: usize,
    directories: usize,
    bytes: u64,
}

impl Totals {
    fn add(&mut self, item: &CleanItem) {
        if item.is_dir {
            self.directories = self.directories.saturating_add(1);
        } else {
            self.files = self.files.saturating_add(1);
            self.bytes = self.bytes.saturating_add(item.bytes);
        }
    }

    fn is_empty(&self) -> bool {
        self.files == 0 && self.directories == 0
    }

    fn entries(&self) -> usize {
        self.files.saturating_add(self.directories)
    }

    /// The phrase a confirmation is made of: what would go, and how much of it.
    ///
    /// An empty directory holds no bytes, so it is named rather than measured. Nothing at
    /// all reads as "nothing", which is a sentence a person can act on.
    fn sentence(&self) -> String {
        let mut parts = Vec::new();
        if self.files > 0 {
            parts.push(plural(self.files, "file", "files"));
        }
        if self.directories > 0 {
            parts.push(format!(
                "{} empty {}",
                count(self.directories),
                if self.directories == 1 {
                    "folder"
                } else {
                    "folders"
                }
            ));
        }
        let mut text = if parts.is_empty() {
            "nothing".to_owned()
        } else {
            parts.join(" and ")
        };
        if self.bytes > 0 {
            text.push_str(&format!(", {}", vn_core::bytes::format_bytes(self.bytes)));
        }
        text
    }
}

/// Everything a dry run found, ticked or not.
fn found(report: &CleanReport) -> Totals {
    let mut totals = Totals::default();
    for surface in &report.surfaces {
        for item in &surface.items {
            totals.add(item);
        }
    }
    totals
}

/// A count with thousands separators: `1204` is a number, `1,204` is a quantity.
fn count(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, character) in digits.char_indices() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(character);
    }
    out
}

/// A count and its noun, pluralised by the count rather than by the writer's mood.
fn plural(value: usize, one: &str, many: &str) -> String {
    format!("{} {}", count(value), if value == 1 { one } else { many })
}

/// A list of names as a person reads it: `a`, `a and b`, `a, b and c`.
fn list(labels: &[&str]) -> String {
    match labels {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The Clean page: measured, selected, reviewed and only then removed.
pub(crate) fn page(ui: &mut egui::Ui, world: &World, state: &mut CleanState, actions: &mut Vec<Action>) {
    let Some(report) = world.clean.as_ref() else {
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Not measured yet")
                            .size(theme::FIGURE)
                            .family(fonts::semibold()),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "A dry run reads the places ranger is allowed to clean and counts what \
                             is older than each one's age. It writes nothing: no journal line, and \
                             no file leaves its place.",
                        )
                        .size(theme::BODY_SMALL)
                        .color(look::muted(ui)),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if world.clean_running {
                        ui.spinner();
                    }
                    if widgets::primary_button_enabled(
                        ui,
                        if world.clean_running {
                            "Counting…"
                        } else {
                            "Run a dry run"
                        },
                        !world.clean_running,
                    )
                    .clicked()
                    {
                        actions.push(Action::PreviewClean);
                    }
                });
            });
        });
        return;
    };

    state.begin(report);
    let found = state.found;
    let selected = state.totals(report);
    let categories = report
        .surfaces
        .iter()
        .filter(|surface| !surface.items.is_empty())
        .count();
    let mut ask = false;
    let mut preview = false;

    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                if found.is_empty() {
                    ui.label(
                        RichText::new("Nothing old enough to offer")
                            .size(theme::FIGURE)
                            .family(fonts::semibold()),
                    );
                } else {
                    ui.label(
                        RichText::new(format!(
                            "{} across {} cleanup {}",
                            vn_core::bytes::format_bytes(found.bytes),
                            count(categories),
                            if categories == 1 { "category" } else { "categories" }
                        ))
                        .size(theme::FIGURE)
                        .family(fonts::semibold()),
                    );
                }
                ui.add_space(4.0);
                let detail = summary_sentence(report, found, selected);
                ui.label(
                    RichText::new(detail)
                        .size(theme::BODY_SMALL)
                        .color(look::muted(ui)),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if world.clean_running {
                    ui.spinner();
                }
                if widgets::primary_button_enabled(
                    ui,
                    &format!("Review selection ({})", count(selected.entries())),
                    !selected.is_empty(),
                )
                .clicked()
                {
                    ask = true;
                }
                if widgets::button_enabled(
                    ui,
                    if world.clean_running {
                        "Counting…"
                    } else {
                        "Run again"
                    },
                    !world.clean_running,
                )
                .clicked()
                {
                    preview = true;
                }
            });
        });
    });
    if preview {
        actions.push(Action::PreviewClean);
    }
    if ask {
        state.ask();
    }

    if report.cancelled {
        ui.add_space(8.0);
        widgets::icon_label(
            ui,
            icons::Icon::Alert,
            "The dry run was stopped before it finished, so this list is partial.",
            Tone::Warn,
        );
    }

    ui.add_space(14.0);
    if ui.available_width() >= 860.0 {
        let available = ui.available_width();
        let gap = 14.0;
        let left = ((available - gap) * 0.64).floor();
        let right = available - gap - left;
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(left, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_max_width(left);
                surface_list(ui, report, state);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(vec2(right, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_max_width(right);
                clean_sidebar(ui);
            });
        });
    } else {
        surface_list(ui, report, state);
        ui.add_space(14.0);
        clean_sidebar(ui);
    }

    ui.add_space(10.0);
    ui.label(
        RichText::new("Preview first. Ranger's cleaning walk never follows a link.")
            .size(theme::CAPTION)
            .color(look::muted(ui)),
    );

    if state.asking {
        confirm_dialog(ui, report, &selected, state, actions);
    }
}

/// The sentence under Clean's measured total.
///
/// It says what is selected and, only when the two differ, what the whole list holds. It
/// does not append a dry-run reminder: the page's action and the notice a finished dry
/// run raises already say that nothing moved.
fn summary_sentence(report: &CleanReport, found: Totals, selected: Totals) -> String {
    if report.cancelled {
        "The last dry run was stopped before it finished, so this list is partial.".to_owned()
    } else if found.is_empty() {
        "The dry run found nothing past its age rules.".to_owned()
    } else if selected == found {
        format!("{} selected.", selected.sentence())
    } else {
        format!("{} selected, of {}.", selected.sentence(), found.sentence())
    }
}

fn surface_list(ui: &mut egui::Ui, report: &CleanReport, state: &mut CleanState) {
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Available to clear")
                    .size(theme::PAGE_TITLE)
                    .family(fonts::semibold()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new("Older entries only")
                        .size(theme::CAPTION)
                        .color(look::muted(ui)),
                );
            });
        });
        ui.add_space(4.0);
        ui.separator();
        if report.surfaces.is_empty() {
            widgets::empty(
                ui,
                "No folder to clean on this machine",
                "Ranger checked its allowlist — the temporary folders, the caches and the crash \
                 dumps for this operating system — and none of them exists. That is the result \
                 of the check, not a claim about the machine.",
            );
            return;
        }
        for index in 0..report.surfaces.len() {
            if index > 0 {
                ui.add_space(4.0);
                ui.separator();
            }
            surface_row(ui, report, index, state);
        }
    });
}

fn surface_row(ui: &mut egui::Ui, report: &CleanReport, index: usize, state: &mut CleanState) {
    let Some(surface) = report.surfaces.get(index) else {
        return;
    };
    let summary = state.summaries.get(index).copied().unwrap_or_default();
    let has_items = !surface.items.is_empty();
    let mut on = state.surface_selected(report, index);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let check = ui.add_enabled(
            has_items,
            egui::Checkbox::new(
                &mut on,
                RichText::new(&surface.label)
                    .size(theme::BODY)
                    .family(fonts::semibold()),
            ),
        );
        if check.changed() {
            state.set_surface(surface, on);
        }
        if surface.opt_in {
            widgets::badge(ui, "OFF BY DEFAULT", Tone::Warn);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if has_items {
                ui.label(
                    RichText::new(vn_core::bytes::format_bytes(summary.bytes))
                        .size(theme::BODY_SMALL)
                        .family(fonts::semibold()),
                );
            }
        });
    });
    ui.add_space(2.0);
    ui.horizontal_top(|ui| {
        ui.add_space(22.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(detail(surface, summary))
                    .size(theme::CAPTION)
                    .color(look::muted(ui)),
            );
            if has_items {
                let open = state.open.contains(&surface.id);
                let label = if open {
                    "Hide entries".to_owned()
                } else {
                    format!("Show {}", plural(surface.entries(), "entry", "entries"))
                };
                if ui
                    .add(
                        egui::Button::new(RichText::new(label).size(theme::CAPTION).color(look::accent(ui)))
                            .frame(false)
                            .min_size(vec2(0.0, 24.0)),
                    )
                    .clicked()
                {
                    state.toggle_open(&surface.id);
                }
            }
        });
    });
    if state.open.contains(&surface.id) {
        ui.add_space(4.0);
        entries(ui, surface, state);
    }
}

fn detail(surface: &CleanSurface, summary: SurfaceSummary) -> String {
    if surface.items.is_empty() {
        return "Nothing here is old enough to offer.".to_owned();
    }
    let files = summary.files;
    let folders = summary.folders;
    let mut line = format!(
        "{} · {} in {} {}",
        plural(files, "file", "files"),
        vn_core::bytes::format_bytes(summary.bytes),
        count(surface.roots),
        if surface.roots == 1 { "folder" } else { "folders" }
    );
    if folders > 0 {
        line.push_str(&format!(
            " · {} empty {}",
            count(folders),
            if folders == 1 { "folder" } else { "folders" }
        ));
    }
    let kept = surface.kept_sentence();
    if !kept.is_empty() {
        line.push_str(&format!(" · {kept}"));
    }
    line
}

fn entries(ui: &mut egui::Ui, surface: &CleanSurface, state: &mut CleanState) {
    /// A uniform height keeps a long cache cheap to draw: only visible rows are built.
    const ROW_HEIGHT: f32 = 20.0;
    egui::ScrollArea::vertical()
        .id_salt(("clean-entries", surface.id.as_str()))
        .max_height(188.0)
        .auto_shrink([false, true])
        .show_rows(ui, ROW_HEIGHT, surface.items.len(), |ui, range| {
            for index in range {
                let Some(item) = surface.items.get(index) else {
                    continue;
                };
                item_row(ui, item, state);
            }
        });
}

fn item_row(ui: &mut egui::Ui, item: &CleanItem, state: &mut CleanState) {
    ui.horizontal(|ui| {
        let mut on = state.is_selected(&item.path);
        if ui.add(egui::Checkbox::without_text(&mut on)).changed() {
            state.set(&item.path, on);
        }
        let width = (ui.available_width() - 76.0).max(80.0);
        ui.add_sized(
            [width, 17.0],
            egui::Label::new(RichText::new(&item.path).size(theme::CAPTION).monospace()).truncate(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let text = if item.is_dir {
                "empty folder".to_owned()
            } else {
                vn_core::bytes::format_bytes(item.bytes)
            };
            ui.label(RichText::new(text).size(theme::CAPTION).color(look::muted(ui)));
        });
    });
}

fn clean_sidebar(ui: &mut egui::Ui) {
    widgets::card(ui, |ui| {
        ui.label(
            RichText::new("What happens next")
                .size(theme::PAGE_TITLE)
                .family(fonts::semibold()),
        );
        ui.add_space(8.0);
        for (number, text) in [
            (
                "1",
                "Ranger refreshes the preview. Sizes, ages and links are checked again.",
            ),
            (
                "2",
                "You confirm the exact list. Every entry has a path and a size.",
            ),
            (
                "3",
                "Only then does it remove. Only the selected entries move; nothing else is touched.",
            ),
        ] {
            ui.horizontal_top(|ui| {
                ui.label(
                    RichText::new(number)
                        .size(theme::CAPTION)
                        .family(fonts::semibold())
                        .color(look::accent(ui)),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(text)
                            .size(theme::BODY_SMALL)
                            .color(look::palette(ui).text_2),
                    )
                    .wrap(),
                );
            });
            ui.add_space(8.0);
        }
    });
    ui.add_space(12.0);
    widgets::card(ui, |ui| {
        ui.label(
            RichText::new("Built-in guardrails")
                .size(theme::PAGE_TITLE)
                .family(fonts::semibold()),
        );
        ui.add_space(8.0);
        for line in [
            "Allowlisted places only. Ranger never walks arbitrary folders for cleaning.",
            "Links and changes are skipped. Symlinks, hard links and files changed since the preview are refused.",
            "Caches have no undo. Programs rebuild them when needed. User logs are opt-in on macOS.",
        ] {
            ui.horizontal_top(|ui| {
                icons::inline(ui, icons::Icon::Check, 14.0, look::muted(ui));
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(line)
                            .size(theme::BODY_SMALL)
                            .color(look::palette(ui).text_2),
                    )
                    .wrap(),
                );
            });
            ui.add_space(7.0);
        }
        ui.add_space(2.0);
        ui.label(
            RichText::new(
                "Not included: personal files, installed apps, or anything outside these categories.",
            )
            .size(theme::CAPTION)
            .color(look::muted(ui)),
        );
    });
}

fn confirm_dialog(
    ui: &mut egui::Ui,
    report: &CleanReport,
    totals: &Totals,
    state: &mut CleanState,
    actions: &mut Vec<Action>,
) {
    let labels = state.labels(report);
    let mut remove = false;
    let mut cancel = false;
    let (_, open) = crate::dialog(ui.ctx(), "Review the cleanup", 520.0, |ui| {
        ui.label(
            RichText::new(format!("Remove {} from {}?", totals.sentence(), list(&labels)))
                .size(theme::BODY)
                .family(fonts::semibold()),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Every entry is checked again first. One that changed, vanished or became a link \
                 since the dry run is skipped and counted. The act is written to the journal \
                 before it starts.",
            )
            .size(theme::CAPTION)
            .color(look::muted(ui)),
        );
        ui.add_space(8.0);
        for surface in &report.surfaces {
            let bytes: u64 = surface
                .items
                .iter()
                .filter(|item| state.is_selected(&item.path))
                .map(|item| item.bytes)
                .sum();
            if bytes == 0 && !surface.items.iter().any(|item| state.is_selected(&item.path)) {
                continue;
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&surface.label)
                        .size(theme::BODY_SMALL)
                        .color(look::palette(ui).text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(vn_core::bytes::format_bytes(bytes))
                            .size(theme::BODY_SMALL)
                            .color(look::muted(ui)),
                    );
                });
            });
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Caches have no undo. Apps rebuild them when needed. Your personal files and \
                 installed programs are not part of this cleanup.",
            )
            .size(theme::CAPTION)
            .color(look::muted(ui)),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if widgets::button(ui, "Cancel").clicked() {
                cancel = true;
            }
            if widgets::button_with(
                ui,
                widgets::ButtonKind::Danger,
                None,
                &format!("Remove {}", plural(totals.entries(), "entry", "entries")),
                true,
            )
            .clicked()
            {
                remove = true;
            }
        });
    });
    if remove {
        actions.push(Action::CleanSelected(state.choices(report)));
        state.asking = false;
    } else if cancel || !open {
        state.asking = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(path: &str, bytes: u64, is_dir: bool) -> CleanItem {
        CleanItem {
            path: path.to_owned(),
            bytes,
            is_dir,
        }
    }

    fn surface(id: &str, label: &str, opt_in: bool, items: Vec<CleanItem>) -> CleanSurface {
        CleanSurface {
            id: id.to_owned(),
            label: label.to_owned(),
            roots: 1,
            opt_in,
            items,
            ..CleanSurface::default()
        }
    }

    fn report(run: u64, surfaces: Vec<CleanSurface>) -> CleanReport {
        CleanReport {
            run,
            surfaces,
            cancelled: false,
        }
    }

    fn bed() -> (CleanReport, CleanState) {
        let first = report(
            1,
            vec![
                surface(
                    "win.temp",
                    "Temporary files",
                    false,
                    vec![
                        item("C:/Temp/a.tmp", 100, false),
                        item("C:/Temp/b.tmp", 200, false),
                        item("C:/Temp/empty", 0, true),
                    ],
                ),
                surface(
                    "mac.logs",
                    "User logs",
                    true,
                    vec![item("C:/Logs/old.log", 50, false)],
                ),
            ],
        );
        let mut state = CleanState::default();
        state.begin(&first);
        (first, state)
    }

    #[test]
    fn the_totals_count_files_folders_and_bytes() {
        let (report, mut state) = bed();
        let totals = state.totals(&report);
        assert_eq!(
            totals,
            Totals {
                files: 2,
                directories: 1,
                bytes: 300,
            },
            "the opt-in log is not in a selection it never asked for"
        );
        assert_eq!(found(&report).files, 3, "but it is in what was found");
    }

    #[test]
    fn the_summary_is_only_the_measurement() {
        let (report, mut state) = bed();
        let all = found(&report);
        state.set("C:/Logs/old.log", true);
        let all_selected = summary_sentence(&report, all, state.totals(&report));
        assert_eq!(all_selected, "3 files and 1 empty folder, 350 B selected.");
        assert!(
            !all_selected.contains("dry run"),
            "a read does not repeat the disclaimer under its totals: {all_selected}"
        );
        assert!(
            !all_selected.contains(" of "),
            "the whole-list totals are not repeated when everything is ticked: {all_selected}"
        );

        state.set("C:/Temp/a.tmp", false);
        let partial = summary_sentence(&report, all, state.totals(&report));
        assert_eq!(
            partial,
            "2 files and 1 empty folder, 250 B selected, of 3 files and 1 empty folder, 350 B."
        );
    }

    #[test]
    fn a_selection_resets_when_a_new_dry_run_lands() {
        let (first, mut state) = bed();
        state.set("C:/Temp/a.tmp", false);
        assert_eq!(state.totals(&first).files, 1);

        state.begin(&first);
        assert_eq!(state.totals(&first).files, 1, "the same run keeps the selection");

        let next = report(
            2,
            vec![surface(
                "win.temp",
                "Temporary files",
                false,
                vec![item("C:/Temp/a.tmp", 100, false)],
            )],
        );
        state.begin(&next);
        assert_eq!(state.totals(&next).files, 1, "a new run starts from its own list");
        assert!(
            !state.is_selected("C:/Temp/b.tmp"),
            "an entry the new walk did not offer cannot stay ticked"
        );
    }

    #[test]
    fn a_clean_that_keeps_the_run_number_still_refreshes_the_cached_totals() {
        let (first, mut state) = bed();
        assert_eq!(state.totals(&first).files, 2);

        // The shell re-walks after a clean and sends the shorter list under the same run
        // number, so the ticks survive. The cached whole-list and per-surface answers must
        // still notice that the list changed.
        let after_clean = report(
            1,
            vec![
                surface(
                    "win.temp",
                    "Temporary files",
                    false,
                    vec![item("C:/Temp/b.tmp", 200, false)],
                ),
                surface(
                    "mac.logs",
                    "User logs",
                    true,
                    vec![item("C:/Logs/old.log", 50, false)],
                ),
            ],
        );
        state.begin(&after_clean);
        assert_eq!(state.found.files, 2, "the whole list is the shorter one");
        assert_eq!(state.totals(&after_clean).files, 1);
        assert_eq!(state.totals(&after_clean).bytes, 200);
        assert!(
            state.surface_selected(&after_clean, 0),
            "the one remaining entry was ticked before the clean"
        );
    }

    #[test]
    fn only_a_surface_with_a_selection_becomes_a_choice() {
        let (report, mut state) = bed();
        assert_eq!(
            state.choices(&report).len(),
            1,
            "the log surface has nothing ticked"
        );

        state.set("C:/Temp/a.tmp", false);
        state.set("C:/Temp/b.tmp", false);
        state.set("C:/Temp/empty", false);
        assert!(
            state.choices(&report).is_empty(),
            "an empty selection is not an act"
        );

        state.set("C:/Temp/b.tmp", true);
        let choices = state.choices(&report);
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].surface, "win.temp");
        assert_eq!(choices[0].paths, vec!["C:/Temp/b.tmp".to_owned()]);
    }

    #[test]
    fn a_surface_switch_toggles_every_entry_in_it() {
        let (report, mut state) = bed();
        let row = report.surfaces.first().expect("the fixture has a surface");
        assert!(state.surface_selected(&report, 0));

        state.set_surface(row, false);
        assert!(!state.surface_selected(&report, 0));
        assert_eq!(state.totals(&report).files, 0);

        state.set_surface(row, true);
        assert!(state.surface_selected(&report, 0));
        assert_eq!(state.totals(&report).files, 2);
    }

    #[test]
    fn a_surface_with_nothing_to_offer_is_never_selected() {
        let empty = surface("win.gpu", "GPU shader cache", false, Vec::new());
        let report = report(1, vec![empty]);
        let mut state = CleanState::default();
        state.begin(&report);
        assert!(!state.surface_selected(&report, 0));
        assert!(list(&[]).is_empty());
    }

    #[test]
    fn the_confirmation_names_the_totals_the_way_a_person_reads_them() {
        assert_eq!(
            Totals {
                files: 1204,
                directories: 12,
                bytes: 327_155_000,
            }
            .sentence(),
            "1,204 files and 12 empty folders, 312 MiB"
        );
        assert_eq!(
            Totals {
                files: 1,
                directories: 0,
                bytes: 0,
            }
            .sentence(),
            "1 file"
        );
        assert_eq!(
            Totals {
                files: 0,
                directories: 2,
                bytes: 0,
            }
            .sentence(),
            "2 empty folders",
            "an empty folder holds no bytes to name"
        );
        assert_eq!(Totals::default().sentence(), "nothing");
    }

    #[test]
    fn the_confirmation_names_the_surfaces_in_reading_order() {
        assert_eq!(list(&[]), "");
        assert_eq!(list(&["Temporary files"]), "Temporary files");
        assert_eq!(list(&["a", "b"]), "a and b");
        assert_eq!(list(&["a", "b", "c"]), "a, b and c");
    }

    #[test]
    fn counts_read_like_quantities() {
        assert_eq!(count(0), "0");
        assert_eq!(count(999), "999");
        assert_eq!(count(1000), "1,000");
        assert_eq!(count(1_234_567), "1,234,567");
        assert_eq!(plural(1, "file", "files"), "1 file");
        assert_eq!(plural(2, "file", "files"), "2 files");
    }
}
