use eframe::egui::{self, Response, Sense};

/// Shared controls used by the production panel UI and the headless UI tests.
pub fn float_button(ui: &mut egui::Ui, tooltip: &str) -> bool {
    ui.small_button("Float").on_hover_text(tooltip).clicked()
}

pub fn dock_button(ui: &mut egui::Ui) -> bool {
    ui.button("Dock").clicked()
}

pub fn tab_button(ui: &mut egui::Ui, title: &str, selected: bool) -> Response {
    ui.add(
        egui::Button::new(title)
            .selected(selected)
            .sense(Sense::click_and_drag()),
    )
}

/// Move a dragged tab to the hovered tab's index, accounting for removal shifting indices.
pub fn redock_tab<T: Copy + Eq>(tabs: &mut Vec<T>, tab: T) -> bool {
    if tabs.contains(&tab) {
        false
    } else {
        tabs.push(tab);
        true
    }
}

pub fn reorder_tab<T: Copy + Eq>(tabs: &mut Vec<T>, dragged: T, target: usize) -> bool {
    let Some(from) = tabs.iter().position(|tab| *tab == dragged) else {
        return false;
    };
    if tabs.is_empty() {
        return false;
    }
    let tab = tabs.remove(from);
    // target is the index of the tab under the pointer before removal. After
    // removing the dragged tab, that same index is the insertion point.
    let to = target.min(tabs.len());
    tabs.insert(to, tab);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn float_control_responds_to_click() {
        let mut floating = false;
        let mut harness = Harness::new_ui(|ui| {
            if float_button(ui, "Float this panel into its own window.") {
                floating = true;
            }
        });

        harness.get_by_label("Float").click();
        harness.run();
        drop(harness);
        assert!(floating);
    }

    #[test]
    fn dock_control_responds_to_click() {
        let mut floating = true;
        let mut harness = Harness::new_ui(|ui| {
            if dock_button(ui) {
                floating = false;
            }
        });

        harness.get_by_label("Dock").click();
        harness.run();
        drop(harness);
        assert!(!floating);
    }

    #[test]
    fn tab_control_selects_the_clicked_panel() {
        let mut active = "Takeoff Items";
        let mut harness = Harness::new_ui(|ui| {
            if tab_button(ui, "Takeoff Items", active == "Takeoff Items").clicked() {
                active = "Takeoff Items";
            }
            if tab_button(ui, "Properties", active == "Properties").clicked() {
                active = "Properties";
            }
        });

        harness.get_by_label("Properties").click();
        harness.run();
        drop(harness);
        assert_eq!(active, "Properties");
    }

    #[test]
    fn dragging_tabs_reorders_without_losing_either_panel() {
        let mut tabs = vec!["Takeoff Items", "Properties"];
        assert!(reorder_tab(&mut tabs, "Takeoff Items", 1));
        assert_eq!(tabs, vec!["Properties", "Takeoff Items"]);
        assert!(reorder_tab(&mut tabs, "Takeoff Items", 0));
        assert_eq!(tabs, vec!["Takeoff Items", "Properties"]);
        assert!(!reorder_tab(&mut tabs, "Missing", 0));
    }

    #[test]
    fn redocking_preserves_order_and_avoids_duplicates() {
        let mut docked = vec!["Takeoff Items"];
        assert!(redock_tab(&mut docked, "Properties"));
        assert!(!redock_tab(&mut docked, "Properties"));
        assert_eq!(docked, vec!["Takeoff Items", "Properties"]);
    }
}
