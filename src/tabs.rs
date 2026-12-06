//! Material Design 3 Tabs Components
//!
//! # M3 Color Role Usage
//!
//! ## Primary Tabs (Filled Container)
//! - **surfaceContainer**: Tab bar background
//! - **primary**: Selected tab indicator (3dp height)
//! - **onSurface**: Selected tab text and icon
//! - **onSurfaceVariant**: Unselected tab text and icon
//! - **State layers**: onSurface @ 8% (hover), 12% (press) on selected; onSurfaceVariant @ 8%/12% on unselected
//!
//! ## Secondary Tabs (Transparent/Divider)
//! - **surface**: Tab bar background (or transparent)
//! - **primary**: Selected tab indicator (2dp height)
//! - **onSurface**: Selected tab text and icon
//! - **onSurfaceVariant**: Unselected tab text and icon
//! - **outlineVariant**: Bottom divider line
//! - **State layers**: Same as primary tabs
//!
//! ## Disabled State
//! - **onSurface @ 38%**: Disabled tab text and icon
//!
//! ## Dimensions
//! - **Height**: 48dp (text only), 72dp (with icons)
//! - **Indicator**: 3dp (primary), 2dp (secondary), 3dp top corner radius
//! - **Min touch target**: 48x48dp

use crate::get_global_color;
use egui::epaint::CornerRadius;
use egui::{self, Color32, FontId, Pos2, Rect, Response, Sense, Ui, Vec2, Widget};

/// Material Design tabs component.
///
/// Tabs organize content across different screens, data sets, and other interactions.
/// They allow users to navigate between related groups of content.
///
/// # Example
/// ```rust
/// use egui_material3::MaterialTabs;
///
/// # egui::__run_test_ui(|ui| {
/// let mut selected_tab = 0;
///
/// ui.add(MaterialTabs::primary(&mut selected_tab)
///     .tab("Home")
///     .tab("Profile")
///     .tab("Settings"));
/// # });
/// ```
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct MaterialTabs<'a> {
    /// Reference to the currently selected tab index
    selected: &'a mut usize,
    /// List of tab items
    tabs: Vec<TabItem>,
    /// Whether the tabs are enabled for interaction
    enabled: bool,
    /// Visual variant of the tabs (primary or secondary)
    variant: TabVariant,
    /// Optional salt for generating unique IDs
    id_salt: Option<String>,
    /// Optional custom height for the tab bar
    height: Option<f32>,
    /// If true, tabs are sized to content width (scrollable M3 variant)
    /// instead of dividing available width equally (fixed M3 variant).
    scrollable: bool,
    /// If true, use a compact height (32dp) for tight layouts.
    compact: bool,
    /// Optional explicit total width; overrides available_width() measurement.
    explicit_width: Option<f32>,
}

/// Individual tab item data.
pub struct TabItem {
    /// Display label for the tab
    label: String,
    /// Optional icon for the tab
    icon: Option<String>,
    /// Optional custom color (background, text)
    color: Option<(Color32, Color32)>,
}

/// Visual variants for tabs component.
#[derive(Clone, Copy, PartialEq)]
pub enum TabVariant {
    /// Primary tabs (filled background, more prominent)
    Primary,
    /// Secondary tabs (outlined style, less prominent)
    Secondary,
}

impl<'a> MaterialTabs<'a> {
    /// Create a new tabs component.
    ///
    /// # Arguments
    /// * `selected` - Mutable reference to the currently selected tab index
    /// * `variant` - Visual variant (Primary or Secondary)
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// let tabs = MaterialTabs::new(&mut tab_index, TabVariant::Primary);
    /// # });
    /// ```
    pub fn new(selected: &'a mut usize, variant: TabVariant) -> Self {
        Self {
            selected,
            tabs: Vec::new(),
            enabled: true,
            variant,
            id_salt: None,
            height: None,
            scrollable: false,
            compact: false,
            explicit_width: None,
        }
    }

    /// Create a primary tabs component.
    ///
    /// Primary tabs have a filled background and are more prominent.
    ///
    /// # Arguments
    /// * `selected` - Mutable reference to the currently selected tab index
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// let tabs = MaterialTabs::primary(&mut tab_index);
    /// # });
    /// ```
    pub fn primary(selected: &'a mut usize) -> Self {
        Self::new(selected, TabVariant::Primary)
    }

    /// Create a secondary tabs component.
    ///
    /// Secondary tabs have an outlined style and are less prominent than primary tabs.
    ///
    /// # Arguments
    /// * `selected` - Mutable reference to the currently selected tab index
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// let tabs = MaterialTabs::secondary(&mut tab_index);
    /// # });
    /// ```
    pub fn secondary(selected: &'a mut usize) -> Self {
        Self::new(selected, TabVariant::Secondary)
    }

    /// Add a tab with just a text label.
    ///
    /// # Arguments
    /// * `label` - Text label for the tab
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// ui.add(MaterialTabs::primary(&mut tab_index)
    ///     .tab("Home")
    ///     .tab("About"));
    /// # });
    /// ```
    pub fn tab(mut self, label: impl Into<String>) -> Self {
        self.tabs.push(TabItem {
            label: label.into(),
            icon: None,
            color: None,
        });
        self
    }

    /// Add a tab with both an icon and text label.
    ///
    /// # Arguments
    /// * `label` - Text label for the tab
    /// * `icon` - Icon identifier (e.g., "home", "person", "settings")
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// ui.add(MaterialTabs::primary(&mut tab_index)
    ///     .tab_with_icon("Home", "home")
    ///     .tab_with_icon("Profile", "person"));
    /// # });
    /// ```
    pub fn tab_with_icon(mut self, label: impl Into<String>, icon: impl Into<String>) -> Self {
        self.tabs.push(TabItem {
            label: label.into(),
            icon: Some(icon.into()),
            color: None,
        });
        self
    }

    /// Add a tab with custom background and text color.
    ///
    /// # Arguments
    /// * `label` - Text label for the tab
    /// * `bg_color` - Background color for the tab
    /// * `text_color` - Text color for the tab
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// ui.add(MaterialTabs::primary(&mut tab_index)
    ///     .tab_with_color("Red", egui::Color32::from_rgb(255, 0, 0), egui::Color32::WHITE)
    ///     .tab_with_color("Blue", egui::Color32::from_rgb(0, 0, 255), egui::Color32::WHITE));
    /// # });
    /// ```
    pub fn tab_with_color(
        mut self,
        label: impl Into<String>,
        bg_color: Color32,
        text_color: Color32,
    ) -> Self {
        self.tabs.push(TabItem {
            label: label.into(),
            icon: None,
            color: Some((bg_color, text_color)),
        });
        self
    }

    /// Set whether the tabs are enabled for interaction.
    ///
    /// # Arguments
    /// * `enabled` - `true` to enable tabs, `false` to disable
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// ui.add(MaterialTabs::primary(&mut tab_index)
    ///     .tab("Home")
    ///     .tab("Profile")
    ///     .tab("Settings")
    ///     .enabled(false));
    /// # });
    /// ```
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set an optional salt for generating unique IDs for the tabs.
    ///
    /// This is useful if you have multiple instances of tabs and want to avoid ID collisions.
    ///
    /// # Arguments
    /// * `salt` - Salt string to use in ID generation
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// ui.add(MaterialTabs::primary(&mut tab_index)
    ///     .tab("Home")
    ///     .tab("Profile")
    ///     .tab("Settings")
    ///     .id_salt("unique_salt"));
    /// # });
    /// ```
    pub fn id_salt(mut self, salt: impl Into<String>) -> Self {
        self.id_salt = Some(salt.into());
        self
    }

    /// Set a custom height for the tab bar.
    ///
    /// Default height is 48.0 for text-only tabs, 72.0 for tabs with icons.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Set an explicit total width for the tab bar.
    ///
    /// Use this when the available_width() in the current layout context
    /// does not reflect the true container width (e.g. inside cross-justified
    /// layouts where the ui rect is narrower than the window).
    pub fn width(mut self, width: f32) -> Self {
        // Store in the height field slot isn't available — add a dedicated field.
        // We repurpose the existing available_width measurement at render time.
        self.explicit_width = Some(width);
        self
    }

    /// Enable scrollable mode.
    ///
    /// In scrollable mode, each tab is sized to fit its content (label width
    /// plus horizontal padding) rather than dividing the available width
    /// equally. Per the M3 spec, use scrollable tabs when there are many
    /// tabs or the container is narrow.
    ///
    /// Wrap the widget in an `egui::ScrollArea::horizontal()` for proper
    /// overflow scrolling.
    ///
    /// # Example
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// let mut tab_index = 0;
    /// ui.add(MaterialTabs::primary(&mut tab_index)
    ///     .tab("Home")
    ///     .tab("Profile")
    ///     .scrollable());
    /// # });
    /// ```
    pub fn scrollable(mut self) -> Self {
        self.scrollable = true;
        self
    }

    /// Enable compact mode.
    ///
    /// Reduces the tab bar height to 32dp (from the standard 48dp) for
    /// use in tight layouts like embedded config editors or narrow windows.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
}

/// M3 tab height constants
const TAB_HEIGHT_TEXT_ONLY: f32 = 48.0;
const TAB_HEIGHT_WITH_ICON: f32 = 72.0;
/// M3 compact tab height constant — used by callers that need to allocate
/// an exact rect for the tab bar before rendering.
pub const TAB_HEIGHT_COMPACT: f32 = 32.0;
/// M3 indicator constants
const PRIMARY_INDICATOR_HEIGHT: f32 = 3.0;
const SECONDARY_INDICATOR_HEIGHT: f32 = 2.0;
const INDICATOR_TOP_ROUNDING: f32 = 3.0;
/// M3 divider
const DIVIDER_HEIGHT: f32 = 1.0;
/// M3 scrollable tab horizontal padding (each side)
const SCROLLABLE_TAB_PADDING: f32 = 24.0;
/// M3 minimum tab width for touch targets
const MIN_TAB_WIDTH: f32 = 48.0;
/// M3 tab labels use the titleSmall role (14sp/20dp).
const LABEL_FONT_SIZE: f32 = crate::theme::typography::TypeRole::TitleSmall.size();
/// M3 tab icons are 24dp.
const ICON_FONT_SIZE: f32 = 24.0;

impl<'a> Widget for MaterialTabs<'a> {
    fn ui(self, ui: &mut Ui) -> Response {
        let has_icons = self.tabs.iter().any(|t| t.icon.is_some());
        let tab_height = self.height.unwrap_or(if self.compact {
            TAB_HEIGHT_COMPACT
        } else if has_icons {
            TAB_HEIGHT_WITH_ICON
        } else {
            TAB_HEIGHT_TEXT_ONLY
        });
        let is_compact = self.compact || tab_height < 60.0;
        let (label_size, icon_size) = if is_compact {
            (11.5, 16.0)
        } else {
            (LABEL_FONT_SIZE, ICON_FONT_SIZE)
        };
        let label_font = FontId::proportional(label_size);
        let icon_font = FontId::proportional(icon_size);

        let available_width = self.explicit_width.unwrap_or_else(|| ui.available_width());

        // Compute per-tab widths: fixed (equal) or scrollable (content-sized)
        let tab_widths: Vec<f32> = if self.scrollable {
            self.tabs.iter().map(|tab| {
                let galley = ui.painter().layout_no_wrap(
                    tab.label.clone(),
                    label_font.clone(),
                    ui.visuals().text_color(),
                );
                (galley.size().x + SCROLLABLE_TAB_PADDING * 2.0).max(MIN_TAB_WIDTH)
            }).collect()
        } else {
            vec![available_width / self.tabs.len().max(1) as f32; self.tabs.len()]
        };

        let total_width: f32 = if self.scrollable {
            tab_widths.iter().sum()
        } else {
            available_width
        };

        let desired_size = Vec2::new(total_width, tab_height);
        let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::hover());

        // M3 Color Roles - Tabs
        let primary = get_global_color("primary"); // Selected tab indicator
        let surface_container = get_global_color("surfaceContainer"); // Primary tabs background
        let surface = get_global_color("surface"); // Secondary tabs background
        let on_surface = get_global_color("onSurface"); // Selected tab text/icon
        let on_surface_variant = get_global_color("onSurfaceVariant"); // Unselected tab text/icon
        let outline_variant = get_global_color("outlineVariant"); // Secondary tabs divider

        // Draw tab bar background based on variant.
        let bg_color = match self.variant {
            TabVariant::Primary => surface_container, // Filled container for primary tabs
            TabVariant::Secondary => surface,         // Surface background for secondary tabs
        };
        // Always fill the full available_width (or explicit_width) even if
        // the allocated rect is slightly narrower due to layout context.
        let bg_fill_w = if self.scrollable {
            rect.width().max(available_width)
        } else {
            available_width
        };
        let bg_rect = Rect::from_min_size(
            rect.min,
            Vec2::new(bg_fill_w, tab_height),
        );
        ui.painter().rect_filled(bg_rect, 0.0, bg_color);

        // Draw tabs
        let mut any_clicked = false;
        let mut current_x = rect.min.x;

        for (index, tab) in self.tabs.iter().enumerate() {
            let tab_width = tab_widths[index];
            let tab_rect = Rect::from_min_size(
                Pos2::new(current_x, rect.min.y),
                Vec2::new(tab_width, tab_height),
            );
            current_x += tab_width;

            // Create unique ID for each tab using optional salt, falling back to
            // the parent ui's own ID so multiple tab bars don't collide by default.
            let tab_id = if let Some(ref salt) = self.id_salt {
                egui::Id::new((salt, "tab", index))
            } else {
                ui.id().with(("tab", index))
            };

            let tab_response = ui.interact(tab_rect, tab_id, Sense::click());

            let is_selected = *self.selected == index;
            let is_hovered = tab_response.hovered();

            // Draw custom background if color is specified
            if let Some((bg_color, _)) = tab.color {
                ui.painter().rect_filled(tab_rect, 0.0, bg_color);
            }

            // M3 label colors per variant (or custom color if specified)
            let text_color = if let Some((_, text_color)) = tab.color {
                text_color
            } else {
                match self.variant {
                    TabVariant::Primary => {
                        if is_selected {
                            primary
                        } else {
                            on_surface_variant
                        }
                    }
                    TabVariant::Secondary => {
                        if is_selected {
                            on_surface
                        } else {
                            on_surface_variant
                        }
                    }
                }
            };

            // Apply disabled opacity
            let text_color = if self.enabled {
                text_color
            } else {
                text_color.linear_multiply(0.38)
            };

            // M3 state layer (hover and pressed overlay)
            if self.enabled {
                let state_layer_color = match self.variant {
                    TabVariant::Primary => primary,
                    TabVariant::Secondary => on_surface,
                };
                if tab_response.is_pointer_button_down_on() {
                    let press_color = state_layer_color.linear_multiply(0.10);
                    ui.painter().rect_filled(tab_rect, 0.0, press_color);
                } else if is_hovered {
                    let hover_color = state_layer_color.linear_multiply(0.08);
                    ui.painter().rect_filled(tab_rect, 0.0, hover_color);
                }
            }

            // Handle click
            if tab_response.clicked() && self.enabled {
                *self.selected = index;
                any_clicked = true;
            }

            // Layout and draw tab content
            if let Some(icon) = &tab.icon {
                // Icon + text layout: icon above label
                let (icon_y, label_y) = if is_compact {
                    (tab_rect.center().y - 6.5, tab_rect.center().y + 8.5)
                } else {
                    (tab_rect.center().y - 10.0, tab_rect.center().y + 12.0)
                };

                // Draw icon as text (emoji/unicode)
                ui.painter().text(
                    Pos2::new(tab_rect.center().x, icon_y),
                    egui::Align2::CENTER_CENTER,
                    icon,
                    icon_font.clone(),
                    text_color,
                );

                // Draw label text
                ui.painter().text(
                    Pos2::new(tab_rect.center().x, label_y),
                    egui::Align2::CENTER_CENTER,
                    &tab.label,
                    label_font.clone(),
                    text_color,
                );
            } else {
                // Text-only layout: centered
                ui.painter().text(
                    tab_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &tab.label,
                    label_font.clone(),
                    text_color,
                );
            }

            // Draw indicator for selected tab
            if is_selected && self.enabled {
                match self.variant {
                    TabVariant::Primary => {
                        // M3: indicator width matches label (or full tab in compact mode), top-rounded corners
                        let (indicator_x, indicator_w) = if is_compact {
                            (tab_rect.min.x, tab_width)
                        } else {
                            let galley = ui.painter().layout_no_wrap(
                                tab.label.clone(),
                                label_font.clone(),
                                text_color,
                            );
                            let label_width = (galley.size().x + 16.0).min(tab_width);
                            let indicator_x = tab_rect.center().x - label_width / 2.0;
                            (indicator_x, label_width)
                        };
                        let indicator_rect = Rect::from_min_size(
                            Pos2::new(indicator_x, tab_rect.max.y - PRIMARY_INDICATOR_HEIGHT),
                            Vec2::new(indicator_w, PRIMARY_INDICATOR_HEIGHT),
                        );
                        let rounding = CornerRadius {
                            nw: INDICATOR_TOP_ROUNDING as u8,
                            ne: INDICATOR_TOP_ROUNDING as u8,
                            sw: 0,
                            se: 0,
                        };
                        ui.painter().rect_filled(indicator_rect, rounding, primary);
                    }
                    TabVariant::Secondary => {
                        // M3: full tab width underline, primary color
                        let indicator_rect = Rect::from_min_size(
                            Pos2::new(tab_rect.min.x, tab_rect.max.y - SECONDARY_INDICATOR_HEIGHT),
                            Vec2::new(tab_width, SECONDARY_INDICATOR_HEIGHT),
                        );
                        ui.painter().rect_filled(indicator_rect, 0.0, primary);
                    }
                }
            }
        }

        // M3: Draw bottom divider for both variants
        let divider_rect = Rect::from_min_size(
            Pos2::new(rect.min.x, rect.max.y - DIVIDER_HEIGHT),
            Vec2::new(rect.width(), DIVIDER_HEIGHT),
        );
        ui.painter().rect_filled(divider_rect, 0.0, outline_variant);

        if any_clicked {
            response.mark_changed();
        }
        response
    }
}

/// Convenience function to create primary tabs.
///
/// Shorthand for `MaterialTabs::primary()`.
///
/// # Arguments
/// * `selected` - Mutable reference to the currently selected tab index
///
/// # Example
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// let mut tab_index = 0;
/// ui.add(tabs_primary(&mut tab_index)
///     .tab("Tab 1")
///     .tab("Tab 2"));
/// # });
/// ```
pub fn tabs_primary<'a>(selected: &'a mut usize) -> MaterialTabs<'a> {
    MaterialTabs::primary(selected)
}

/// Convenience function to create secondary tabs.
///
/// Shorthand for `MaterialTabs::secondary()`.
///
/// # Arguments
/// * `selected` - Mutable reference to the currently selected tab index
///
/// # Example
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// let mut tab_index = 0;
/// ui.add(tabs_secondary(&mut tab_index)
///     .tab("Tab 1")
///     .tab("Tab 2"));
/// # });
/// ```
pub fn tabs_secondary<'a>(selected: &'a mut usize) -> MaterialTabs<'a> {
    MaterialTabs::secondary(selected)
}
