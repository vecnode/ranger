# ranger interface concept: cleaner, checker, scout

The approved design reference for the ranger interface, now implemented in the native
app; [`docs/UI.md`](../../UI.md) describes the window that ships. **This folder is not
product code, and it has not been wired to a real scan.** The figures, file names,
process IDs, sizes and dates are illustrative sample data. The built-in EICAR test-string
name is real; none of the surrounding numbers is a report from a machine.

The plan that goes with these screens is [`../../PLAN-REVAMP.md`](../../PLAN-REVAMP.md).

## Open it

For the complete interactive version, serve the repository root and open:

```text
http://127.0.0.1:8765/docs/mockups/ranger-v2/index.html
```

For example, from the repository root:

```sh
python -m http.server 8765 --bind 127.0.0.1
```

The page loads only local files: the stylesheet, script, the repository's Inter and
JetBrains Mono fonts, and ranger's existing mark. It makes no network request.

Use the server form above; that is the one these captures and checks used. Opening
`index.html` directly works in some browsers, but a browser may block the local font
files without the server. The query parameters below are for linking to, or
capturing, one state:

| Parameter | Values |
| --- | --- |
| `view` | `home`, `clean`, `antivirus`, `scout`, `activity`, `settings` |
| `theme` | `dark` (default), `light` |
| `tab` | for `scout`: `processes`, `startup`, `network`, `changes` |
| `dialog` | `signature`, `clean`, `restore` |

Everything that looks like a control works within the mockup: the rail changes
screens, the theme chip switches palettes, Scout tabs and search filter the sample
rows, rows select a detail pane, findings filter by kind, the cleanup checkboxes
recalculate the total and review list, and dialogs open and close. An action that
would change a machine shows a plainly labelled mockup notice instead.

## The screens

| | |
| --- | --- |
| ![Home, dark](shots/01-home-dark.png) **Home.** One statement, three shortcuts, the two things that need a look, and the limits of what was checked. | ![Clean, dark](shots/02-clean-dark.png) **Clean.** The measured total, the five allowlisted categories, the review-next step, and the guardrails. |
| ![Antivirus, dark](shots/03-antivirus-dark.png) **Antivirus.** On-demand state, separated signature and rule findings, local definitions, and limits that stay visible. | ![Scout, processes, dark](shots/04-scout-processes-dark.png) **Scout: Processes.** A list and an evidence pane: what fired, why, the likely benign explanation, and the next step. |
| ![Activity, dark](shots/05-activity-dark.png) **Activity.** Quarantine, the session log, reports and the journal in one record. | ![Home, light](shots/06-home-light.png) **Light.** The same hierarchy with the suite's light palette. |

More states:

| | |
| --- | --- |
| [Signature review](shots/07-signature-review-dark.png) | A signature match is evidence about a file, not a diagnosis. The dialog names the file, signature, test-string explanation, and what quarantine will do. |
| [Minimum window, 980 × 740](shots/08-home-minimum-dark.png) | At ranger's minimum size the page stacks into one column and scrolls vertically. Nothing is clipped sideways. |
| [Scout: Network](shots/09-scout-network-dark.png) | A listener bound to every interface, with its owner and the likely benign explanation. |
| [Cleanup review](shots/10-clean-review-dark.png) | The confirmation lists every selected category and the total. Nothing is removed from this screen. |
| [Scout: Startup](shots/11-scout-startup-dark.png) | A new startup item, its scope, signature and baseline context. |
| [Scout: Changes](shots/12-scout-changes-dark.png) | A compact baseline-diff table, with the same evidence pane. |
| [Settings, dark](shots/13-settings-dark.png) | The carried-over settings surface, adjusted to the new job names and with honest on-demand wording. |

## What the concept is doing

- **Four tasks before records.** Home, Clean, Antivirus and Scout are the jobs. Activity
  holds quarantine, reports and the journal; Settings stays at the foot of the rail.
  The current eleven destinations become six, and the four Scout views become second-
  level tabs. Rule packs become *Definitions* inside Antivirus.
- **Evidence in place.** Scout and Antivirus use the same two-column shape: a list on
  the left, and on the right the observed facts, the likely benign explanation and a
  next step. A flag is never presented as a diagnosis.
- **A cleaner that shows its work.** Cleaning categories are the allowlist, with the
  age rule and the measured amount visible before the review. The default selection
  is the safe rows; logs stay opt-in.
- **An honest antivirus checker.** The page is called Antivirus because that is the job
  a person is looking for, but it says on the page that ranger checks on demand and
  has no real-time shield. It shows no "Protected" shield, no percentage, no threat
  score, and no clean bill of health when no rule fired.
- **The suite's world, not a new skin.** The palette, type faces, radii and spacing are
  app-core v0.8.0's. The design uses its ember app accent, dark-first palette, Inter and
  JetBrains Mono. The window at the top of these captures is 1440 × 900; the real
  window opens at 1400 × 900.

## Checks run on this mockup

- Rendered in Chrome at 1440 × 900 and 980 × 740 for all nine view/sub-view
  combinations: no horizontal overflow, correct active view, no script error.
- Interaction checks passed for every rail destination, Scout sub-tabs and row
  selection, the list search and empty result, finding filters, cleanup selection
  and total recalculation, all three dialogs, Escape-to-close, and both themes.
- `fe_detect` on this folder: no findings. `fe_render`: Home, Antivirus and Scout →
  Processes have no measured findings at either size; Clean is clean at 1440 × 900,
  and at 980 × 740 its full-width list rows still trigger the line-length heuristic.
  Activity's five full-width timeline rows trigger the same heuristic. Those rows
  carry short, wrapped copy and hold a time or amount at the right edge; they stay
  full width because capping the row would stop that alignment from making sense.
  No contrast, overflow or tap-target finding remains. The font waiver records the
  app-core constraint; the mockup promotes functional small text to 12 px for
  legibility.

All of this is design validation. It does not claim the native egui build has been
changed or verified; the plan's first slice is the app-core bump, and the native
screens land after that.
