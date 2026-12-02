use super::content::{ContentKind, LiveContent};
use super::*;
use crate::resolution::MeasurementUnit;
use crate::selection::{WandSelection, WandSettings};

pub(super) struct WandState {
    pub(super) selection: WandSelection,
    pub(super) drawing: bool,
    position: (f64, f64),
    drag: Option<(egui::Pos2, (f64, f64), egui::PointerButton)>,
}

impl PaintApp {
    pub(super) fn wand_settings(&self) -> WandSettings {
        WandSettings {
            tolerance: self.tolerance,
            flood: self.flood_mode,
            alpha: self.alpha_mode,
            composite: self.sample_composite,
            mode: self.selection_mode,
        }
    }

    pub(super) fn begin_wand(
        &mut self,
        press: egui::Pos2,
        button: egui::PointerButton,
        rect: egui::Rect,
        ctx: &egui::Context,
    ) {
        self.finish_stroke();
        let modifiers = ctx.input(|i| {
            i.events
                .iter()
                .find_map(|event| match event {
                    egui::Event::PointerButton {
                        pos,
                        button: pressed_button,
                        pressed: true,
                        modifiers,
                    } if *pos == press && *pressed_button == button => Some(*modifiers),
                    _ => None,
                })
                .unwrap_or(i.modifiers)
        });
        let position = (press - rect.min) / self.zoom;
        let position = (f64::from(position.x), f64::from(position.y));
        self.content = Some(LiveContent::wand(
            self.editor().document.clone(),
            WandState {
                drawing: true,
                position,
                selection: WandSelection::new(
                    (position.0.floor() as i32, position.1.floor() as i32),
                    self.wand_settings(),
                    button == egui::PointerButton::Secondary,
                    modifiers.ctrl || modifiers.command,
                    modifiers.alt,
                    modifiers.shift,
                ),
                drag: Some((press, position, button)),
            },
            ctx.cumulative_frame_nr(),
        ));
        self.preview_content();
    }

    pub(super) fn wand_canvas(&mut self, ui: &egui::Ui, rect: egui::Rect, editing: bool) -> bool {
        let Some(mut content) = self.content.take() else {
            return false;
        };
        let ContentKind::Wand(state) = &mut content.kind else {
            self.content = Some(content);
            return false;
        };
        let seed = rect.min
            + egui::vec2(
                state.selection.point.0 as f32 + 0.5,
                state.selection.point.1 as f32 + 0.5,
            ) * self.zoom;
        // The original places its move nub 25 screen pixels diagonally from
        // the seed, independent of image zoom. Both the seed and nub can drag.
        let nub = seed + egui::Vec2::splat(25. / 2.0_f32.sqrt());
        let painter = ui.painter();
        let origin = egui::Rect::from_center_size(seed, egui::vec2(5., 5.));
        let handle = egui::Rect::from_center_size(nub, egui::vec2(14., 14.));
        for r in [origin, handle] {
            painter.rect_filled(r, 0., egui::Color32::WHITE);
            painter.rect_stroke(r, 0., (1., egui::Color32::BLACK), egui::StrokeKind::Inside);
        }
        for axis in [
            egui::vec2(1., 0.),
            egui::vec2(-1., 0.),
            egui::vec2(0., 1.),
            egui::vec2(0., -1.),
        ] {
            let end = nub + axis * 5.;
            let side = egui::vec2(-axis.y, axis.x) * 2.;
            let stroke = (1., egui::Color32::BLACK);
            painter.line_segment([nub, end], stroke);
            for offset in [side, -side] {
                painter.line_segment([end - axis * 2. + offset, end], stroke);
            }
        }
        let hit = |p| origin.expand(3.).contains(p) || handle.expand(3.).contains(p);
        let available = editing && !egui::Popup::is_any_open(ui.ctx());
        let on_canvas_layer = ui.rect_contains_pointer(ui.clip_rect());
        if available && on_canvas_layer && ui.input(|i| i.pointer.hover_pos().is_some_and(hit)) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        }
        if available
            && on_canvas_layer
            && content.press_frame != ui.ctx().cumulative_frame_nr()
            && let Some((p, button)) = pointer_press(ui.ctx())
            && ui.clip_rect().contains(p)
            && hit(p)
        {
            content.press_frame = ui.ctx().cumulative_frame_nr();
            state.drag = Some((p, state.position, button));
            ui.ctx().memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
        }
        let captured = state.drag.is_some();
        let mut changed = false;
        if available && let Some((press, start, button)) = state.drag {
            if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                let delta = (p - press) / self.zoom;
                state.position = (start.0 + f64::from(delta.x), start.1 + f64::from(delta.y));
                let next = (
                    state.position.0.floor() as i32,
                    state.position.1.floor() as i32,
                );
                changed = next != state.selection.point;
                state.selection.point = next;
            }
            if !ui.input(|i| i.pointer.button_down(button)) {
                state.drag = None;
                state.drawing = false;
            }
        }
        self.content = Some(content);
        if changed {
            self.preview_content();
        }
        captured
    }

    pub(super) fn selection_options_ui(&mut self, ui: &mut egui::Ui) {
        if self.tool != Tool::RectangleSelect {
            return;
        }
        let response = egui::ComboBox::from_id_salt("selection_draw_mode")
            .width(112.)
            .selected_text(format!("     {}", self.selection_options.mode.name()))
            .show_ui(ui, |ui| {
                for mode in SelectionDrawMode::ALL {
                    ui.selectable_value(&mut self.selection_options.mode, mode, mode.name());
                }
            });
        let rect = egui::Rect::from_center_size(
            response.response.rect.left_center() + egui::vec2(11., 0.),
            egui::vec2(16., 16.),
        );
        crate::icons::paint(
            ui.painter(),
            rect,
            match self.selection_options.mode {
                SelectionDrawMode::Normal => crate::icons::Icon::RectangleSelect,
                SelectionDrawMode::FixedRatio => crate::icons::Icon::SelectionRatio,
                SelectionDrawMode::FixedSize => crate::icons::Icon::SelectionSize,
            },
            true,
        );
        if self.selection_options.mode != SelectionDrawMode::Normal {
            ui.label("Width:");
            ui.add(
                egui::DragValue::new(&mut self.selection_options.width)
                    .range(0.001..=1e6)
                    .speed(1.),
            );
            ui.label("Height:");
            ui.add(
                egui::DragValue::new(&mut self.selection_options.height)
                    .range(0.001..=1e6)
                    .speed(1.),
            );
            if super::workspace::icon(ui, "swap-colors", "Swap width and height", false, true)
                .clicked()
            {
                std::mem::swap(
                    &mut self.selection_options.width,
                    &mut self.selection_options.height,
                );
            }
            if self.selection_options.mode == SelectionDrawMode::FixedSize {
                egui::ComboBox::from_id_salt("selection_units")
                    .selected_text(self.selection_options.units.name())
                    .show_ui(ui, |ui| {
                        for unit in MeasurementUnit::ALL {
                            ui.selectable_value(
                                &mut self.selection_options.units,
                                unit,
                                unit.name(),
                            );
                        }
                    });
            }
        }
    }
    pub(super) fn finish_selection(&mut self, stroke: &Stroke) {
        let fixed = stroke.tool == Tool::RectangleSelect
            && stroke.selection_options.mode == SelectionDrawMode::FixedSize;
        let moved = stroke.points.len() > 1;
        let quick = stroke.began.elapsed().as_secs_f64() <= 0.050;
        let empty = self
            .editor()
            .document
            .selection
            .as_ref()
            .is_none_or(|m| m.iter().all(|&p| p == 0));
        let replace = stroke.selection_mode == SelectionMode::Replace;
        if replace
            && ((!fixed && (!moved || quick))
                || empty
                || fixed && self.editor().document.selection == stroke.before.selection)
        {
            self.editor_mut().document.selection = None;
        } else if !replace && !fixed && !moved {
            self.editor_mut().document.selection =
                if stroke.selection_mode == SelectionMode::Intersect && empty {
                    None
                } else {
                    stroke.before.selection.clone()
                };
        } else if empty {
            self.editor_mut().document.selection = None;
        }
    }
}
