# Design

This file gives the core ideas, the design standards, and the conventions of the UI: visual design, interaction, accessibility, and motion. Write UI text as [WRITING.md](./WRITING.md#ui-text) describes. [ARCHITECTURE.md](./ARCHITECTURE.md#modules) says where UI code goes, and [OVERLAY.md](./OVERLAY.md) covers the crosshair itself.

The app is a precise tool for people who like to tune their settings. It is black and dark gray, compact, and sharp, its text is white and gray, and pink is its only accent. The settings window works like an editor: the profiles are on the left, the crosshair is on a pixel grid with rulers in the middle, and its properties are on the right. The app looks like itself: it copies neither another app nor the default look of Windows, and it has no theme of a game or a weapon.

When this file does not cover a case, copy the closest existing pattern in the app. If no pattern fits, follow the description above and the [Design principles](#design-principles), and name the new pattern in the change summary.

## Design principles

Design the interface as one system. Take every value from the theme, and judge every change against the full window. These principles tell you how to apply the rules and how to decide cases that the rules do not cover. If a principle and a rule conflict, obey the rule.

1. Crosshair first: The preview gets the most space and the strongest contrast. Everything else is quieter than the crosshair.
2. Technical, not decorative: Lines, numbers, and small pictures carry information. The rulers count real pixels, and a picture in a list shows the real crosshair. Do not add an ornament that only looks technical.
3. Everything in view: Show all properties at once, in short rows, so that the user never searches in tabs or folds. Hide only what has no effect, such as the values of a part that is off.
4. Geometric harmony: Derive each inset, radius, and proportion from adjacent elements. A part inside another one has a smaller radius.
5. Optical precision: Align to perceived edges and visual weight, not to bounding boxes. Align adjacent text on one baseline. Balance icon size and stroke against adjacent text.
6. System-wide consistency: Use one spacing scale, type scale, set of color roles, and set of radii. A one-off value is a defect. Give a role the same appearance and behavior everywhere.
7. Interaction craftsmanship: Show clear cause and effect. Give feedback immediately and in proportion to the action.
8. Quality control: Inspect each change at the real window size and in a 2× screenshot, and complete the [Design checklist](#design-checklist).

Each component extends the system. Do not optimize one component at the cost of the full window.

## Theme

- Take every value from `src/settings_window/theme.rs`: colors, fonts, text sizes, sizes, and radii. The space between elements takes the rem steps of GPUI. Do not write another literal value in a component.
- Name each theme value by its role, such as `text_muted` or `accent_surface`, never by its look, such as `pink`.
- Add a theme value only when parts share it or a rule needs it. A value that only one module uses is a named constant in that module.
- When a color is near its contrast minimum, a comment on it gives the minimum that it keeps.

## Design standards

These standards give the scales of the theme and the states of every component. The [UI conventions](#ui-conventions) say where to use each one.

### Type

- The font is Geist, which the executable contains, so the app looks the same on every computer. The weights are Regular for text, and Medium for a heading and the value of a number.
- `TEXT_BODY` is for almost everything, `TEXT_SMALL` for the status strip, a tooltip, and the keys of a shortcut, and `TEXT_TINY` only for the numbers of the rulers.
- All digits have the same width, so that a number does not move while it changes.
- The rem is 16 pixels times the text size of Windows, and every length is in rems, so the whole window follows the text size. Only lines and marks of 1 to 4 pixels are in pixels.
- Make hierarchy with the weight and the color step, not with more sizes.

### Color roles

- Surfaces: `window_background` for the window, `field` for a value that the user can change, `field_fill` for the part of a number up to its value, and `menu_background` for a menu and a tooltip.
- Rows: `row_hover`, `row_selected`, and `row_pressed`, each one step lighter.
- Lines: `separator` between the parts of the window, `field_border` around a field, and `menu_border` around a menu.
- Accent: `accent` for a switch that is on, the bar at a selected row, and the number that the user changes. `accent_surface` for the fill of that number, and for selected text.
- Text: `text` for content and for what is selected, `text_muted` for a label and for what is not selected, `text_low` for a unit and a detail, and `text_on_accent_surface` for a unit on the accent.
- `viewport`: the backgrounds behind the preview, each with the colors of its grid and a mark that is readable on it.
- Every text color keeps 4.5:1 against each surface that it sits on. Do not put `text_low` on `accent_surface`.

### Spacing, size, and shape

- Space with the rem steps of GPUI: 1 for 4 pixels, 1.5 for 6, 2 for 8, and 3 for 12. The edges of a pane use `PANE_PADDING`, and the space between two properties is `PROPERTY_GAP`.
- `CONTROL_HEIGHT` is the height of a field and a button in the properties, `PANE_ROW_HEIGHT` of a row in the profile pane, and `PROFILE_ROW_HEIGHT` of a profile. Each target is at least 24 by 24 pixels.
- Use `RADIUS` for a field and a button, `RADIUS_SMALL` for a part inside them, and `RADIUS_MENU` for a menu. Rows, panes, and the viewport have square corners. Nothing is a circle or a pill.
- Separate parts with a line of 1 pixel. Do not put a part on a card. Only a part that lies over another one has a shadow: a menu and a tooltip.

### States

Every interactive building block shows each state that applies to it, in the same way everywhere.

- Rest: `field` with `field_border` for a field, `field_border` alone for an option, and no fill for a row and an icon button.
- Hover: `field_border_hover` for a field, and `row_hover` for a row. A row that is not selected gets the color `text`.
- Keyboard focus: a ring in `text`, as [Controls](#controls) says.
- Selected: `row_selected` with a bar in `accent` at the left edge for a row, and `option_selected` with `option_selected_border` for an option. Both get the color `text`.
- Active: `accent` around the field that the user drags or types into, with `accent_surface` as its fill.
- On: `accent` in the frame and the block of the switch, with the block on the right.
- Disabled: `INACTIVE_OPACITY` or `text_low`, and a text that says why, in the tooltip or in the row of the menu. It takes no input.
- Warning and error: a `notice` with the warning icon, or `toned_text` next to the part. The icon is pink and the text is white, because the app has no second accent.

### Responsive layout

- The window has a title bar and 3 parts: the profile pane, the viewport with the status strip, and the property pane.
- From `WIDE_LAYOUT_MIN_WIDTH`, they stand side by side. Below it, the viewport stands above the properties.
- The window is at least 560 by 560 pixels times the text size of Windows, but never larger than the monitor allows. The profiles and the properties scroll, and the viewport stays in view.
- The status strip hides the monitor, then the zoom, when it is too narrow for them.
- Test each change at the minimum size, at the default size, at a wide size, and at 150% and 200% text size of Windows. No text may clip or overlap, and nothing may scroll sideways.
- Truncate a long name in one line, and give the full name in a tooltip.

### Navigation and interaction

- Tab and Shift+Tab move through the controls in visual order. The focus shows only after a key press, and the content scrolls to keep it in view.
- Ctrl+Z undoes and Ctrl+Y or Ctrl+Shift+Z redoes, except in a text field. One drag is one step.
- An action never depends on hover alone. A tooltip only explains, and the same action has a visible control.
- An icon-only button names its action in its tooltip.
- A pointer gesture has a control that does the same: the color area has the hue strip, the presets, and the field for a color code, and each number that the user drags also takes typed digits and the arrow keys.
- The tray menu moves with the arrows, Home, and End, selects with Enter or Space, and closes with Escape.

## UI conventions

### Color

- Pink is the only accent. It marks what is on, what is selected, what the user changes at the moment, and what needs attention. Do not use it for decoration, and do not add another accent.
- The colors of the crosshair appear only in the preview, the thumbnails, the swatches, and the color picker. A thumbnail shows each part in its own color, so that the user recognizes a crosshair in a list. It leaves out the outline and the opacity, and lightens a color that is too dark for the list.

### Layout

- The title bar has the name of the app with its menu, Undo and Redo, Enabled, and the window buttons. Its free space moves the window.
- The profile pane shows each profile as a row with the picture of its crosshair. The selected row has the "…" menu. The shortcuts, Start with Windows, Import, and Export are at the bottom, because they belong to no profile.
- The viewport shows the crosshair in the center of a grid with one cell for each pixel. The rulers count the pixels from the center of the crosshair, and mark the part that it covers. While the user changes a length, the viewport measures it.
- The status strip shows the background of the viewport, the size of the crosshair, the zoom, and the monitor.
- The property pane has a section for the bars, the dot, and the position, in this order. Each property is a row with its label on the left and its control on the right, and all controls start on one line.
- A section with a switch shows only its heading and the switch while it is off.
- The outline is a group at the end of the section of its part, below a line and with its own switch, because each part has its own outline.
- The window opens with a ratio of 11:6 and a square grid. The property pane takes the rest of the width within its limits, so that the grid stays square in other sizes.
- A form opens where the user started it: Rename and Delete in the row of the profile, and Import and Export above their buttons. Never open a dialog.

### Controls

- A number is a field. A drag to the left or right changes it, a click starts typing, and an arrow key moves it by 1, or by 10 with Shift. Page Up and Page Down move it by a tenth of its range, and Home and End to its limits. The fill of the field shows where the value is in its range.
- Reset appears next to the label of a number that differs from its default, on hover or keyboard focus. "Reset crosshair" in the menu of the profile does the same for all values.
- A choice with up to 4 options shows each option as a button, with a picture when a picture says more than the word. A choice with more options is a select.
- A color is a field with a swatch and the color code. The swatch opens the color picker below the field. The opacity is a number in the next row.
- A select opens on Enter, Space, or an arrow. Arrows, Home, and End move in its menu, Enter selects, and Escape closes it.
- A shortcut shows its keys. A click on them records others.
- The ring of the keyboard focus is `FOCUS_RING_WIDTH` wide and never moves the control. It stands around a control, and inside a row or a part of a field. Show it only after the user pressed a key. A field that the user types into shows its caret instead.
- An edit applies to the crosshair at once and saves itself, so no Save button exists. Undo takes an edit back.
- Ask for a confirmation only before Delete, because Undo does not bring a profile back.
- A notice says what happened and what the user can do. The result of an action is a line in its form.

## Native UI

The user must never see UI that looks like a default Windows dialog or control. Everything must look designed as part of the app.

- The app draws its own title bar. Mark its free space as the drag area and its buttons as window control areas, so that Windows keeps snap layouts and the resize edges.
- Build every control from the building blocks in `src/settings_window/`. Do not use native controls.
- The main process draws the tray menu with GDI, because GPUI would load the graphics libraries, as [OVERLAY.md](./OVERLAY.md#two-processes) says. It takes its colors, sizes, and font from the theme, and looks like the profile pane: a row with the picture of the crosshair for each profile.
- Only these native surfaces are allowed: the tray icon with its tooltip, file dialogs, and a message box when the app or the settings window cannot start.

## Building blocks

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

- `src/settings_window/mod.rs`: the window, its layout, its open menu, and the state that it shows.
- `src/settings_window/connection.rs`: the messages to and from the main process.
- `src/settings_window/theme.rs`: the colors and the sizes, also for the tray menu.
- `src/settings_window/assets.rs`: the font Geist, the icons of Lucide, and the pictures of the shapes and the bars, from `assets/`.
- `src/settings_window/keyboard.rs`: `Control`, the base of every interactive building block, with keyboard focus, the focus ring, the scroll position that keeps the focus visible, and the role and name for screen readers.
- `src/settings_window/controls/`: `button`, `primary_button`, `icon_button`, `disabled_icon_button`, `switch`, `option_button` in an `options_row`, `select_field`, `with_menu` for a control that opens a menu, `selection_bar`, `pointer_area` for a part that follows a drag, `row` for a label with its control, `wide_row` for one with a control at the right edge, `heading`, `subheading` for a group in a section, `swatch`, `notice`, `muted_text`, `toned_text`, `scroll_indicator`, and `text_tooltip`.
- `src/settings_window/title_bar.rs`: the menu of the app, Undo, Redo, Enabled, and the window buttons.
- `src/settings_window/profile_pane.rs`: the rows of the profiles with their menu, and Start with Windows.
- `src/settings_window/profile_forms.rs`: the forms that rename, delete, import, and export profiles.
- `src/settings_window/shortcuts.rs`: the rows of the shortcuts, with the recorder of each one.
- `src/settings_window/viewport.rs`: the grid with the preview and the rulers, and the status strip.
- `src/settings_window/measurement.rs`: the length that the viewport measures while the user changes it.
- `src/settings_window/picture.rs`: the pictures of the viewport and the profiles, which it draws again only after a change.
- `src/settings_window/notices.rs`: the notices above the viewport.
- `src/settings_window/sections.rs`: the sections of the bars and the dot, with the outline of each.
- `src/settings_window/position.rs`: the section of the position, with the selection of the monitor.
- `src/settings_window/value_field.rs`: the fields of a number and of a color code, with drag, arrow keys, and typing.
- `src/settings_window/color_picker.rs`: the field of a color, and its picker with the color area, the hue strip, and the presets.
- `src/settings_window/text_field.rs`: a field for one line of text, such as the name of a profile.
- `src/settings_window/fields.rs`: the numbers and colors of the crosshair, with their labels, ranges, and units.
- `src/main_process/windows/tray_menu.rs`: the tray menu, with Enabled, the profiles below their label, Start with Windows, Open settings, and Exit.
- `src/canvas.rs`: the filled, rounded, and cut areas that the tray menu draws without a graphics library.

## Honest UI

- The preview shows the exact pixels that the overlay shows, from the same renderer and at the same scale. The status strip gives the size and the zoom.
- Enabled shows whether the crosshair is on the monitor, also when a shortcut or the tray menu changed it.
- When Windows refuses a shortcut, say so next to it.
- When the selected monitor is not connected, say where the crosshair is.

## Accessibility

- Give all text a contrast ratio of at least 4.5:1 against its background. A disabled control is the only exception.
- Give meaningful indicators, such as the focus ring, an icon, and the accent, a contrast ratio of at least 3:1 against their background.
- The fill of a control may have less contrast, because its text or icon names it.
- Do not rely on color alone. Pair semantic color with text, an icon, or another cue.
- Make every action available from the keyboard. Keep a visible focus indicator, and keep the focus order the same as the visual order.
- Give each control a role and a name, so that a screen reader can read it.
- Keep every target at least 24 by 24 pixels, or that far from the next target.
- Give lengths in rems, so that they follow the text size of Windows.

## Motion

- Change states at once, with no transition. A hover, a press, a selection, and a menu that opens are instant, because the user repeats them many times.
- Nothing moves on its own, so the window draws only after an event.

## Design checklist

Review the full window, then each component in each state, at the real window size and then in a 2× screenshot.

- [ ] The window looks like a precise tool, the crosshair stands out most, and every part reads as one system.
- [ ] All values come from the theme module. A new pattern has a name and a reason.
- [ ] The change follows the [UI conventions](#ui-conventions). Edges share axes, and adjacent text shares a baseline.
- [ ] The preview, Enabled, and the notices show the real state of the main process.
- [ ] Each interactive part shows its [States](#states), and text, spacing, and sizes follow the [Design standards](#design-standards).
- [ ] Contrast meets [Accessibility](#accessibility), and no meaning depends on color alone.
- [ ] The layout holds at the minimum, default, and wide sizes, and at 200% text size of Windows.
- [ ] Every action works from the keyboard with visible focus, and each control has a role and a name.
- [ ] Nothing moves on its own. Each element has a function.
