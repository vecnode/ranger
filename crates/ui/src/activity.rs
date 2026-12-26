//! Activity: the record of what happened, the quarantine and the reports.
//!
//! The underlying cards are the ones that existed in Actions and Report. The page groups
//! them under one record destination so a person finds both the history and the way to
//! take it with them.

use crate::{Action, Ui};

impl Ui {
    /// The Activity page: quarantine, journal and reports.
    pub(crate) fn activity(&mut self, ui: &mut egui::Ui, world: &crate::World, actions: &mut Vec<Action>) {
        crate::act::view(ui, world, &mut self.purge_ask, actions);
        ui.add_space(14.0);
        self.report(ui, world, actions);
    }
}
