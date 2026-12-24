# Writing

These rules apply to all text in the project: UI text, notifications, errors, logs, comments, commits, pull requests, issues, release notes, and documents. They are based on ASD-STE100 Simplified Technical English. Other documents add rules for one kind of text:

- Names and comments in code: [CODE.md](./CODE.md)
- Commits, pull requests, and issues: [GIT.md](./GIT.md)

## Shorten every text

Verbose text is a defect. After you write a text, read it again and ask: "Can I say this with fewer words?" If yes, rewrite it and ask again. Stop when each word is necessary.

- Remove words that repeat the label, the heading, or the context. Under the heading "Preview", write "46 × 46 px", not "The size of the crosshair is 46 × 46 px".
- Remove filler: "please", "simply", "just", "currently", "successfully", "in order to", "at this time", "note that", and "make sure to".
- Remove a sentence that tells the reader what they already know or can see.
- Use one sentence when one sentence is enough, and a label when a label is enough.
- Use the shorter word with the same meaning: "use", not "make use of", and "can", not "is able to".

Remove words, not information. A short text that loses a term, a number, or a cause that the reader needs is wrong.

## Tone

Write like a precise, friendly expert who respects the reader's time.

- Be precise, not dumbed down. Name the exact problem with the correct term: "The selected monitor is not connected", not "Something went wrong with your screen".
- Be simple. A new user must understand the text without help. Explain a term only when the user must act on it.
- Be friendly. Use a calm, direct voice. Say what happened and what to do. Do not blame, apologize, joke, or alarm.
- Keep the exact value, limit, format, or setting name that an advanced user needs. A new user can skip it, but must not need it to understand the text.
- Write to the user as "you" only when the text tells the user to do something or is about their own settings.

## Words

- Use the [Glossary](#glossary) term for each concept that it names. Each term has one meaning, and each meaning has one term.
- Do not use a word that the glossary lists after "Not:" for that meaning, even when Windows or a crate uses it.
- When a text needs a concept that the glossary does not name, add the term to the glossary in the same change.
- Give an action the glossary verb in every place: the button, the menu item, the dialog, the progress label, the notification, the error, the log, and the comment.
- Use common words. Write "use", not "utilize", "start", not "initiate", and "help", not "facilitate".
- Use a word only as one part of speech. Do not use a noun as a verb, such as "to profile a crosshair".
- Use a verb to say what something does. Write "check the name", not "perform a check of the name".
- Do not use phrasal verbs, such as "set up", "carry out", or "find out", unless the glossary names them, such as "Turn on". Write "configure", "do", or "find".
- Do not use slang, idioms, jokes, or figures of speech.
- Do not use vague words, such as "stuff", "things", "various", "some", "handle", "deal with", or "etc.". Name the items.
- Keep a noun cluster to 3 words at most. Write "the opacity of the outline", not "the bar outline opacity value".

## Sentences

- Write one idea in each sentence.
- Keep an instruction to 20 words at most, and a description to 25 words at most.
- Use the active voice. Write "Another app uses this shortcut", not "This shortcut is used by another app".
- Use the simple present, the simple past, or the simple future. Do not use "-ing" forms as verbs, except in progress labels such as "Saving…".
- Keep "the", "a", and "this". Only labels, headings, and button text may drop them.
- Do not use contractions or exclamation marks. Use US spelling, such as "canceled".
- Write a number with digits and its unit, such as "10 px" or "500 ms".
- Do not use semicolons, em dashes, or parentheses for a second idea. Write a second sentence.

## Capitalization

Use sentence case by default: capitalize only the first word and the words that are always capitalized. Keep every name in its own case.

Kinds of text:

- Use sentence case for UI text: buttons, menu items, headings, labels, descriptions, tooltips, notifications, placeholders, and options, such as "Show crosshair" and "Next profile".
- Use sentence case for document headings, commit messages, and the titles of pull requests and issues, such as "Add the shortcut for the next profile".
- Start each sentence of a comment or a document with a capital letter. When a sentence starts with a code name, keep the case of the name.
- Write log messages in lowercase, except names such as Windows and GPUI, as in "could not add the tray icon".

Words:

- Capitalize a glossary term only at the start of a label or sentence, as in "Profiles" and "Delete profile". Keep the capitals of a term that the glossary writes with one, such as On and Off.
- Keep the capitals of proper nouns, such as product, service, and brand names: Deadeye, Windows, GPUI, and Zed. A proper noun keeps its capitals in a sentence-case label, as in "Start with Windows".
- Write acronyms and initialisms in capitals, such as ID and JSON. Write units in their standard case, such as px, ms, and MiB. [CODE.md](./CODE.md#naming) gives the case of acronyms in code names.
- Write user-provided text, such as the name of a profile, exactly as the user wrote it.
- Write a key as Windows names it, such as Ctrl, Shift, Alt, and Win, and join the keys of a shortcut with "+".
- Write code names, file names, and technical values in their exact case, such as `gap_px`, `settings.json`, and `AGENTS.md`.

## Instructions

An instruction tells the reader to do something, such as a recovery step in an error or a step in a document.

- Start the instruction with a verb in the imperative, such as "Select another profile."
- Write one instruction in each sentence. Join two actions only when the reader must do them at the same time.
- Put a condition before its instruction: "If another app uses the shortcut, record another one."
- Write steps that must happen in order as a numbered list.
- Put a warning before the step that it applies to. Start it with the command, then give the reason: "Do not delete the file. It holds your profiles."

## Descriptions

A description tells the reader what something is or does, such as a setting description, a doc comment, or a pull request description.

- Put the most important information first.
- Write one topic in each paragraph, with at most 6 sentences.
- Use a list for 3 or more parallel items.
- Say what something does and why. Do not say how the code does it.

## UI text

UI text must be clear to a user who does not know how the app works, and precise enough for a power user. [DESIGN.md](./DESIGN.md) gives the rules for the UI.

- Name the thing that the user sees, not how the app does it. Write "Could not save the profile", not "The rename returned an error".
- Keep the exact detail that a power user needs to act: the size, the name of the profile, or the name of the setting.
- Do not show internal terms: function names, HRESULT codes, error text from code, or API names.
- Use a technical term only when it is in the glossary or when the user needs it to act.
- Keep labels to a few words and descriptions to one sentence.
- Start a button label or menu item with a verb. Name the object when the context does not make it clear.
- Name the main action of a dialog with a verb and an object, such as "Delete profile". Do not use "OK" or "Yes".
- Give an action the same words in the button, the progress label, and the result, such as "Delete profile", "Deleting…", and "Profile deleted". A menu item and the dialog that it opens use the same words.
- Write a loading label as "Loading" with the noun, such as "Loading profiles…".
- Use the ellipsis character "…" only at the end of a progress label, and never three periods. Do not use it in button labels, menu items, placeholders, examples, or truncation markers.
- Separate inline facts with " · ", and put ":" before a detail, such as "Monitor 1: 2560 × 1440". Do not use " - " as a dash. Write "and", not "&".
- Write tooltip text without a final period.

### Errors and notifications

- Write an error as "Could not" with a verb and the thing that failed, then the recovery, such as "Could not save the profile. Try again."
- Use the recovery phrases "Try again." and "Try again later.". Use a specific instruction when it helps more, such as "Record another shortcut."
- Give each notification a short title and one sentence.
- Title a result in the past tense, such as "Profile saved".
- Title a failure with the noun and "not" with the past participle, such as "Profile not saved".

## Logs

Logs are for developers and advanced users. They can be more technical than UI text. [ARCHITECTURE.md](./ARCHITECTURE.md#logging) says how to log, and [Capitalization](#capitalization) gives the case of log messages.

- Write a failure as "could not" with a verb and the thing, such as "could not add the tray icon". Write a result in the past tense, such as "imported the old settings".
- Keep the message short. Put details and technical terms, such as HRESULT codes and Rust error text, in fields.

## Documents

These rules apply to `AGENTS.md` and every file in `docs/`.

- Give rules, and point to the code for its details, as [CODE.md](./CODE.md#self-documenting-code) describes.
- State each rule once, in the document that owns its topic. Link to it from other documents instead of repeating it.
- Start with a `#` title and one paragraph that says what the document covers and links to related documents.
- Use `##` for sections and `###` for subsections. Do not use deeper headings.
- Use only paragraphs, lists, numbered lists for ordered steps, checklists, links, inline code, code blocks, and italics. Do not use tables, bold text, HTML, quotes, or callouts.
- Write files, paths, commands, code names, and values in inline code.
- Indent a nested list by 4 spaces.
- Start an editable list with the italic line that [AGENTS.md](../AGENTS.md#changing-the-documentation) gives.
- End the document with its checklist, named after the document, such as "Code checklist". Write each item as a short statement that is true when the change is correct.

## Glossary

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

Each entry gives a term and its meaning. The words after "Not:" must not name that meaning.

### App

- app: Deadeye. Not: application (in UI text), program, tool.
- main process: In code and documents only: the process that shows the crosshair and the tray icon while the app runs. Not: daemon, background process, server.
- settings window: The window in which the user changes the crosshair and the settings. In code, the settings process runs it. Not: config window, customization window, dialog.
- tray menu: The menu of the tray icon. Not: context menu, task menu.
- settings: The app options that are not part of a profile, such as the shortcuts. Not: config, preferences.
- Enabled: The switch that shows the crosshair on the monitor. Its shortcut is "Turn on or off". Not: Show in game, active, visible.
- shortcut: A key combination that runs an action from any app, such as Ctrl+Shift+X. Not: hotkey, keybind, keyboard shortcut.
- notice: A message in the window that the user should act on or know. Not: banner, alert, toast.
- monitor: A display that is connected to the computer. Not: screen, display (for the device).
- primary monitor: The monitor that Windows uses by default. Not: main monitor.
- scaling: The size setting that Windows has for each monitor, such as 150%. Not: DPI (in UI text), zoom.

### Crosshair

- crosshair: The bars and the dot that mark the center of the monitor. Not: reticle, cursor, sight.
- overlay: In code and documents only: the window that shows the crosshair above other windows. In UI text, write "crosshair". Not: HUD, layer.
- bars: The 4 lines around the center: top, bottom, left, and right. Not: lines, arms, cross.
- dot: The mark in the center. Not: point, center dot.
- length, thickness, and size: The length of a bar along its direction, the width of a bar or an outline across it, and the width of the dot, in pixels. Not: width (for a bar), diameter.
- gap: The distance from the center to the start of each bar. Not: offset (for the gap), spacing.
- outline: The border around the bars or the dot. Not: border, stroke, shadow.
- opacity: How much a part covers what is behind it, from 0% to 100%. Not: transparency, alpha (in UI text).
- side: Top, Bottom, Left, or Right, where the crosshair can have a bar. Not: arm, direction.
- direction: Straight or Angled bars. Angled bars are turned by 45° to the right around the center, and code still names them by their straight side: the top bar points to the top right. Not: rotation, orientation, diagonal.
- shape: Rounded or Sharp corners. The label in the settings window is "Corners". Not: style, corner radius (in UI text).
- offset: The distance of the crosshair from the center of the monitor, horizontal (X) and vertical (Y). Not: nudge.
- position: The monitor of the crosshair, its offset, and whether it follows the scaling. Not: placement, location.
- preview: The enlarged picture of the crosshair in the settings window. Not: demo, sample.
- viewport: In code and documents only: the area of the settings window that shows the preview on a grid. Not: canvas (for the area), stage.
- ruler: In code and documents only: the scale at an edge of the viewport, which counts the pixels from the center. Not: axis.
- zoom: How many times larger than on the monitor the preview is, such as 16×. Not: scale, magnification.
- background: The color behind the preview, which imitates a place in a game. Not: scene, backdrop.
- property: In code and documents only: a value of the crosshair that the user changes, with its row. Not: attribute, parameter.
- section: The properties of one part of the crosshair, such as Bars or Position. Not: panel, tab, accordion.
- thumbnail: In code and documents only: the small picture of a crosshair in a list of profiles, in the colors of its parts. Not: silhouette, icon (for a crosshair).
- profile: A saved crosshair with its position. Not: preset (for a profile), config, theme.
- preset: A built-in color in the color picker. Not: profile (for a preset), swatch.

### Actions

- Select: Mark an option, a profile, or a monitor. Not: choose, pick.
- Show and Hide: Make the crosshair visible or invisible. Not: enable, disable, toggle.
- Turn on and Turn off: Change a switch. The states are "On" and "Off". Not: enable, disable, toggle.
- Record: Read the next key combination as a shortcut. Not: bind, assign.
- Remove: Take a shortcut off its action. Not: delete (for a shortcut), clear.
- Move: Change the position of the crosshair. Not: nudge, shift.
- Center: Put the crosshair back in the center of the monitor. Not: reset (for the position).
- Save: Keep a profile or a setting in a file. Not: store, persist (in UI text).
- Undo and Redo: Take back an edit of the crosshair, or apply it again. Not: revert.
- Reset: Set a value, or the whole crosshair, back to its default. Not: clear, restore.
- Create: Make a new profile. Not: new (as a verb), make.
- Duplicate: Create a copy of a profile.
- Rename: Give a profile a new name. Not: change name, edit name.
- Delete: Permanently erase a profile. Not: erase, destroy, remove (for a profile).
- Export: Save profiles as JSON in a file or on the clipboard, so that the app can import them on any computer. Not: back up, share.
- Import: Add the profiles of an export. Not: load, restore.
- Copy and Paste: Move text through the clipboard, as Windows names it.
- Cancel: Close a form without a change.
- Dismiss: Hide a notice. Not: close (for a notice).
- Open: Show the settings window. Not: view, launch (for a window).
- Exit: Stop the app, as Windows tray menus name it. Not: quit, close (for the app).
- Check: Test something against a rule that the user sees. Use it in UI text. Not: validate, verify.
- validate: In code only: test input from the UI or a file against format rules before use. Never use it in UI text. Not: check (for input rules in code).

## Writing checklist

Check each text that the change adds or changes. If an item fails, rewrite the text.

- [ ] Each concept uses its glossary term, and no word after "Not:" names that meaning.
- [ ] A concept that the glossary does not name has a new glossary entry.
- [ ] Each action has the same verb in each place.
- [ ] No word has a more common alternative. No slang, idioms, vague words, or phrasal verbs that the glossary does not name.
- [ ] No noun cluster has more than 3 words.
- [ ] Each sentence has one idea, uses the active voice and a simple tense, and keeps its articles.
- [ ] Instructions have 20 words or fewer. Descriptions have 25 words or fewer.
- [ ] Conditions come before their instructions. The most important information comes first.
- [ ] No contractions, exclamation marks, parentheses for a second idea, semicolons, or em dashes. US spelling. Numbers as digits with units.
- [ ] Each text uses the case that [Capitalization](#capitalization) gives, and each name keeps its own case.
- [ ] You read the text again, and no word can go without the loss of a fact or of clarity.
- [ ] Each fact that the reader needs to act is still there, such as a name, a size, a limit, or a recovery step.
- [ ] The text is precise, simple, and friendly. It names the exact problem and does not blame, apologize, or alarm.
- [ ] UI text is clear to a new user, precise for an advanced user, and shows no internal terms.
- [ ] The text follows the rules for its kind: [UI text](#ui-text), [Logs](#logs), [Documents](#documents), [CODE.md](./CODE.md#comments), or [GIT.md](./GIT.md).
