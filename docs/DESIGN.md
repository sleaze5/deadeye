# Design

This file gives the core ideas, the design standards, and the conventions of the UI: visual design, interaction, accessibility, and motion. Write UI text as [WRITING.md](./WRITING.md#ui-text) describes. [ARCHITECTURE.md](./ARCHITECTURE.md#modules) says where UI code goes, and [OVERLAY.md](./OVERLAY.md) covers the crosshair itself.

The interface is compact, sharp, technical, dark, quiet, and native, inspired by Zed. It is the same design system as Sleaze's Mic Processor, with restrained colors, clear typography, compact spacing, and minimal animation.

When this file does not cover a case, copy the closest existing pattern in the app. If no pattern fits, follow the description above and the [Design principles](#design-principles), and name the new pattern in the change summary.

## Design principles

Design the interface as one system. Take every value from the theme, and judge every change against the full window. These principles tell you how to apply the rules and how to decide cases that the rules do not cover. If a principle and a rule conflict, obey the rule.

1. Geometric harmony: Derive each inset, border width, and proportion from adjacent elements, and use one radius for everything.
2. Optical precision: Align to perceived edges and visual weight, not to bounding boxes. Center asymmetric glyphs optically. Align adjacent text on one baseline. Balance icon size and stroke against adjacent text.
3. System-wide consistency: Use one spacing scale, type scale, set of color roles, elevation order, radius, and motion set. A one-off value is a defect. Give a role the same appearance and behavior everywhere.
4. Intentional microdetails: Hairlines, separators, icon stroke, focus borders, and interaction states are part of the design. Fix each small inconsistency, because they accumulate.
5. Desktop environmental harmony: Make the interface feel like a native Windows tool, with desktop density, window chrome, and pointer and keyboard conventions. Do not use web page patterns, such as hero sections, oversized cards, gradients, or glass surfaces.
6. Refinement over decoration: Give each element a function. Do not add gradients, glows, blur, decorative illustration, or decorative shadows. Make hierarchy with weight, color step, spacing, and grouping.
7. Interaction craftsmanship: Show clear cause and effect. Give feedback immediately and in proportion to the action.
8. Quality control: Inspect each change at the real window size and in a 2× screenshot, and complete the [Design checklist](#design-checklist).

Each component extends the system. Do not optimize one component at the cost of the full window.

## Theme

- Take every value from `src/settings_window/theme.rs`: colors, fonts, text sizes, spacing, radii, and borders. Do not write a literal value in a component.
- Name each theme value by its role, such as `text_muted` or `control_border`, never by its look, such as `gray`.
- Add a theme value only when parts share it or a rule needs it. A value that only one module uses is a named constant in that module.
- When a color is near its contrast minimum, a comment on it gives the minimum that it keeps.

## Design standards

These standards give the scales of the theme and the states of every component. The [UI conventions](#ui-conventions) say where to use each one.

### Type

- Titles: the app name and a card use `text_sm`, 0.875 rem.
- Content: a control, a label, and a fact use `text_xs`, 0.75 rem.
- The rem is 16 pixels times the text size of Windows, so every text follows it. No text is smaller than 0.75 rem, which is 12 pixels at 100%.
- Make hierarchy with the size step, the weight, and the color step, not with more sizes.
- Keep the line height at `LINE_HEIGHT`.

### Color roles

- Surfaces: `chrome` for the title bar, `window_background` for the window, `inset` for the track of a slider and a segmented control, `surface` for panels, `control` for controls, `panel_header` for title strips, and `overlay` for menus and tooltips.
- Preview: `preview_dark` and `preview_light`, only behind the crosshair in the preview.
- Interaction: `hover` for a hovered control, `selected` for a pressed or highlighted control, and `accent_fill` for the selected option.
- Text: `text` for content, `text_muted` for secondary text, and `text_faint` for exact technical facts and an inactive label.
- Boundaries: `border` for panels, `border_strong` for menus and tooltips, `control_border` for controls, and `focus_border` for the keyboard focus.
- Status: `accent` for on or active, and `warning` for a state to act on, each with its tint.
- Every text color keeps 4.5:1 against each surface that it sits on, also on `hover` and a status tint. Do not put `text_faint` on `selected`.
- `control_border` and `focus_border` keep 3:1 against their surface.

### Spacing and size

- Space with the rem steps of GPUI: 0.5 for 2 pixels, 1 for 4, 2 for 8, 3 for 12, and 4 for 16. Use 2 between the parts of a group, and 3 between cards and columns.
- `CONTROL_HEIGHT` is the height of a button, a select, a value field, and an icon button, and keeps them at least 24 by 24 pixels. `SEGMENT_HEIGHT` is the height of a segment, a switch, a toggle button, and a slider, which keep 24 pixels with the gap around them.

### States

Every interactive building block shows each state that applies to it, in the same way everywhere.

- Rest: `control` with `control_border`, `inset` behind segments, or no fill for an icon button and a menu row.
- Hover: the `hover` fill.
- Pressed: the `selected` fill.
- Keyboard focus: `focus_border` as the border, as [Controls](#controls) says.
- Selected: `accent_fill` with `text`, or a check in a menu. A selected option does not change on hover.
- On: the accent in the switch track, or in the border and text of a toggle button.
- Disabled: `INACTIVE_OPACITY` and a tooltip that says why. It takes no input.
- Warning and error: a `notice` with the warning icon and its recovery action, or `toned_text` next to the part.

### Responsive layout

- The window is at least 480 by 400 pixels. The content scrolls, and the title bar stays.
- The window has 3 columns from `THREE_COLUMN_MIN_WIDTH`, 2 from `TWO_COLUMN_MIN_WIDTH`, and else 1. The preview is always first, and with 2 or 3 columns it stays in view while the other cards scroll.
- Test each change at the minimum size, at the default size, at a wide size, and at 150% and 200% text size of Windows. No text may clip or overlap, and nothing may scroll sideways.
- Truncate a long name in one line instead of wrapping it into a control.

### Navigation and interaction

- Tab and Shift+Tab move through the controls in visual order. The focus shows only after a key press, and the content scrolls to keep it in view.
- Ctrl+Z undoes and Ctrl+Y or Ctrl+Shift+Z redoes, except in a text field. One drag is one step.
- An action never depends on hover alone. A tooltip only explains, and the same action has a visible control.
- An icon-only button names its action in its tooltip.
- A pointer gesture has a control that does the same: the color area has the hue strip, the presets, and the field for a color code, and each slider has a value that the user types.
- The tray menu moves with Up, Down, Home, and End, selects with Enter or Space, and closes with Escape.

## UI conventions

### Shape and space

- Use `RADIUS` for every corner. No other radius exists. The dot of the status and the icon of the dot are the only circles.
- Keep controls low and text tight, and give the saved space to the preview. Dense never means crowded.
- Separate parts with a border and a gap. Do not use shadows.
- Use the panel for every part: a title strip above its content. A panel without content is only its strip.

### Color

- Use the accent for the selected option and the active state. Do not use it for decoration.
- Use the warning color only for a state that the user should act on or know.
- The colors of the crosshair appear only in the preview, the swatches, and the color picker.

### Layout

- Put the profile first, because every other card changes the selected profile.
- Order the cards by how often the user needs them: the preview, the bars, the dot, the position, the shortcuts, and the app.
- Give the bars and the dot the same rows in the same order: the size, the opacity, the shape, and then the outline.
- When a part is off, hide its rows and keep its strip with the switch.

### Controls

- A number has a slider, a value that the user types, and Reset when it differs from its default. The offset has a button for one pixel in each direction instead of a slider.
- A choice with up to 4 options is a segmented control. A choice with more options is a select.
- A color has a swatch, which opens the color picker below it, and a field for its code.
- A select opens on Enter, Space, or an arrow. Arrows, Home, and End move in its menu, Enter selects, and Escape closes it.
- A slider moves by one step with an arrow, by a tenth of its range with Page Up and Page Down, and to its ends with Home and End.
- Show the keyboard focus by the color of the border alone. It never adds an outline or grows the control. Show the focus only after the user pressed a key.
- An edit applies to the crosshair at once and saves itself, so no Save button exists. Undo takes an edit back.
- Ask for a confirmation only before Delete, because Undo does not bring a profile back.
- A notice says what happened, and has a button for its recovery. The user can dismiss the result of an action.

## Native UI

The user must never see UI that looks like a default Windows dialog or control. Everything must look designed as part of the app.

- Draw the title bar in GPUI, with the app name, the status, and the window controls. Mark the drag area and the minimize, maximize, and close buttons as window control areas, so that Windows keeps snap layouts and the resize edges.
- Build every control from the building blocks in `src/settings_window/`. Do not use native controls.
- The main process draws the tray menu with GDI, because GPUI would load the graphics libraries, as [OVERLAY.md](./OVERLAY.md#two-processes) says. It takes its colors and sizes from the theme.
- Only these native surfaces are allowed: the tray icon with its tooltip, file dialogs, and a message box when the app or the settings window cannot start.

## Building blocks

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

- `src/settings_window/mod.rs`: the window, its columns, and the state that it shows.
- `src/settings_window/connection.rs`: the messages to and from the main process.
- `src/settings_window/theme.rs`: the colors and the sizes, also for the tray menu.
- `src/settings_window/icons.rs`: the glyphs of Segoe Fluent Icons, or Segoe MDL2 Assets on Windows 10.
- `src/settings_window/keyboard.rs`: `Control`, the base of every interactive building block, with keyboard focus, the focus border, the scroll position that keeps the focus visible, and the role and name for screen readers.
- `src/settings_window/controls/`: `Panel` with its title strip, as `card` and `profile_bar`, `row` for a label with its control, `button`, `disabled_button`, `icon_button`, `toggle_button`, `switch`, `segmented`, `select` with its menu, `slider`, `pointer_area` for a part that follows a drag, `scroll_indicator`, `badge`, `notice`, `toned_text`, and `text_tooltip`.
- `src/settings_window/title_bar.rs`: the title bar with the name and version of the app, the status of the crosshair, the drag area, and the window controls.
- `src/settings_window/text_field.rs`: a field for one line of text, such as the name of a profile.
- `src/settings_window/value_field.rs`: the value of a number or a color that the user types.
- `src/settings_window/fields.rs`: the numbers and colors of the crosshair, with their labels, ranges, and units.
- `src/settings_window/profile_panel.rs`: the selection of the profile, its actions, and their forms.
- `src/settings_window/preview.rs`: the crosshair as the monitor shows it, enlarged with sharp pixels, its size, Undo, Redo, Reset, and the switch of the crosshair.
- `src/settings_window/crosshair_cards.rs`: the cards of the bars and the dot.
- `src/settings_window/color_picker.rs`: the color area, the hue strip, and the presets.
- `src/settings_window/shortcuts.rs`: the recorder of each shortcut.
- `src/settings_window/cards.rs`: the cards of the position and the app, and the notices.
- `src/main_process/windows/tray_menu.rs`: the tray menu, with Show crosshair, the profiles, Start with Windows, Open settings, and Exit.

## Honest UI

- The preview shows the exact pixels that the overlay shows, from the same renderer and at the same scale. State how much it is enlarged.
- The status shows whether the crosshair is on the monitor, also when a shortcut or the tray menu changed it.
- When Windows refuses a shortcut, say so next to it.
- When the selected monitor is not connected, say where the crosshair is.

## Accessibility

- Give all text a contrast ratio of at least 4.5:1 against its background. A disabled control is the only exception.
- Give meaningful indicators, such as focus borders and control boundaries, a contrast ratio of at least 3:1 against their background.
- Do not rely on color alone. Pair semantic color with text, an icon, or another cue.
- Make every action available from the keyboard. Keep a visible focus indicator, and keep the focus order the same as the visual order.
- Give each control a role and a name, so that a screen reader can read it.
- Keep every target at least 24 by 24 pixels, or that far from the next target.
- Keep text at 0.75 rem or larger, so that it follows the text size of Windows.

## Motion

- Change states at once, with no transition. A hover, a press, a selection, and a menu that opens are instant, because the user repeats them many times.
- Nothing moves on its own, so the window draws only after an event.

## Design checklist

Review the full window, then each component in each state, at the real window size and then in a 2× screenshot.

- [ ] Each screen is compact, dark, quiet, and native, and reads as one system.
- [ ] All values come from the theme module. A new pattern has a name and a reason.
- [ ] The change follows the [UI conventions](#ui-conventions). Edges share axes, and adjacent text shares a baseline.
- [ ] The preview, the status, and the notices show the real state of the main process.
- [ ] Each interactive part shows its [States](#states), and text, spacing, and sizes follow the [Design standards](#design-standards).
- [ ] Contrast meets [Accessibility](#accessibility), and no meaning depends on color alone.
- [ ] The layout holds at the minimum, default, and wide sizes, and at 200% text size of Windows.
- [ ] Every action works from the keyboard with visible focus, and each control has a role and a name.
- [ ] Nothing moves on its own. Each element has a function.
