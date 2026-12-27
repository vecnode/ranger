//! Scout: one evidence workspace with four tabs.
//!
//! The tabs share one search and one selection model, and each table opens its evidence in
//! the page below it. The detailed views predate the tab strip; the strip is the new
//! navigation and leaves their tests and their actions untouched.

use egui::{Align, Layout};

use crate::{Action, ScoutTab, Ui, look, widgets};

impl Ui {
    /// The Scout page with its four evidence tabs.
    pub(crate) fn scout(&mut self, ui: &mut egui::Ui, world: &crate::World, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            for tab in ScoutTab::ALL {
                if widgets::chip(ui, self.scout_tab == tab, tab.label()).clicked() {
                    self.scout_tab = tab;
                    self.search.clear();
                }
            }
            if self.scout_tab != ScoutTab::Changes {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::search_field(
                        ui,
                        &mut self.search,
                        match self.scout_tab {
                            ScoutTab::Processes => "Filter processes…",
                            ScoutTab::Startup => "Filter startup items…",
                            ScoutTab::Network => "Filter listeners…",
                            ScoutTab::Changes => "Filter changes…",
                        },
                        230.0,
                    );
                });
            }
        });
        ui.add_space(10.0);
        let palette = look::palette(ui);
        ui.visuals_mut().selection.bg_fill = palette.accent_bg;
        ui.visuals_mut().selection.stroke.color = palette.accent;
        match self.scout_tab {
            ScoutTab::Processes => {
                let exists = self
                    .selected_process
                    .is_some_and(|pid| world.processes().iter().any(|process| process.pid == pid));
                if !exists {
                    self.selected_process = world
                        .processes()
                        .iter()
                        .find(|process| process.exe.is_some())
                        .or_else(|| world.processes().first())
                        .map(|process| process.pid);
                }
            }
            ScoutTab::Startup => {
                let snapshot = world.snapshot();
                let exists = self.selected_autorun.as_deref().is_some_and(|id| {
                    snapshot.is_some_and(|snapshot| snapshot.autoruns.iter().any(|item| item.id == id))
                });
                if !exists {
                    self.selected_autorun = snapshot
                        .and_then(|snapshot| snapshot.autoruns.first())
                        .map(|autorun| autorun.id.clone());
                }
            }
            ScoutTab::Network | ScoutTab::Changes => {}
        }
        match self.scout_tab {
            ScoutTab::Processes => self.processes(ui, world),
            ScoutTab::Startup => self.startup(ui, world, actions),
            ScoutTab::Network => self.listeners(ui, world),
            ScoutTab::Changes => self.changes(ui, world, actions),
        }
    }
}
