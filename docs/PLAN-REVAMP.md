# Revamp plan: cleaner, checker and scout

**Status:** implemented in this tree on 26 December 2026. The application is now called
**ranger**, the shared crates are on app-core **v0.8.0**, and the six-destination rail,
new Home, Clean, Antivirus tabs, Scout tabs and Activity are in the native build. The
mockups remain in [`mockups/ranger-v2/`](mockups/ranger-v2/) as design reference; the
dark and light pictures there are sample data, not a machine report.

**Before this change:** vn-ranger **0.1.10**, with the shared crates pinned to `vn-core`
**v0.3.5**. The upstream [`vecnode/app-core`](https://github.com/vecnode/app-core) tag
**v0.8.0** (released 25 December 2026) was the target of the migration. The narrative
below is kept as the approved proposal and the record of what was built.

**The one-line version:** ranger has three jobs now. Make the window say those three
things in plain words, put evidence beside every flag, and use the suite's current
foundation instead of growing a second one.

## 1. Why the present window feels harder than the job

The current interface is truthful and complete, but it asks a person to learn the
inside of the tool before they can use it:

- eleven rail destinations across three groups: Overview, Findings, Rule packs,
  Processes, Startup, Listeners, Changes, Clean, Actions, Report, Settings;
- “Findings”, “Rule packs”, “Listeners”, “Changes” and “Actions” are the names of
  parts of the design, not answers to “what do I want to do?”;
- cleaning, checking for malware and understanding the machine are mixed together
  under Security, while the cleaning verbs live under a second heading;
- the latest app-core brings a newer type scale, dark-first palette, window geometry
  and shell setters that ranger does not use at v0.3.5.

That is the gap this revamp closes. It is not a request for a new scanning engine,
new privileges, or a new set of claims.

## 2. The product shape

ranger is a **local cleaner, an on-demand checker and a computer scout**. It is not a
resident antivirus and must not pretend to be one. The word “antivirus” earns a tab
only because the subtitle, the coverage card and the Settings page all say *on-demand*
and name what ranger cannot see.

The rail has four job destinations, one records destination and Settings:

| Destination | The person's question | What it contains |
| --- | --- | --- |
| **Home** | “Where do I start?” | Last check and its scope, the short list that needs a look, measured shortcuts into Clean, Antivirus and Scout. |
| **Clean** | “What space can I get back?” | Measured allowlisted categories, their age rules and sizes, the selection, a review that lists exactly what would go. |
| **Antivirus** | “Is anything malicious or unusual here?” | On-demand check state, signature and rule findings, local definitions, and a plain statement of the checks' limits. |
| **Scout** | “What is running, starting and listening?” | Processes, Startup, Network and Changes as second-level tabs, each a list and an evidence pane. |
| **Activity** | “What did ranger do, and what can be put back?” | Quarantine, the session journal, reports and the hash-chain check. |
| **Settings** | “How does ranger run?” | The existing privacy, watching, schedule and autostart controls, with the new job names. |

The four Scout views are **tabs inside Scout**, not four more rail rows. They are
listed in order of frequency: Processes, Startup, Network, Changes. Rule packs become
**Definitions** inside Antivirus, next to the signature database. The optional deep
content scan stays an advanced action inside Antivirus; it does not become a new
top-level destination.

### Where every old page goes

| Today | Tomorrow |
| --- | --- |
| Overview | Home |
| Findings | Antivirus → Findings |
| Rule packs | Antivirus → Definitions |
| Processes | Scout → Processes |
| Startup | Scout → Startup |
| Listeners | Scout → Network |
| Changes | Scout → Changes |
| Clean | Clean |
| Actions | Activity → Quarantine and Journal |
| Report | Activity → Reports |
| Settings | Settings |

No capability is removed. The move is what makes the first screen useful: the old
eleven-page rail becomes six destinations, and the four questions inside Scout become
one clear workspace.

### Saved state

`settings` currently stores an old screen slug. Before the new chrome is built, map
it in one pure function:

| Old slug | New destination | Scout tab |
| --- | --- | --- |
| `overview` | `home` | — |
| `findings`, `packs` | `antivirus` | — |
| `processes` | `scout` | `processes` |
| `startup` | `scout` | `startup` |
| `listeners` | `scout` | `network` |
| `changes` | `scout` | `changes` |
| `clean` | `clean` | — |
| `actions`, `report` | `activity` | — |
| `settings` | `settings` | — |

An unknown slug falls back to Home. The mapping gets a test for every row. The old
slug becomes an alias only at the boundary; it is not kept in the new navigation.

## 3. What each screen has to say

### Home

One statement, not a score, and its size follows its substance. `Two things need a look.`
is a count of items the rules and signatures actually produced and leads at the 24-point
figure. `No rule finding needs attention.` is a quiet result at 18 points. Under it is the
fact that makes the count trustworthy: `Checked 3 minutes ago without elevation. Took
2.9 s.`

The three figures are measured facts, not links: `1.8 GB available to review`,
`1 signature match`, `282 processes right now`. The rail is the navigation; Home does not
repeat it with `Open Clean →`, `Open Antivirus →`, `Open Scout →` or `Open Activity →`.
“Needs a look” leads with the two specific items and a single next step. “What was
checked” names the four domains and then says **what an unelevated run cannot see**. There
is no footer under the cards: no account line and no second privacy sentence. The rail
footer and Settings carry privacy.

### Clean

The headline is a measured figure: `1.8 GB across 5 cleanup categories`. The line under
it says only what is selected (`N files and M empty folders, X GiB selected`), and when
everything is ticked it does not repeat the same totals after an “of”. It does not append
`Latest dry run: nothing has been removed.`: a dry run is a read, said once in the action
and in its notice, not after every total. The rows are the allowlisted surfaces, using
their real labels and age rules, not a generic “junk” metaphor.

All non-opt-in rows start selected; **User logs remain off unless the person selects
them** on macOS, and the explanation follows the allowlist table. The primary action
opens a review dialog that lists every category, the bytes, and the warning that a
cache has no undo. No clean begins from a button labelled “Clean now”.

The right column explains the sequence and the guardrails. The footer says what is
not included: personal files, installed programs and anything outside these
categories.

### Antivirus

The page name is a job label. Its subtitle and its right-hand column qualify it:
local signature checks, on-demand only, no real-time shield. It is not a “protection
status”.

- The summary names the last check, its duration, the scope and the signature count.
- **Signature matches and rule findings are separate kinds.** A signature match is
  evidence about a file; a rule finding is an observed fact with a likely benign
  explanation. They are never merged into a threat count.
- The findings carry the facts needed to judge them: file or subject, rule or
  signature name, why it fired, the benign explanation, and a next step.
- Definitions show what is actually loaded: local ClamAV-format hash files, the
  algorithms, the signed pack and the built-in test signature.
- A fixed “what this check cannot do” block lists the three limits: it cannot block a
  file before it runs; an unelevated run cannot see everything; a match is not a
  diagnosis of the computer.

The mockup deliberately uses the harmless EICAR test signature. It shows the match,
its test-string explanation and the optional quarantine flow without dressing a test
file as a real threat.

### Scout

Processes, Startup, Network and Changes are first-class tabs inside the Scout page.
Each has the same shape: a list with a search filter on the left, a detail pane on the
right. The pane keeps the same order every time:

1. the selected subject (process, startup item, socket or change);
2. what fired, or a neutral “no configured rule fired” line;
3. **Likely benign.**, the explanation a person needs before deciding;
4. the facts: path, command, parent, user, signature, scope, endpoint, baseline;
5. the next step, which is another read or a deliberate change.

The screenshot's running-from-temp Python process is a good example: ranger says
where it runs, why that is worth knowing, that installers and build tools do this,
and how to find the parent. It does not say the process is malicious. A selected
socket gets the same treatment.

The toolbar says how many items are visible and how the sample is sorted; the footer
repeats that an unavailable collector is not an empty list.

### Activity

Quarantine, recent activity, reports and the journal are on one page. Restore is a
dialog that names the file and says the stored bytes are checked first. “Delete for
good” remains inside the quarantine, by entry id, and still requires the typed word
`DELETE`. The journal shows that the hash chain verifies, not a generic green tick on
the whole computer.

### Settings

The existing controls stay. The copy is adjusted to the new job names, and the About
card states the truth plainly: this is an on-demand checker, not a resident antivirus.
The app-core preference is dark first, with light one click away and remembered.

## 4. Truth rules for every state

The present language audit and the safety rules stay in force. This revamp adds
these specific checks to the reviewed copy:

- **No clean verdict.** After a scan with no findings, say what was checked and that
  no rule fired. Never “Your PC is clean”, “Secure”, “Protected”, “100% safe” or a
  green shield over the whole product.
- **No health score or threat score.** Counts name what they count. There is no
  percentage, answer to “how safe am I”, or severity average.
- **An unavailable collector is not empty.** Show `Not visible without elevation` with
  the reason and the administrator-scan route where the platform supports one. A
  region with no data says what is missing.
- **Colour is meaning, not decoration.** Red is reserved for a signature match or an
  action that needs care. Amber is a notice or attention finding. Green is for a
  completed operation or a verified chain, not for “you are safe”.
- **Every flag carries its evidence.** A finding cannot be displayed without its rule
  or signature, its observed facts and its benign explanation.
- **Keep the action architecture.** The UI returns the same typed actions. No change
  to the cleaning allowlist, quarantine, journal, elevation or delete rules is needed
  for this plan. The only destructive primitives remain the ones already reviewed.

State coverage, in words the implementation can reuse:

| State | What the page says |
| --- | --- |
| No scan yet | “Nothing checked yet.” Primary: “Run the first check”. No badges, no zeroes. |
| Check running | “Checking what ranger can see.” The scope stays visible; the last complete result is not overwritten by partial data. |
| No findings | “No findings in this check.” Then the scope and “That is not a verdict that the machine is clean.” |
| Partial or unavailable | “Not visible without elevation.” The reason and the route to an administrator scan, where available. |
| Signature match | “File matches a signature.” File, signature, hash, likely explanation, Review. No “infected”. |
| Clean not measured | “Not measured yet.” One dry-run action. |
| Preview changed | “The preview changed. Review it again.” Sizes and selections refresh; the old confirmation cannot act. |

## 5. The visual direction: a tidy tool cabinet

The working metaphor is a **tidy tool cabinet**, not a control panel or a security
console. Four large job doors sit on the rail. Each opens onto one work surface with
the work already in view. A shared status strip and a shared evidence vocabulary
keep the four from feeling like four separate programs.

The mockups combine that with one discipline borrowed from a good field-inspection
sheet: every flag carries its own observed facts and explanation, so a row is
understandable without hunting in another tab.

### What comes from app-core v0.8.0

Nothing in the palette, type or window geometry is invented:

| Element | Value used |
| --- | --- |
| Palette | app-core v0.8.0's 30 neutral tokens; ranger's ember accent; both pinned palettes |
| Type | Inter regular and semibold; JetBrains Mono for paths and commands |
| Type scale | page heading 21, figure 24, body 13.5, small 12.5, caption 12; functional copy raised to a 12 px floor; quiet controls 10.5 |
| Geometry | 264 rail, 58 top bar, 20 content margin, 6 card radius, 4 control radius; 1400 × 900 start, 980 × 740 minimum |
| Chrome | `vn_shell::Chrome`: top bar, rail, page heading, notice, command shortcuts, persisted theme and screen |
| Widgets | `vn_ui::widgets`: cards, leads, figures, pills, buttons, tables, fields and the tone vocabulary |

The app-specific design is a handful of compositions in `vnr-ui`, not a second UI
kit: a status summary with measured shortcuts, a work row, a category row, a
sub-tabs strip, an evidence pane and a review dialog. They call the existing
`vn_ui` widgets and theme values.

The mockup uses larger 44-point job rows in the rail for clearer targets. Scout's
secondary tabs are 38 points high; buttons are 32 and never below 24. A quiet control on
the top bar or inside a warning card is the exception in height, not in target: it is
text-first, takes only the palette's surface colours on hover, and sets its label at 10.5
points — about two below the old button label. Raw egui buttons use the app-core surfaces
rather than egui's neutral grey. The window is captured at 1440 × 900 and at the 980 × 740
minimum. There is no horizontal scroll at either size; below 1180 the two-column pages
stack.

The proposed brand sentence in the top bar is **“Cleaner, checker and scout.”** It
keeps the mark and the ember inlay. The old sentence is lovely but does not help a
new person know what the window is for.

## 6. Using the real upstream, not a copy of it

**Applied:** the six shared dependencies ranger uses move together from the `vn-core`
repository tag `v0.3.5` to [`app-core`](https://github.com/vecnode/app-core) tag `v0.8.0`:
`vn-core`, `vn-platform`, `vn-ui`, `vn-shell`, `vn-signature` and `vn-binary`. `vn-sys`
had been declared but was used by none of the ranger crates, so it was removed with the
bump.

The dependency law stays:

- `vn-net` is **not** added. ranger remains offline by construction; the xtask checks
  continue to ban network crates and raw sockets.
- `vn-installer-ui` is not adopted. It is the VST Craft installer's own rack design,
  not a general suite component; importing it would add a second visual world for no
  reason.
- No audio, media, PDF or network crate is needed.
- No Tauri, webview, JavaScript runtime or build step. The HTML in this folder is a
  design reference and is not shipped in the binary.
- The upstream first-party code is MIT OR Apache-2.0; ranger stays AGPL-3.0-only.
  The third-party notices are regenerated after the bump.
- Any missing shell capability is recorded in [`PORT-NOTES.md`](PORT-NOTES.md); it is
  not worked around by forking app-core.

The v0.8.0 shell now has `Chrome::set_screen` and `Chrome::set_dark`. The old
workaround that rebuilt the chrome after some page and theme changes can go when the
bump lands. The bump is its own change, so a compile failure is never mixed up with
a redesign decision.

## 7. Implementation slices

Each slice ends with `cargo xtask ci`, a review of the rendered native window, and a
sentence in [`NEXT.md`](NEXT.md) about what is done and what is not. The work is
ordered so the upstream move never rides with a page rewrite.

| Slice | Work | Done when |
| --- | --- | --- |
| **0. Foundation** | Branch; move the six used pins to app-core v0.8.0; use the chrome setters for screen and theme changes; regenerate notices. No new layout. | `cargo xtask ci` green on Windows and the cross-target clippy run returns to our crates; `vn-net` and network crates absent from the lock and audits; the old window still opens. |
| **1. Navigation and state** | Six top-level views; Scout sub-tab state; old-slug alias mapping; palette, shortcut and command-palette names; the first Home composition. | Every old page is still reachable in two clicks or fewer; every old slug maps in a test; all six views draw with an empty and a populated world. |
| **2. Home and Clean** | Shared status summary, work rows, coverage card; new Clean list, selection summary, review dialog. Reuse the existing dry-run, selection and clean actions. | Selecting, deselecting and emptying the selection is covered; opt-in logs stay off; the dialog lists exactly the selected categories; the old cleaning action path and tests are unchanged. |
| **3. Antivirus and Scout** | Findings and Definitions inside Antivirus; signature/rule separation; Scout tabs; list/detail evidence panes; search and empty filters; the limits panel. | Every finding kind and every Scout sub-view draws at 1400 × 900 and 980 × 740; unavailability is a distinct state; no new network, privilege or delete path appears. |
| **4. Activity, Settings and finish** | Quarantine, journal, reports and export in Activity; Settings copy and layout; both themes; focus and keyboard pass; screenshots and docs. | `UI.md` describes what was built; the truth copy audit passes; a fresh scan, no-scan and no-findings states are checked in the native build; the mockups are replaced by real captures only after they match. |

## 8. Verification

The pure and native test suite already covers the risky parts. This revamp adds
presentation work on top, so the checks are mostly about not losing those promises:

- **Mapping tests.** Every old slug has one deterministic result, including the
  default for an unknown slug. The six-screen `Screen::ALL` order matches the
  keyboard shortcut table.
- **Headless view tests.** Extend the existing “every view draws” tests to the six
  pages, every Scout tab and the loading, empty, partial, signature-match and
  unavailable states. These are existing egui render tests; no screenshot server is
  needed for the assertion.
- **State truth tests.** A zero-match screen cannot contain a clean verdict; a missing
  collector cannot render as an empty list; a signature match always names its
  signature. The existing language audit gains those phrases.
- **No new power.** Review the diff for network crates, new `Surface` rows, new
  privilege and new destructive verbs. This plan needs none of them.
- **The screens at two sizes.** Native capture at 1400 × 900 and 980 × 740, in dark
  and light, for Home, Clean, Antivirus, Scout's four tabs and Activity. Check for
  clipped paths, folded columns and lost controls.
- **Accessibility.** Rail and Scout tabs expose selected state; dialogs take and
  return focus; Escape closes; every action has a text label; the contrast floor is
  the suite's existing one, with tests.
- **The mockup checks.** Already run and recorded in
  [`mockups/ranger-v2/README.md`](mockups/ranger-v2/README.md): no overflow across nine
  view states at 1440 × 900 and 980 × 740, all interactions exercised, and
  `fe_detect` clean. `fe_render` is clean for Home, Antivirus and Scout → Processes at
  both sizes, and for Clean at 1440 × 900; it still flags some full-width list rows
  (Clean at the minimum size, Activity's timeline) with its line-length heuristic.
  The copy is short and wraps; the rows stay full width for the right-aligned amount
  or time. That disposition is recorded, not hidden, in the mockup README.

## 9. Not in this revamp

The scope matters as much as the tabs.

- No real-time antivirus, driver, service, background shield or kernel component.
- No cloud reputation, sample upload, account, telemetry or update check.
- No new scan engine or malware verdicts; the existing hash, signature and rule
  evidence is enough for this pass.
- No automatic cleaning, scheduled cleaning without the same review, or one-click
  “clean everything”.
- No registry cleaner, RAM booster, driver updater, disk defragmenter or “speed up
  your PC” score.
- No new delete path. Quarantine, restore, journal and the allowlist stay as they are.
- No new permission or administrator helper. The one-shot administrator scan stays
  exactly that, and only where the platform supports it.
- No visual clone of CCleaner or any other antivirus suite.

## 10. Decisions taken in the mockups

These are the positions the mockups take. They are easy to change now and expensive
to change after the native pages are built.

1. **Antivirus is the tab name, with an on-demand qualifier everywhere it appears.**
   If the product would rather say “Protection”, the information architecture and
   every screen still work; only the label and its copy change.
2. **Home is the first screen, dark is the first palette from app-core 0.8, and light
   remains a persisted choice.**
3. **Four job rows plus Activity is the whole primary rail.** Rule packs are
   Definitions; Reports are part of Activity.
4. **Safe allowlisted clean rows are selected in the preview; opt-in logs are not.**
   If the owner prefers no preselection, only the initial selection changes; the
   review and confirmation flow stay.
5. **0.2.0 carries this shape.** The mockups were the proposal; the native build and
   `docs/UI.md` are the implementation record.

The mockups stay in the repository as the reference for the native build, and their
sample data is never presented as a scan result.

## 11. Revisions from the 0.2.0 review (27 December 2026)

The first native build answered the direction. Reviewing it against the running window
changed the following positions; they are decisions now, not open questions.

1. **There is no account, and the interface does not imply one.** The Home footer
   `Standard account · data stays on this computer.` is gone. Where the interface has to
   name the privilege a run had, it says `without elevation` or `with administrator
   rights` — never “standard account”. The privacy fact stays in Settings and in the
   rail's footer.
2. **The rail is the navigation.** `Open Activity →` and the `Open Clean →`, `Open
   Antivirus →`, `Open Scout →` shortcuts under Home's three figures are removed. The
   figures stay as measured facts. `View all N findings in Antivirus` and `Run an
   administrator scan` are actions, not navigation, and stay.
3. **A quiet result is smaller, and so is a quiet control.** The zero-result headline
   `No rule finding needs attention.` is set at 18 instead of the 24-point figure. A
   control on the top bar or inside a warning card is text-first — app-core's surface
   colours on hover only, no egui neutral grey — and its label is 10.5 points. This
   governs the `Size` scan menu and a warning card's `dismiss`. The rest of egui's raw
   button widgets are pointed at the app-core surface fills too, so the old Settings
   buttons no longer show egui's grey.
4. **A dry run is a read, not a repeated disclaimer.** Clean's summary says what is
   selected and, only when it differs, what the whole list holds. `Latest dry run:
   nothing has been removed.` is removed, the totals are not repeated after an “of”
   when everything is ticked, and counts such as the review button and entry labels
   read as quantities (`Review selection (615,597)`, `Show 1 entry`).
5. **The root-level commands are the app's.** `default-members = ["apps/vn-ranger"]`
   makes `cargo run` and `cargo build --release` at the repository root build and open
   ranger; the release binary lands at `target/release/ranger(.exe)`. No sidecar files
   are needed: the first-party pack and the visual assets are compiled in. The data
   folder is the platform's per-user folder and is created on first launch.
6. **A preview has to arrive quickly enough to be a preview.** The dry run now takes
   the metadata from the directory listing instead of asking the filesystem again for
   every entry, reads every folder once for its emptiness answer, walks with a bounded
   pool (one worker per logical processor, at most sixteen), and the Clean page caches
   its totals per dry run or per tick instead of re-adding hundreds of thousands of
   entries every frame. On the review machine the same 615,599 entries and bytes went
   from **86.1 s to 9.0 s** — about 9.6× faster. The safety rules of the walk (no
   links, no device crossing, fixed depth, one age per surface) are unchanged.
7. **The gate is local; GitHub only releases.** `cargo xtask ci` stays the full local
   check, including the Linux and macOS cross-target clippy runs. GitHub Actions no longer
   runs a pull-request CI job or compiles anything: the one workflow publishes the
   release for a `v*` tag, titled with the version alone (`X.Y.Z`), and always marks it
   latest. The README, `docs/RELEASES.md` and `AGENTS.md` say so.
8. **0.2.1: a release is the repository archive.** The README's Install section is gone:
   there is no prebuilt binary to download and no custom asset attached to a release.
   GitHub's own Source code (zip) and Source code (tar.gz) archives are the download,
   and people compile from the tagged source with `cargo build --release --locked`
   (Rust 1.95 or newer). The release workflow only creates or re-titles the release and
   marks it latest; it does not check out or build the tree.
