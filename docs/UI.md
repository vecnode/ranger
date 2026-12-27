# The interface

ranger draws with **app-core v0.8.0**: `vn-shell::chrome::Chrome` owns the top bar, rail,
page header, notice and theme switch; `vn-ui` owns the palette, type, widgets and icons.
What stays in this repository is the `Brand` in [`crates/ui/src/look.rs`](../crates/ui/src/look.rs)
(the name **ranger**, the sentence “Cleaner, checker and scout.”, the ember accent, the
mark inlay and the measured geometry) and the pages in `crates/ui/src`.

The design direction is a **tidy tool cabinet**: a few large jobs, one work surface per
job, and the same evidence vocabulary everywhere. The full proposal is
[`PLAN-REVAMP.md`](PLAN-REVAMP.md); the pictures are in
[`mockups/ranger-v2/`](mockups/ranger-v2/README.md).

## Two palettes, dark first

The window draws in the **Dark** palette or the **Light** one. The choice is made with the
chip at the right of the top bar, stored in `settings.json` in the data folder and read
back by the next launch. A new profile opens dark, as app-core 0.8 does; choosing light
pins the window to light even when the desktop changes.

`vn_ui::theme::apply` sets the egui theme preference as well as the visuals, so the system
theme cannot override the window. The native title bar is the one piece of chrome the
application does not paint; the theme message is sent again when the window is focused so
the caption follows on Windows.

Both palettes are held to the suite's contrast tests: every text pair clears 4.5:1 on the
surfaces it is drawn on, and a control boundary or scroll handle clears 3:1. A palette that
did not pass would not be offered.

## The rail

The rail is **264 points** wide and lists six destinations in three groups:

- **Tasks** — Home, Clean, Antivirus, Scout.
- **Records** — Activity: quarantine, journal and reports.
- **System** — Settings.

Home is the opening screen. Scout's four evidence views are **tabs inside Scout**:
Processes, Startup, Network and Changes. Antivirus has two tabs: Findings and Definitions
(the signature database, rule packs and keys). Rule packs are therefore still reachable,
but they no longer compete with the everyday jobs for space in the rail.

The page header is the shell's: its title and the sentence under it come from the `View`.
The header may carry a filter field on the older table views; Scout's page also carries a
filter field at the right of its tab row.

A rail badge is a fact, not a score:

| Destination | What the badge counts |
| --- | --- |
| Antivirus | Findings at **Attention** severity plus signature matches in the last snapshot |
| Scout | Processes the last poll or scan could see |
| Clean | Entries in the last dry run |
| Activity | Entries in quarantine |
| Home, Settings | No badge |

A row with no measurement yet has no number. Zero is shown only when the window actually
has a measured zero; the shell's own badge component decides whether to draw it.

## Page anatomy

- **Home** answers “where do I start?”. One measured status statement leads, with the
  last-check time, elevation scope, duration, collector count and the rule/signature
  count. Three measured figures summarise Clean, Antivirus and Scout; they are facts, not
  a second navigation — the rail is. The main column lists items that need attention —
  Attention findings and signature matches — with a single next step each. The right
  column says what was checked, what the process could not see without elevation, and why
  the check is not a real-time shield. A lower-priority pile of notices and information is
  named as such; it is never inflated into “things need a look”. A quiet result is set at
  18 points instead of the 24-point figure: only a count that needs a look leads large.
- There is no account. Where the interface has to name the privilege it ran with, it says
  **without elevation** or **with administrator rights**; the footer line that read
  “Standard account · data stays on this computer.” is gone. The privacy claim lives in
  Settings and in the rail's own footer, and the Home page does not repeat it.
- **Clean** shows the measured total, the allowed locations, their size and entry counts,
  the per-surface checkbox and an optional entry list. “Review selection” opens the
  confirmation; the review is the only step between a selection and removal. The right
  column explains the next steps and the guardrails. A dry run writes nothing.
  The summary says what is selected and, only when it differs, what the whole list holds;
  it does not append a dry-run disclaimer to the measured sentence. Entries and totals
  are computed once per dry run or per tick, not re-added on every frame.
- **Antivirus** shows the last check, an explicit **on-demand only** statement, the
  separated signature matches and the rule findings, with filters, search and a review
  dialog that carries the evidence, the likely benign explanation and the next step. The
  Definitions tab holds the local signature database and the pack/trust surface. The right
  column says what the check cannot do: no blocking before execution, no complete view
  without elevation, and no diagnosis of the computer from one file.
- **Scout** gives each evidence tab a filter and one selection model. Processes,
  Startup, Network and Changes each appear as a table with controls above it and the
  selected item's evidence below. The evidence uses the same order every time:
  subject, what fired or “no rule fired”, observed facts, likely benign explanation, next
  step. A missing collector stays a distinct unavailable state; it is never an empty list.
- **Activity** joins the quarantine list, its typed-`DELETE` confirmation (only for
  permanent deletion inside the quarantine), the recent journal and the report/export
  controls. Restore is a one-click verification and write-back; every act was journalled
  before it started.
- **Settings** is the existing preferences page: privacy and data folder, watching and
  polling, suppression, residency, elevation and the about card.

## Language and safety rules

- No health score, threat score, percentage or “Protected” shield. “Antivirus” is a job
  label, qualified on the page by “on-demand” and “without a real-time shield”.
- A scan with no findings says what was checked and that no rule fired. It is not a verdict
  that the computer is clean. An unavailable collector is not an empty result.
- Red is reserved for a signature match or an action that needs care; amber is a notice or
  attention finding; green is a completed operation or a verified journal chain.
- Every finding carries the rule or signature, the facts it fired on and a likely benign
  explanation. A signature match is a fact about a file, not a diagnosis.
- The action architecture, cleaning allowlist, quarantine, journal and elevation rules are
  unchanged. The interface only returns the same typed `Action`s.

## Type and geometry

The type scale is app-core's: page heading 21, section/page title 17 or 16, body 13.5,
body small 12.5, caption 12, micro 11, mono 11.5, figure 24 and figure small 18. The new
pages use caption (12) as the floor for meaning-bearing copy and reserve the shell's
micro label for the suite's own rail groups. The one deliberate exception is the quiet
control below: 10.5 points, about two points below the old button label.

## Controls on a dark surface

The app-core palette owns the buttons, including the raw egui ones. After the suite's
theme is applied, ranger points egui's own `weak_bg_fill` at the palette's surface steps:
`surface` at rest, `surface_2` under the pointer, `surface_3` while held or open, with
`border_2` / `accent_border` hairlines. The neutral grey that egui's built-in dark theme
uses is not part of app-core, and no button in the window should show it.

A control that lives on the top bar or inside a warning card is **quiet**: at rest it has
no fill or stroke and the text carries it; it takes `surface_2` on hover and `surface_3`
while held or open; its label is 10.5 points. The `Size` scan menu and the warning card's
`dismiss` are the two examples. The menu's profile rows use the same quiet treatment. A
quiet control is still a real button with a 24-point target and its text in the
accessibility tree.

The brand geometry is app-core's spacious set: a 264-point rail, a 58-point top bar, a
20-point content margin, a 6-point card radius, 4-point controls, a 1400 × 900 opening
window and a 980 × 740 minimum. The two-column page layouts stack below about 860–900
points of available width, so the minimum window scrolls vertically and never sideways.

The native shell owns the window; there is no webview and no JavaScript build step. The
HTML in `docs/mockups/` is design reference only and is not shipped in the binary.
