//! Material Design 3 Select/Dropdown Components
//!
//! # M3 Color Role Usage
//!
//! - **surfaceContainerHighest**: Filled select background
//! - **onSurface**: Select text, dropdown text
//! - **onSurfaceVariant**: Label text, supporting text
//! - **outline**: Outlined select border
//! - **primary**: Selected item indicator, focused state
//! - **secondaryContainer**: Selected item background in dropdown
//! - **onSecondaryContainer**: Selected item text
//! - **State layers**: onSurface @ 8% (hover), 12% (press)

use crate::theme::get_global_color;
use egui::{
    self, Color32, FontFamily, FontId, Key, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, Widget,
};
use std::borrow::Cow;

/// Material Design select/dropdown component.
///
/// Select components allow users to choose one option from a list.
/// They display the currently selected option in a text field-style input
/// and show all options in a dropdown menu when activated.
///
/// Supports Material Design 3 variants (filled and outlined), filtering,
/// validation, and comprehensive keyboard navigation.
///
/// # Example
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// let mut selected = Some(1);
///
/// ui.add(MaterialSelect::new(&mut selected)
///     .variant(SelectVariant::Outlined)
///     .label("Choose an option")
///     .option(0, "Option 1")
///     .option(1, "Option 2")
///     .option(2, "Option 3")
///     .helper_text("Select your preferred option"));
/// # });
/// ```
/// Visual variant of the select component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectVariant {
    /// Filled variant with background color
    #[default]
    Filled,
    /// Outlined variant with border
    Outlined,
}

/// Menu alignment options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuAlignment {
    /// Align menu to start edge
    #[default]
    Start,
    /// Align menu to end edge
    End,
}

#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct MaterialSelect<'a> {
    /// Reference to the currently selected option
    selected: &'a mut Option<usize>,
    /// List of available options
    options: Vec<SelectOption<'a>>,
    /// Placeholder text when no option is selected
    placeholder: Cow<'a, str>,
    /// Label text (floats above when focused or has content)
    label: Option<Cow<'a, str>>,
    /// Visual variant (filled or outlined)
    variant: SelectVariant,
    /// Whether the select is enabled for interaction
    enabled: bool,
    /// Fixed width of the select component
    width: Option<f32>,
    /// Error message to display below the select
    error_text: Option<Cow<'a, str>>,
    /// Helper text to display below the select
    helper_text: Option<Cow<'a, str>>,
    /// Icon to show at the start of the select field
    leading_icon: Option<Cow<'a, str>>,
    /// Icon to show at the end of the select field (overrides default dropdown arrow)
    trailing_icon: Option<Cow<'a, str>>,
    /// Whether to keep the dropdown open after selecting an option
    keep_open_on_select: bool,
    /// Enable filtering of options by typing
    enable_filter: bool,
    /// Enable search highlighting while typing
    enable_search: bool,
    /// Mark field as required
    required: bool,
    /// Independent menu width
    menu_width: Option<f32>,
    /// Maximum menu height
    menu_max_height: Option<f32>,
    /// Border radius for menu
    border_radius: Option<f32>,
    /// Menu alignment
    menu_alignment: MenuAlignment,
    /// Enable compact mode with minimal padding
    compact: bool,
}

/// Individual option in a select component.
#[derive(Clone)]
pub struct SelectOption<'a> {
    /// Unique identifier for this option
    value: usize,
    /// Display text for this option
    text: Cow<'a, str>,
}

impl<'a> MaterialSelect<'a> {
    /// Create a new select component.
    ///
    /// # Arguments
    /// * `selected` - Mutable reference to the currently selected option value
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// let select = MaterialSelect::new(&mut selection);
    /// # });
    /// ```
    pub fn new(selected: &'a mut Option<usize>) -> Self {
        Self {
            selected,
            options: Vec::new(),
            placeholder: Cow::Borrowed("Select an option"),
            label: None,
            variant: SelectVariant::default(),
            enabled: true,
            width: None,
            error_text: None,
            helper_text: None,
            leading_icon: None,
            trailing_icon: None,
            keep_open_on_select: false,
            enable_filter: false,
            enable_search: true,
            required: false,
            menu_width: None,
            menu_max_height: None,
            border_radius: None,
            menu_alignment: MenuAlignment::default(),
            compact: false,
        }
    }

    /// Add an option to the select component.
    ///
    /// # Arguments
    /// * `value` - Unique identifier for this option
    /// * `text` - Display text for this option
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .option(1, "First Option")
    ///     .option(2, "Second Option"));
    /// # });
    /// ```
    pub fn option(mut self, value: usize, text: impl Into<Cow<'a, str>>) -> Self {
        self.options.push(SelectOption {
            value,
            text: text.into(),
        });
        self
    }

    /// Set placeholder text shown when no option is selected.
    ///
    /// # Arguments
    /// * `placeholder` - The placeholder text to display
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .placeholder("Choose your option"));
    /// # });
    /// ```
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Set label text that floats above the field when focused or has content.
    ///
    /// # Arguments
    /// * `label` - The label text to display
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .label("Color"));
    /// # });
    /// ```
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set the visual variant of the select component.
    ///
    /// # Arguments
    /// * `variant` - The variant (Filled or Outlined)
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .variant(SelectVariant::Outlined));
    /// # });
    /// ```
    pub fn variant(mut self, variant: SelectVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Enable or disable the select component.
    ///
    /// # Arguments
    /// * `enabled` - Whether the select should be enabled (true) or disabled (false)
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .enabled(false)); // Disabled select
    /// # });
    /// ```
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set a fixed width for the select component.
    ///
    /// # Arguments
    /// * `width` - The width in pixels
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .width(300.0)); // Fixed width of 300 pixels
    /// # });
    /// ```
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Set error text to display below the select component.
    ///
    /// # Arguments
    /// * `text` - The error message text
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .error_text("This field is required")); // Error message
    /// # });
    /// ```
    pub fn error_text(mut self, text: impl Into<Cow<'a, str>>) -> Self {
        self.error_text = Some(text.into());
        self
    }

    /// Set helper text to display below the select component.
    ///
    /// # Arguments
    /// * `text` - The helper message text
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .helper_text("Select an option from the list")); // Helper text
    /// # });
    /// ```
    pub fn helper_text(mut self, text: impl Into<Cow<'a, str>>) -> Self {
        self.helper_text = Some(text.into());
        self
    }

    /// Set an icon to display at the start of the select field.
    ///
    /// # Arguments
    /// * `icon` - The icon identifier (e.g., "home", "settings")
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .leading_icon("settings")); // Gear icon on the left
    /// # });
    /// ```
    pub fn leading_icon(mut self, icon: impl Into<Cow<'a, str>>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    /// Set an icon to display at the end of the select field (overrides default dropdown arrow).
    ///
    /// # Arguments
    /// * `icon` - The icon identifier (e.g., "check", "close")
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .trailing_icon("check")); // Check icon on the right
    /// # });
    /// ```
    pub fn trailing_icon(mut self, icon: impl Into<Cow<'a, str>>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    /// Set whether to keep the dropdown open after selecting an option.
    ///
    /// # Arguments
    /// * `keep_open` - If true, the dropdown remains open after selection;
    ///   if false, it closes (default behavior)
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut selection = None;
    /// ui.add(MaterialSelect::new(&mut selection)
    ///     .keep_open_on_select(true)); // Dropdown stays open after selection
    /// # });
    /// ```
    pub fn keep_open_on_select(mut self, keep_open: bool) -> Self {
        self.keep_open_on_select = keep_open;
        self
    }

    /// Enable filtering of options by typing.
    ///
    /// # Arguments
    /// * `enable` - If true, allows filtering options by text input
    pub fn enable_filter(mut self, enable: bool) -> Self {
        self.enable_filter = enable;
        self
    }

    /// Enable search highlighting while typing.
    ///
    /// # Arguments
    /// * `enable` - If true, highlights matching options while typing
    pub fn enable_search(mut self, enable: bool) -> Self {
        self.enable_search = enable;
        self
    }

    /// Mark the field as required.
    ///
    /// # Arguments
    /// * `required` - If true, marks the field as required
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set independent menu width.
    ///
    /// # Arguments
    /// * `width` - The width of the menu in pixels
    pub fn menu_width(mut self, width: f32) -> Self {
        self.menu_width = Some(width);
        self
    }

    /// Set maximum menu height.
    ///
    /// # Arguments
    /// * `height` - The maximum height of the menu in pixels
    pub fn menu_max_height(mut self, height: f32) -> Self {
        self.menu_max_height = Some(height);
        self
    }

    /// Set border radius for menu.
    ///
    /// # Arguments
    /// * `radius` - The border radius in pixels
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.border_radius = Some(radius);
        self
    }

    /// Set menu alignment.
    ///
    /// # Arguments
    /// * `alignment` - The menu alignment (Start or End)
    pub fn menu_alignment(mut self, alignment: MenuAlignment) -> Self {
        self.menu_alignment = alignment;
        self
    }

    /// Make this a small/compact select field, suitable for tight configurations.
    #[inline]
    pub fn small(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Enable compact mode with minimal padding.
    ///
    /// Compact mode reduces vertical padding to create a smaller select component.
    /// Useful for inline selections, data tables, or space-constrained UIs.
    #[inline]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl<'a> Widget for MaterialSelect<'a> {
    fn ui(self, ui: &mut Ui) -> Response {
        // Default to filling the available column width so the dropdown is
        // consistent regardless of which tab it appears in.
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let height = if self.compact { 28.0_f32 } else { 44.0_f32 };
        let desired_size = Vec2::new(width, height);

        let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());

        // Use persistent state for dropdown open/close with global coordination
        let select_id = egui::Id::new((
            "select_widget",
            rect.min.x as i32,
            rect.min.y as i32,
            self.placeholder.as_ref(),
            self.label.as_deref(),
        ));
        let mut open = ui.memory(|mem| mem.data.get_temp::<bool>(select_id).unwrap_or(false));

        // Handle Escape key to close dropdown
        if open && ui.input(|i| i.key_pressed(Key::Escape)) {
            open = false;
            ui.memory_mut(|mem| mem.data.insert_temp(select_id, false));
        }

        // Global state to close other select menus
        let global_open_select_id = egui::Id::new("global_open_select");
        let current_open_select =
            ui.memory(|mem| mem.data.get_temp::<egui::Id>(global_open_select_id));

        if response.clicked() && self.enabled {
            if open {
                // Close this select
                open = false;
                ui.memory_mut(|mem| mem.data.remove::<egui::Id>(global_open_select_id));
            } else {
                // Close any other open select and open this one
                if let Some(other_id) = current_open_select {
                    if other_id != select_id {
                        ui.memory_mut(|mem| mem.data.insert_temp(other_id, false));
                    }
                }
                open = true;
                ui.memory_mut(|mem| mem.data.insert_temp(global_open_select_id, select_id));
            }
            ui.memory_mut(|mem| mem.data.insert_temp(select_id, open));
        }

        // Material Design colors
        let primary_color = get_global_color("primary");
        let surface = get_global_color("surface");
        let surface_container_highest = get_global_color("surfaceContainerHighest"); // MD3 filled select bg
        let on_surface = get_global_color("onSurface");
        let on_surface_variant = get_global_color("onSurfaceVariant");
        let outline = get_global_color("outline");
        let error_color = get_global_color("error");

        // Determine if we should show floating label
        let has_content = self.selected.is_some();
        let should_float_label = has_content || open || response.hovered();

        // Hide label if field is empty and not focused (placeholder will be shown instead)
        let should_show_label = self.label.is_some() && should_float_label;

        // Determine colors based on state
        let (bg_color, border_color, text_color) = if !self.enabled {
            (
                surface_container_highest.linear_multiply(0.38),
                outline.linear_multiply(0.38),
                on_surface.linear_multiply(0.38),
            )
        } else if self.error_text.is_some() {
            match self.variant {
                SelectVariant::Filled => (surface_container_highest, error_color, on_surface),
                SelectVariant::Outlined => (surface, error_color, on_surface),
            }
        } else if response.hovered() || open {
            match self.variant {
                SelectVariant::Filled => (surface_container_highest, primary_color, on_surface),
                SelectVariant::Outlined => (surface, primary_color, on_surface),
            }
        } else {
            match self.variant {
                SelectVariant::Filled => (surface_container_highest, outline, on_surface_variant),
                SelectVariant::Outlined => (surface, outline, on_surface_variant),
            }
        };

        let field_border_radius = self.border_radius.unwrap_or_else(|| {
            crate::theme::component_radius(crate::theme::ShapeComponent::Menu)
        });

        // Draw select field background
        match self.variant {
            SelectVariant::Filled => {
                let filled_cr = egui::CornerRadius {
                    nw: field_border_radius.round() as u8,
                    ne: field_border_radius.round() as u8,
                    sw: 0,
                    se: 0,
                };
                ui.painter().rect_filled(rect, filled_cr, bg_color);
                // Draw bottom border for filled variant
                if !self.enabled {
                    ui.painter().line_segment(
                        [
                            Pos2::new(rect.min.x, rect.max.y),
                            Pos2::new(rect.max.x, rect.max.y),
                        ],
                        Stroke::new(1.0_f32, border_color),
                    );
                } else {
                    ui.painter().line_segment(
                        [
                            Pos2::new(rect.min.x, rect.max.y),
                            Pos2::new(rect.max.x, rect.max.y),
                        ],
                        Stroke::new(
                            if open || response.hovered() { 2.0_f32 } else { 1.0_f32 },
                            border_color,
                        ),
                    );
                }
            }
            SelectVariant::Outlined => {
                ui.painter().rect_filled(rect, field_border_radius, bg_color);
                ui.painter().rect_stroke(
                    rect,
                    field_border_radius,
                    Stroke::new(
                        if open || response.hovered() { 2.0_f32 } else { 1.0_f32 },
                        border_color,
                    ),
                    egui::epaint::StrokeKind::Outside,
                );
            }
        }

        // Draw floating label if present and should be shown
        if should_show_label {
            let label_text = self.label.as_ref().unwrap();
            // M3 field labels:bodyLarge while resting, bodySmall once floated (the small
            // variant drops one step further).
            let label_font = if should_float_label {
                FontId::new(
                    if self.compact {
                        crate::theme::typography::TypeRole::LabelSmall.size()
                    } else {
                        crate::theme::typography::TypeRole::BodySmall.size()
                    },
                    FontFamily::Proportional,
                )
            } else {
                FontId::new(
                    if self.compact {
                        crate::theme::typography::TypeRole::BodyMedium.size()
                    } else {
                        crate::theme::typography::TypeRole::BodyLarge.size()
                    },
                    FontFamily::Proportional,
                )
            };

            let label_color = if !self.enabled {
                on_surface.linear_multiply(0.38)
            } else if self.error_text.is_some() {
                error_color
            } else if open {
                primary_color
            } else {
                on_surface_variant
            };

            let label_pos = if should_float_label {
                Pos2::new(rect.min.x + 12.0, rect.min.y + if self.compact { 2.0 } else { 5.0 })
            } else {
                Pos2::new(rect.min.x + 12.0, rect.center().y)
            };

            ui.painter().text(
                label_pos,
                egui::Align2::LEFT_TOP,
                label_text,
                label_font,
                label_color,
            );
        }

        // Draw selected text or placeholder
        let display_text = if let Some(selected_value) = *self.selected {
            self.options
                .iter()
                .find(|option| option.value == selected_value)
                .map(|option| option.text.as_ref())
                .unwrap_or(self.placeholder.as_ref())
        } else {
            self.placeholder.as_ref()
        };

        // Use consistent font styling for select field
        let select_font = FontId::new(
            if self.compact {
                crate::theme::typography::TypeRole::BodyMedium.size()
            } else {
                crate::theme::typography::TypeRole::BodyLarge.size()
            },
            FontFamily::Proportional,
        );
        let text_y_offset = if should_show_label && should_float_label {
            if self.compact { 6.0 } else { 9.0 }
        } else {
            0.0
        };
        let text_pos = Pos2::new(rect.min.x + 12.0, rect.center().y + text_y_offset);

        let display_color = if self.selected.is_none() {
            on_surface_variant.linear_multiply(0.6)
        } else {
            text_color
        };

        // Clip text to the space left of the arrow (arrow is at rect.max.x - 20,
        // with 8px gap between text and arrow). Use Truncate wrap mode so long
        // option names get "…" and never bleed over the chevron.
        let arrow_x = rect.max.x - 20.0;
        // Reserve 4px gap on each side of the arrow chevron (arrow_size/2 = 3.5,
        // so 8px total keeps text well clear of the icon).
        let text_max_w = (arrow_x - text_pos.x - 8.0).max(0.0);
        let mut job = egui::text::LayoutJob::simple_singleline(
            display_text.to_owned(),
            select_font.clone(),
            display_color,
        );
        job.wrap = egui::text::TextWrapping {
            max_width: text_max_w,
            max_rows: 1,
            break_anywhere: false,
            overflow_character: Some('…'),
        };
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(
            egui::pos2(text_pos.x, text_pos.y - galley.size().y / 2.0),
            galley,
            display_color,
        );

        // Draw dropdown arrow
        let arrow_center = Pos2::new(rect.max.x - 20.0, rect.center().y);
        let arrow_size = 7.0;

        if open {
            // Up arrow
            ui.painter().line_segment(
                [
                    Pos2::new(
                        arrow_center.x - arrow_size / 2.0,
                        arrow_center.y + arrow_size / 4.0,
                    ),
                    Pos2::new(arrow_center.x, arrow_center.y - arrow_size / 4.0),
                ],
                Stroke::new(2.0_f32, text_color),
            );
            ui.painter().line_segment(
                [
                    Pos2::new(arrow_center.x, arrow_center.y - arrow_size / 4.0),
                    Pos2::new(
                        arrow_center.x + arrow_size / 2.0,
                        arrow_center.y + arrow_size / 4.0,
                    ),
                ],
                Stroke::new(2.0_f32, text_color),
            );
        } else {
            // Down arrow
            ui.painter().line_segment(
                [
                    Pos2::new(
                        arrow_center.x - arrow_size / 2.0,
                        arrow_center.y - arrow_size / 4.0,
                    ),
                    Pos2::new(arrow_center.x, arrow_center.y + arrow_size / 4.0),
                ],
                Stroke::new(2.0_f32, text_color),
            );
            ui.painter().line_segment(
                [
                    Pos2::new(arrow_center.x, arrow_center.y + arrow_size / 4.0),
                    Pos2::new(
                        arrow_center.x + arrow_size / 2.0,
                        arrow_center.y - arrow_size / 4.0,
                    ),
                ],
                Stroke::new(2.0_f32, text_color),
            );
        }

        // Show dropdown if open - using Area for proper z-layering like menu component
        if open {
            // Calculate available space below and above using viewport for accurate detection
            // This ensures dropdown opens upward when select is at bottom of screen
            let viewport_rect = ui.ctx().content_rect();
            let available_space_below = viewport_rect.max.y - rect.max.y - 4.0;
            let available_space_above = rect.min.y - viewport_rect.min.y - 4.0;

            let item_min_height =
                crate::theme::spacing::interact_size(crate::theme::get_global_density()).x;
            let item_vertical_padding = 8.0_f32;
            let item_inset = 4.0_f32;

            // Dropdowns are menu surfaces: they follow the M3 menu shape role (and the
            // window rounding override), not a literal radius.
            let menu_border_radius = self.border_radius.unwrap_or_else(|| {
                crate::theme::component_radius(crate::theme::ShapeComponent::Menu)
            });

            // Generous vertical padding inside menu container so options don't crowd the top/bottom curved borders.
            let menu_v_padding = (menu_border_radius * 0.35).clamp(8.0, 16.0);
            let dropdown_padding = menu_v_padding * 2.0;
            let item_spacing = if menu_border_radius > 6.0 { 2.0_f32 } else { 0.0_f32 };

            // Pre-compute galleys for all options so we know their true heights.
            // This drives Area sizing and prevents clipping of wrapped text.
            let menu_width = self.menu_width.unwrap_or(width);
            let text_x_pad = 16.0_f32;
            let item_text_w_scroll = (menu_width - 8.0 - 32.0).max(0.0);
            let item_text_w_plain  = (menu_width - text_x_pad * 2.0).max(0.0);

            // We don't know yet whether we'll scroll, so measure at the narrower
            // (scroll) width — this slightly over-estimates height for the
            // non-scroll path but is always safe. Only the height is stored.
            let item_text_w = item_text_w_scroll.min(item_text_w_plain);
            let prebuilt: Vec<f32> = self.options.iter().map(|opt| {
                let galley = ui.painter().layout(
                    opt.text.to_string(),
                    select_font.clone(),
                    on_surface, // color doesn't affect layout metrics
                    item_text_w,
                );
                (galley.size().y + item_vertical_padding).max(item_min_height)
            }).collect();

            let total_content_h: f32 = prebuilt.iter().copied().sum::<f32>()
                + (self.options.len().saturating_sub(1) as f32 * item_spacing)
                + dropdown_padding;

            // M3: show 4.5 items *worth of height* when scrolling is needed.
            // Use the average item height so the peek cap adapts to wrapped items.
            let avg_item_h = if prebuilt.is_empty() {
                item_min_height
            } else {
                prebuilt.iter().copied().sum::<f32>() / prebuilt.len() as f32
            };

            // M3: show 4.5 items when there are more than 4 — the half-visible
            // item signals scrollability without needing a scrollbar.
            let effective_max_height = if let Some(max_h) = self.menu_max_height {
                max_h
            } else {
                // 4.5 items visible so the next item peeks out
                let peek_items = 4.5_f32;
                available_space_below.max(available_space_above).min(avg_item_h * peek_items + dropdown_padding)
            };

            // Scroll is needed when the full content is taller than the capped height.
            let scroll_needed = total_content_h > effective_max_height;

            let dropdown_height = if scroll_needed {
                total_content_h.min(effective_max_height)
            } else {
                total_content_h
            };

            // Decide whether to open below or above based on available space.
            let dropdown_y = if available_space_below >= dropdown_height
                || available_space_below >= available_space_above
            {
                rect.max.y + 4.0
            } else {
                rect.min.y - 4.0 - dropdown_height
            };

            // Uniform symmetrical corner radius for all option highlights (both selected and hovered).
            let item_radius = if menu_border_radius <= 0.0 {
                0.0_f32
            } else {
                (menu_border_radius - item_inset).clamp(0.0, 14.0)
            };

            let dropdown_pos = Pos2::new(rect.min.x, dropdown_y);
            let dropdown_size = Vec2::new(menu_width, dropdown_height);

            // M3: surfaceContainer for the dropdown background (elevated surface).
            let dropdown_bg_color = get_global_color("surfaceContainer");
            let secondary_container = get_global_color("secondaryContainer");
            let on_secondary_container = get_global_color("onSecondaryContainer");

            // Clone/copy data needed in the Area closure
            let ctx = ui.ctx().clone();
            let options = self.options;
            let selected = self.selected;
            let keep_open_on_select = self.keep_open_on_select;

            // Use Area widget for proper z-layering (like menu component)
            egui::Area::new(select_id.with("dropdown"))
                .fixed_pos(dropdown_pos)
                .order(egui::Order::Tooltip)
                .interactable(true)
                .show(&ctx, |ui| {
                    // Hard-constrain the Area to dropdown_size so item text
                    // never overflows the panel border.
                    ui.set_min_size(dropdown_size);
                    ui.set_max_size(dropdown_size);

                    let dropdown_rect = Rect::from_min_size(dropdown_pos, dropdown_size);

                    // Draw subtle elevation shadow
                    let shadow_color = Color32::from_rgba_premultiplied(0, 0, 0, 30);
                    ui.painter().rect_filled(
                        dropdown_rect.translate(Vec2::new(0.0, 2.0)),
                        menu_border_radius,
                        shadow_color,
                    );

                    // Draw dropdown background
                    ui.painter()
                        .rect_filled(dropdown_rect, menu_border_radius, dropdown_bg_color);

                    // Draw dropdown border
                    ui.painter().rect_stroke(
                        dropdown_rect,
                        menu_border_radius,
                        Stroke::new(1.0_f32, outline),
                        egui::epaint::StrokeKind::Outside,
                    );

                    // Render options with scrolling support
                    if scroll_needed {
                        let scroll_area_rect = Rect::from_min_size(
                            Pos2::new(dropdown_rect.min.x + item_inset, dropdown_rect.min.y + menu_v_padding),
                            Vec2::new(menu_width - item_inset * 2.0, dropdown_height - dropdown_padding),
                        );

                        ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_area_rect), |ui| {
                            egui::ScrollArea::vertical()
                                .max_height(dropdown_height - dropdown_padding)
                                .scroll_bar_visibility(
                                    egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                                )
                                .auto_shrink([false; 2])
                                .show(ui, |ui| {
                                    for (option, pre) in options.iter().zip(prebuilt.iter()) {
                                        let is_selected = *selected == Some(option.value);
                                        let text_color = if is_selected {
                                            on_secondary_container
                                        } else {
                                            on_surface
                                        };

                                        // Re-layout with the correct color for this item.
                                        let galley = ui.painter().layout(
                                            option.text.to_string(),
                                            select_font.clone(),
                                            text_color,
                                            item_text_w_scroll.max(0.0),
                                        );

                                        let text_height = galley.size().y;
                                        let option_height = *pre;

                                        let (option_rect, option_response) = ui.allocate_exact_size(
                                            Vec2::new(ui.available_width(), option_height),
                                            Sense::click(),
                                        );

                                        let option_bg_color = if is_selected {
                                            secondary_container
                                        } else if option_response.hovered() {
                                            ctx.request_repaint();
                                            Color32::from_rgba_unmultiplied(
                                                on_surface.r(),
                                                on_surface.g(),
                                                on_surface.b(),
                                                (crate::theme::state_layer::HOVER * 255.0) as u8,
                                            )
                                        } else {
                                            Color32::TRANSPARENT
                                        };

                                        if option_bg_color != Color32::TRANSPARENT {
                                            ui.painter().rect_filled(option_rect, item_radius, option_bg_color);
                                        }

                                        // Left-aligned text, vertically centered.
                                        let text_pos = Pos2::new(
                                            option_rect.min.x + text_x_pad - item_inset,
                                            option_rect.center().y - text_height / 2.0,
                                        );
                                        ui.painter().galley(text_pos, galley, text_color);

                                        if option_response.clicked() {
                                            *selected = Some(option.value);
                                            if !keep_open_on_select {
                                                open = false;
                                                ui.memory_mut(|mem| {
                                                    mem.data.insert_temp(select_id, open);
                                                    mem.data
                                                        .remove::<egui::Id>(global_open_select_id);
                                                });
                                            }
                                            response.mark_changed();
                                        }
                                    }
                                });
                        });
                    } else {
                        // Draw options without scrolling with top/bottom vertical breathing room
                        let mut current_y = dropdown_rect.min.y + menu_v_padding;

                        for (option, pre) in options.iter().zip(prebuilt.iter()) {
                            let is_selected = *selected == Some(option.value);
                            let text_color = if is_selected {
                                on_secondary_container
                            } else {
                                on_surface
                            };

                            // Re-layout with the correct color for this item.
                            let galley = ui.painter().layout(
                                option.text.to_string(),
                                select_font.clone(),
                                text_color,
                                item_text_w_plain,
                            );

                            let text_height = galley.size().y;
                            let option_height = *pre;

                            let option_rect = Rect::from_min_size(
                                Pos2::new(dropdown_rect.min.x + item_inset, current_y),
                                Vec2::new((menu_width - item_inset * 2.0).max(1.0), option_height),
                            );

                            let option_response = ui.interact(
                                option_rect,
                                egui::Id::new(("select_option", option.value, option.text.clone())),
                                Sense::click(),
                            );

                            let option_bg_color = if is_selected {
                                secondary_container
                            } else if option_response.hovered() {
                                ctx.request_repaint();
                                Color32::from_rgba_unmultiplied(
                                    on_surface.r(),
                                    on_surface.g(),
                                    on_surface.b(),
                                    (crate::theme::state_layer::HOVER * 255.0) as u8,
                                )
                            } else {
                                Color32::TRANSPARENT
                            };

                            if option_bg_color != Color32::TRANSPARENT {
                                ui.painter().rect_filled(option_rect, item_radius, option_bg_color);
                            }

                            if option_response.clicked() {
                                *selected = Some(option.value);
                                if !keep_open_on_select {
                                    open = false;
                                    ui.memory_mut(|mem| {
                                        mem.data.insert_temp(select_id, open);
                                        mem.data.remove::<egui::Id>(global_open_select_id);
                                    });
                                }
                                response.mark_changed();
                            }

                            // Paint text left-aligned, vertically centered. The
                            // 16dp text inset is measured from the panel edge, not
                            // the inset row, so both code paths line up.
                            let text_pos = Pos2::new(
                                option_rect.min.x + text_x_pad - item_inset,
                                option_rect.center().y - text_height / 2.0,
                            );
                            ui.painter().galley(text_pos, galley, text_color);

                            current_y += option_height + item_spacing;
                        }
                    }
                });
        }

        // Draw helper text or error text below the field
        if let Some(ref error) = self.error_text {
            let error_font = FontId::new(12.0, FontFamily::Proportional);
            let error_pos = Pos2::new(rect.min.x + 16.0, rect.max.y + 4.0);
            ui.painter().text(
                error_pos,
                egui::Align2::LEFT_TOP,
                error,
                error_font,
                error_color,
            );
        } else if let Some(ref helper) = self.helper_text {
            let helper_font = FontId::new(12.0, FontFamily::Proportional);
            let helper_pos = Pos2::new(rect.min.x + 16.0, rect.max.y + 4.0);
            ui.painter().text(
                helper_pos,
                egui::Align2::LEFT_TOP,
                helper,
                helper_font,
                on_surface_variant,
            );
        }

        response
    }
}

/// Convenience function to create a select component.
///
/// Shorthand for `MaterialSelect::new()`.
///
/// # Arguments
/// * `selected` - Mutable reference to the currently selected option value
///
/// # Example
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// let mut selection = Some(1);
/// ui.add(select(&mut selection)
///     .option(0, "Option 1")
///     .option(1, "Option 2"));
/// # });
/// ```
pub fn select<'a>(selected: &'a mut Option<usize>) -> MaterialSelect<'a> {
    MaterialSelect::new(selected)
}
