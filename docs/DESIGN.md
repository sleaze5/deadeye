# Design

This file gives the core ideas, the design standards, and the conventions of the UI: visual design, interaction, accessibility, and motion. Write UI text as [WRITING.md](./WRITING.md#ui-text) describes. [ARCHITECTURE.md](./ARCHITECTURE.md#modules) says where UI code goes, and [OVERLAY.md](./OVERLAY.md) covers the crosshair itself.

The app is a normal, friendly desktop app, dark and calm, with one pink accent. The crosshair is the largest thing in the window, and the controls beside it are large, round, and easy to hit. The app looks like itself: it copies neither another app nor the default look of Windows, and it has no theme of a game or a weapon.

When this file does not cover a case, copy the closest existing pattern in the app. If no pattern fits, follow the description above and the [Design principles](#design-principles), and name the new pattern in the change summary.

## Design principles

Design the interface as one system. Take every value from the theme, and judge every change against the full window. These principles tell you how to apply the rules and how to decide cases that the rules do not cover. If a principle and a rule conflict, obey the rule.

1. Crosshair first: The preview gets the most space and the strongest contrast. Everything else is quieter than the crosshair.
2. Plain over clever: Use controls that every user knows, with their usual look and place. Do not add decoration, a metaphor, or a technical ornament to look special.
3. One thing at a time: Show the values that the user edits, and fold the rest into one line that sums it up.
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

- The font is Onest, which the executable contains, so the app looks the same on every computer. The weights are Medium for text, SemiBold for the text of a control and a value, and Bold for the title.
- `TEXT_TITLE` is for the name of the profile or the page, `TEXT_HEADING` for an open section and a card, `TEXT_BODY` for everything else, and `TEXT_SMALL` for a tooltip and the name on a tile of the tray menu.
- The rem is 16 pixels times the text size of Windows, and every length is in rems, so the whole window follows the text size. No text is smaller than `TEXT_SMALL`, which is 13 pixels at 100%.
- Make hierarchy with the size step, the weight, and the color step, not with more sizes.

### Color roles

- Surfaces: `window_background` for the window, `surface` for a tile, a folded section, a card, and a menu, and `control` for a button, the track of a slider, and a tooltip.
- Accent: `accent` for a switch that is on, the filled part of a slider, the primary button, and the ring of the selected profile. `accent_surface` for a selected option.
- Text: `text` for content, `text_muted` for a label, a summary, and an icon that stands alone, and `text_on_accent` for text on the accent.
- Status: `warning` with `warning_surface` for a state to act on.
- `stage`: the backgrounds behind the preview, each with a text color that is readable on it.
- Every text color keeps 4.5:1 against each surface that it sits on. Do not put `text_muted` on `control_hover`.

### Spacing, size, and shape

- Space with the rem steps of GPUI: 1 for 4 pixels, 2 for 8, 3 for 12, 4 for 16, and 6 for 24. Use 2 between the parts of a group, and 4 or more between groups.
- `CONTROL_HEIGHT` is the height of a normal button, a field, and a menu row, and `LARGE_CONTROL_HEIGHT` of an option with a picture. Each target is at least 24 by 24 pixels, and most are 32 or more.
- Use `RADIUS_LARGE` for the stage, `RADIUS` for a card, a section, and an option, `RADIUS_SMALL` for a small part inside them, and a full circle for a round button, a swatch, a switch, and the thumb of a slider.
- Separate parts with space and a color step. Do not draw a border around a part. Only a part that lies over another one has a shadow: a menu, a tooltip, and the thumb of a slider or the color picker.

### States

Every interactive building block shows each state that applies to it, in the same way everywhere.

- Rest: `control`, `surface` for a tile, a section, and an option, or no fill for a caption button and an icon in the rail.
- Hover: the next lighter step, such as `control_hover` over `control`.
- Pressed: `control_pressed`.
- Keyboard focus: a ring in `text`, as [Controls](#controls) says.
- Selected: `accent_surface`. The selected profile also has a ring in `accent`, and a selected color a ring in `text`.
- On: `accent` in the track of the switch, with the thumb on the right.
- Disabled: `INACTIVE_OPACITY` and a text that says why, in the tooltip or in the row of the menu. It takes no input.
- Warning and error: a `notice` with the warning icon, or `toned_text` next to the part.

### Responsive layout

- The window has 3 parts: the rail with the profiles, the stage with the preview, and the inspector with the values.
- From `WIDE_LAYOUT_MIN_WIDTH`, they stand side by side. Below it, the stage stands above the inspector.
- The window is at least 480 by 560 pixels times the text size of Windows, but never larger than the monitor allows. The rail and the inspector scroll, and the stage stays in view.
- Test each change at the minimum size, at the default size, at a wide size, and at 150% and 200% text size of Windows. No text may clip or overlap, and nothing may scroll sideways.
- Truncate a long name in one line, and give the full name in a tooltip.

### Navigation and interaction

- Tab and Shift+Tab move through the controls in visual order. The focus shows only after a key press, and the content scrolls to keep it in view.
- Ctrl+Z undoes and Ctrl+Y or Ctrl+Shift+Z redoes, except in a text field. One drag is one step.
- An action never depends on hover alone. A tooltip only explains, and the same action has a visible control.
- An icon-only button names its action in its tooltip. A tile of the rail names its profile.
- A pointer gesture has a control that does the same: the color area has the hue strip, the presets, and the field for a color code, and each slider has a value that the user types.
- The tray menu moves with the arrows, Home, and End, selects with Enter or Space, and closes with Escape.

## UI conventions

### Color

- Pink is the accent of the app. It marks what is on, what is selected, and the one primary action of a form. Do not use it for decoration.
- Use the warning color only for a state that the user should act on or know.
- The colors of the crosshair appear only in the preview, the tiles of the profiles, the swatches, and the color picker.

### Layout

- The rail shows each profile as a tile with its crosshair, then the button that creates a profile. The shortcuts and the app settings are at its bottom, because the user rarely needs them.
- The stage shows only the crosshair, Undo and Redo, Show in game, and the backgrounds. An empty part of it moves the window.
- The inspector starts with the name of the profile and its "…" menu. The sections follow by how often the user needs them: Bars, Dot, Outline, and Position.
- One section is open at a time. A folded section shows its values in one line, such as "Off" or "Centered".
- A section with a switch shows only its heading and the switch while it is off.
- Shortcuts and app settings are pages that replace the sections. The stage stays, so that the user still sees the crosshair.
- A form, such as Rename or Import, is a card at the top of the inspector. Never open a dialog.

### Controls

- A number has its label on the left, its value on the right, and a slider below. The user can click the value to type it. Reset appears next to a value that differs from its default, on hover or keyboard focus. "Reset crosshair" in the menu does the same for all values.
- The horizontal and the vertical position each have a value, with a button for one pixel less and one for one pixel more.
- A choice with up to 4 options shows each option as a button, with a picture when a picture says more than the word. A choice with more options is a select.
- A color has a row of presets, and a pencil that opens the color picker below it.
- A select opens on Enter, Space, or an arrow. Arrows, Home, and End move in its menu, Enter selects, and Escape closes it.
- A slider moves by one step with an arrow, by a tenth of its range with Page Up and Page Down, and to its ends with Home and End.
- The ring of the keyboard focus stands `RING_GAP` away from the control and never moves it. Show it only after the user pressed a key.
- An edit applies to the crosshair at once and saves itself, so no Save button exists. Undo takes an edit back.
- Ask for a confirmation only before Delete, because Undo does not bring a profile back.
- A notice says what happened and what the user can do. The result of an action is a line in its form.

## Native UI

The user must never see UI that looks like a default Windows dialog or control. Everything must look designed as part of the app.

- The window has no title bar. The stage and the free space at the top are the drag area, and the minimize, maximize, and close buttons are in the top right corner. Mark them as window control areas, so that Windows keeps snap layouts and the resize edges.
- Build every control from the building blocks in `src/settings_window/`. Do not use native controls.
- The main process draws the tray menu with GDI, because GPUI would load the graphics libraries, as [OVERLAY.md](./OVERLAY.md#two-processes) says. It takes its colors, sizes, and font from the theme, and looks like the rail: a tile for each profile.
- Only these native surfaces are allowed: the tray icon with its tooltip, file dialogs, and a message box when the app or the settings window cannot start.

## Building blocks

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

- `src/settings_window/mod.rs`: the window, its layout, its pages, and the state that it shows.
- `src/settings_window/connection.rs`: the messages to and from the main process.
- `src/settings_window/theme.rs`: the colors and the sizes, also for the tray menu.
- `src/settings_window/assets.rs`: the font Onest and the icons of Lucide, from `assets/`.
- `src/settings_window/keyboard.rs`: `Control`, the base of every interactive building block, with keyboard focus, `focus_ring`, the scroll position that keeps the focus visible, and the role and name for screen readers.
- `src/settings_window/controls/`: `button`, `primary_button`, `icon_button`, `disabled_icon_button`, `switch`, `choice` for an option, `segmented` for a row of options, `select` and `menu_button` with their menu, `slider`, `pointer_area` for a part that follows a drag, `row` for a label with its control, `wide_row` for one with a control at the right edge, `card`, `title`, `heading`, `notice`, `toned_text`, `scroll_indicator`, and `text_tooltip`.
- `src/settings_window/rail.rs`: the tiles of the profiles, and the buttons of the pages.
- `src/settings_window/stage.rs`: the preview with Undo, Redo, Show in game, and the backgrounds.
- `src/settings_window/picture.rs`: the pictures of the stage and the tiles, which it draws again only after a change.
- `src/settings_window/caption_buttons.rs`: the minimize, maximize, and close buttons with the drag area next to them.
- `src/settings_window/sections.rs`: the sections of the bars, the dot, the outline, and the position.
- `src/settings_window/pages.rs`: the page of the app, the selection of the monitor, and the notices.
- `src/settings_window/shortcuts.rs`: the page of the shortcuts, with the recorder of each one.
- `src/settings_window/profile_panel.rs`: the name of the profile, its menu, and the forms.
- `src/settings_window/color_picker.rs`: the presets, the color area, the hue strip, and the color code.
- `src/settings_window/text_field.rs`: a field for one line of text, such as the name of a profile.
- `src/settings_window/value_field.rs`: the value of a number or a color that the user types.
- `src/settings_window/fields.rs`: the numbers and colors of the crosshair, with their labels, ranges, and units.
- `src/main_process/windows/tray_menu.rs`: the tray menu, with Show in game, the profiles, Start with Windows, Open settings, and Exit.
- `src/canvas.rs`: the filled, rounded, and cut areas that the tray menu draws without a graphics library.

## Honest UI

- The preview shows the exact pixels that the overlay shows, from the same renderer and at the same scale. Its tooltip gives the size and how much it is enlarged.
- Show in game shows whether the crosshair is on the monitor, also when a shortcut or the tray menu changed it.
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

- [ ] The window looks like a normal app, the crosshair stands out most, and every part reads as one system.
- [ ] All values come from the theme module. A new pattern has a name and a reason.
- [ ] The change follows the [UI conventions](#ui-conventions). Edges share axes, and adjacent text shares a baseline.
- [ ] The preview, Show in game, and the notices show the real state of the main process.
- [ ] Each interactive part shows its [States](#states), and text, spacing, and sizes follow the [Design standards](#design-standards).
- [ ] Contrast meets [Accessibility](#accessibility), and no meaning depends on color alone.
- [ ] The layout holds at the minimum, default, and wide sizes, and at 200% text size of Windows.
- [ ] Every action works from the keyboard with visible focus, and each control has a role and a name.
- [ ] Nothing moves on its own. Each element has a function.
