(() => {
  "use strict";

  const params = new URLSearchParams(location.search);
  const doc = document.documentElement;
  const main = document.getElementById("main");
  const app = document.querySelector(".app");
  const toast = document.getElementById("toast");
  const toastText = document.getElementById("toast-text");
  const scoutContent = document.getElementById("scout-content");
  const searchInput = document.getElementById("scout-search");
  const themeButton = document.getElementById("theme-toggle");
  const themeIcon = document.getElementById("theme-icon");
  const themeLabel = document.getElementById("theme-label");
  const filterButtons = [...document.querySelectorAll("[data-finding-filter]")];
  const views = ["home", "clean", "antivirus", "scout", "activity", "settings"];
  const scoutTabs = ["processes", "startup", "network", "changes"];

  let currentView = views.includes(params.get("view")) ? params.get("view") : "home";
  let currentTheme = params.get("theme") === "light" ? "light" : "dark";
  let currentScout = scoutTabs.includes(params.get("tab")) ? params.get("tab") : "processes";
  let lastFocus = null;
  let toastTimer = 0;

  const esc = (value) =>
    String(value).replace(/[&<>"']/g, (character) => ({
      "&": "&amp;",
      "<": "&lt;",
      ">": "&gt;",
      '"': "&quot;",
      "'": "&#39;",
    })[character]);

  const icon = (name, className = "") =>
    `<svg class="icon ${className}" aria-hidden="true"><use href="#i-${name}"></use></svg>`;

  // Illustrative data only. It is modelled on ranger's real rules and surfaces so the
  // screen shows the product's actual shape, not a generic antivirus dashboard.
  const processes = [
    {
      name: "python.exe",
      pid: 14208,
      path: String.raw`C:\Users\alex\AppData\Local\Temp\python.exe`,
      user: "alex",
      started: "3 min ago",
      parent: "setup.exe (13904)",
      command: String.raw`"C:\Users\alex\AppData\Local\Temp\python.exe" -m pip install -r requirements.txt`,
      notice: {
        label: "Notice",
        title: "A running process is in a temporary folder",
        why: "Running from a temporary location means the program is not installed in the usual sense; the file may not be there after a reboot.",
        benign: "An installer, an unpacker, or a development tool running from a build directory.",
        next: "Identify the parent process that started it and whether it is still running.",
      },
    },
    {
      name: "ranger.exe", pid: 18220, path: String.raw`C:\Program Files\ranger\ranger.exe`,
      user: "alex", started: "14 min ago", parent: "explorer.exe (3180)",
      command: String.raw`"C:\Program Files\ranger\ranger.exe"`,
    },
    {
      name: "conhost.exe", pid: 15572, path: String.raw`C:\Windows\System32\conhost.exe`,
      user: "alex", started: "14 min ago", parent: "ranger.exe (18220)",
      command: String.raw`C:\Windows\system32\conhost.exe 0x4`,
    },
    {
      name: "Spotify.exe", pid: 8452, path: String.raw`C:\Users\alex\AppData\Roaming\Spotify\Spotify.exe`,
      user: "alex", started: "2 h ago", parent: "explorer.exe (3180)",
      command: String.raw`"C:\Users\alex\AppData\Roaming\Spotify\Spotify.exe" --autostart`,
    },
    {
      name: "explorer.exe", pid: 3180, path: String.raw`C:\Windows\explorer.exe`,
      user: "alex", started: "5 h ago", parent: "userinit.exe (2896)",
      command: String.raw`C:\Windows\Explorer.EXE`,
    },
    {
      name: "OneDrive.exe", pid: 6344, path: String.raw`C:\Users\alex\AppData\Local\Microsoft\OneDrive\OneDrive.exe`,
      user: "alex", started: "5 h ago", parent: "explorer.exe (3180)",
      command: String.raw`"C:\Users\alex\AppData\Local\Microsoft\OneDrive\OneDrive.exe" /background`,
    },
    {
      name: "Code.exe", pid: 12004, path: String.raw`C:\Users\alex\AppData\Local\Programs\Microsoft VS Code\Code.exe`,
      user: "alex", started: "6 h ago", parent: "explorer.exe (3180)",
      command: String.raw`"C:\Users\alex\AppData\Local\Programs\Microsoft VS Code\Code.exe"`,
    },
    {
      name: "msedge.exe", pid: 11208, path: String.raw`C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe`,
      user: "alex", started: "6 h ago", parent: "explorer.exe (3180)",
      command: String.raw`"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"`,
    },
    {
      name: "svchost.exe", pid: 1264, path: String.raw`C:\Windows\System32\svchost.exe`,
      user: "SYSTEM", started: "5 h ago", parent: "services.exe (768)",
      command: String.raw`C:\Windows\system32\svchost.exe -k netsvcs -p`,
    },
    {
      name: "MsMpEng.exe", pid: 3420, path: String.raw`C:\ProgramData\Microsoft\Windows Defender\Platform\4.18.25070.5-0\MsMpEng.exe`,
      user: "SYSTEM", started: "5 h ago", parent: "services.exe (768)",
      command: String.raw`"C:\ProgramData\Microsoft\Windows Defender\Platform\4.18.25070.5-0\MsMpEng.exe"`,
    },
    {
      name: "SearchHost.exe", pid: 9876, path: String.raw`C:\Windows\SystemApps\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\SearchHost.exe`,
      user: "alex", started: "5 h ago", parent: "svchost.exe (1264)",
      command: String.raw`"C:\Windows\SystemApps\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\SearchHost.exe"`,
    },
    {
      name: "dwm.exe", pid: 1160, path: String.raw`C:\Windows\System32\dwm.exe`,
      user: "DWM-1", started: "5 h ago", parent: "winlogon.exe (1020)",
      command: String.raw`C:\Windows\system32\dwm.exe`,
    },
  ];

  const startupItems = [
    {
      name: "Spotify.exe",
      path: String.raw`C:\Users\alex\AppData\Roaming\Spotify\Spotify.exe`,
      where: "Startup folder (user)",
      scope: "This user only",
      signature: "Signed · Spotify AB",
      state: "New since baseline",
      isNew: true,
      note: {
        title: "New since your baseline",
        why: "This entry was not present when you accepted the baseline. New persistence is worth knowing about even when it is legitimate.",
        benign: "You installed or updated an application that starts with the session.",
        next: "If you recognise it, accept a new baseline once the rest looks right, or remove the entry.",
      },
    },
    {
      name: "OneDrive.exe", path: String.raw`C:\Users\alex\AppData\Local\Microsoft\OneDrive\OneDrive.exe`,
      where: "Run key (HKCU)", scope: "This user only", signature: "Signed · Microsoft",
      state: "In baseline", isNew: false,
    },
    {
      name: "SecurityHealth", path: String.raw`C:\Windows\System32\SecurityHealthSystray.exe`,
      where: "Run key (HKLM)", scope: "All users", signature: "Signed · Microsoft",
      state: "System", isNew: false,
    },
    {
      name: "Steam.exe", path: String.raw`C:\Program Files (x86)\Steam\steam.exe`,
      where: "Run key (HKCU)", scope: "This user only", signature: "Signed · Valve",
      state: "In baseline", isNew: false,
    },
    {
      name: "Creative Cloud.exe", path: String.raw`C:\Program Files\Adobe\Adobe Creative Cloud\ACC\Creative Cloud.exe`,
      where: "Run key (HKLM)", scope: "All users", signature: "Signed · Adobe",
      state: "System", isNew: false,
    },
  ];

  const listeners = [
    {
      endpoint: "127.0.0.1:11434", protocol: "TCP", process: "ollama.exe", pid: 7784, user: "alex",
      reach: "Loopback only",
    },
    {
      endpoint: "0.0.0.0:5357", protocol: "TCP", process: "svchost.exe", pid: 1264, user: "SYSTEM",
      reach: "All interfaces",
      notice: {
        label: "Notice",
        title: "A socket waiting for a connection on every interface",
        why: "A socket bound to every interface is reachable from the network, which is a decision someone made rather than a default most programs choose.",
        benign: "A development server, Windows network discovery, or a file-sharing program the person started deliberately.",
        next: "Close the program, or bind it to loopback in its settings. The owning process is in the row.",
      },
    },
    {
      endpoint: "[::]:135", protocol: "TCP", process: "svchost.exe", pid: 1264, user: "SYSTEM",
      reach: "All interfaces",
    },
    {
      endpoint: "0.0.0.0:445", protocol: "TCP", process: "System", pid: 4, user: "SYSTEM",
      reach: "All interfaces",
    },
    {
      endpoint: "192.168.1.24:49721", protocol: "TCP", process: "Spotify.exe", pid: 8452, user: "alex",
      reach: "Local network",
    },
    {
      endpoint: "127.0.0.1:5173", protocol: "TCP", process: "node.exe", pid: 9340, user: "alex",
      reach: "Loopback only",
    },
    {
      endpoint: "[::1]:3080", protocol: "TCP", process: "node.exe", pid: 9340, user: "alex",
      reach: "Loopback only",
    },
    {
      endpoint: "0.0.0.0:7680", protocol: "TCP", process: "System", pid: 4, user: "SYSTEM",
      reach: "All interfaces",
    },
  ];

  const changes = [
    {
      title: "New startup entry", subject: "Spotify.exe", source: "Startup", observed: "3 min ago", isNew: true,
      note: {
        title: "New since your baseline",
        why: "This entry was not present when you accepted the baseline. New persistence is worth knowing about even when it is legitimate.",
        benign: "You installed or updated an application that starts with the session.",
        next: "Open the entry in Startup and decide whether you recognise it.",
      },
    },
    {
      title: "New process", subject: "python.exe", source: "Processes", observed: "3 min ago", isNew: true,
      note: {
        title: "A running process is in a temporary folder",
        why: "Running from a temporary location means the program is not installed in the usual sense; the file may not be there after a reboot.",
        benign: "An installer, an unpacker, or a development tool running from a build directory.",
        next: "Identify the parent process that started it and whether it is still running.",
      },
    },
    {
      title: "New listener", subject: "0.0.0.0:5357", source: "Listeners", observed: "3 min ago", isNew: true,
      note: {
        title: "A socket waiting for a connection on every interface",
        why: "A socket bound to every interface is reachable from the network.",
        benign: "A development server, Windows network discovery, or a file-sharing program started deliberately.",
        next: "Open Network to see which process owns it.",
      },
    },
    {
      title: "Startup entry removed", subject: "OldUpdater.exe", source: "Startup", observed: "Yesterday", isNew: false,
    },
  ];

  const findingFilters = {
    all: () => true,
    signature: (kind) => kind === "signature",
    rule: (kind) => kind === "rule",
  };

  function processDetail(process) {
    const notice = process.notice;
    const badge = notice
      ? `<span class="badge warn">${esc(notice.label)}</span>`
      : `<span class="badge slate">No rule fired</span>`;
    const note = notice
      ? `<section class="detail-section">
          <h3>${esc(notice.title)}</h3>
          <p>${esc(notice.why)}</p>
          <p class="benign"><strong>Likely benign.</strong> ${esc(notice.benign)}</p>
        </section>`
      : `<p class="detail-quiet">No configured rule fired for this process. That is what ranger observed, not a verdict that it is safe.</p>`;
    const next = notice
      ? `<section class="detail-section">
          <h3>What you can do</h3>
          <p>${esc(notice.next)}</p>
        </section>`
      : "";
    return `
      <div class="detail-head">
        <span class="detail-symbol">${icon("chip")}</span>
        <div class="detail-head-copy">
          <h2>${esc(process.name)}</h2>
          <div class="detail-sub">PID ${esc(process.pid)}</div>
        </div>
        ${badge}
      </div>
      ${note}
      <dl class="facts">
        <div><dt>Path</dt><dd class="mono">${esc(process.path)}</dd></div>
        <div><dt>Command</dt><dd class="mono">${esc(process.command)}</dd></div>
        <div><dt>User</dt><dd>${esc(process.user)}</dd></div>
        <div><dt>Parent</dt><dd>${esc(process.parent)}</dd></div>
        <div><dt>Started</dt><dd>${esc(process.started)}</dd></div>
      </dl>
      ${next}
      <div class="detail-actions">
        <button class="btn secondary small" type="button" data-toast="A real build would open the containing folder here.">${icon("folder", "small")}Open file location</button>
        <button class="btn ghost small" type="button" data-toast="A real build would follow the recorded parent in the process list.">Show parent process</button>
      </div>`;
  }

  function startupDetail(item) {
    const badge = item.isNew
      ? `<span class="badge warn">${esc(item.state)}</span>`
      : `<span class="badge slate">${esc(item.state)}</span>`;
    const note = item.note
      ? `<section class="detail-section">
          <h3>${esc(item.note.title)}</h3>
          <p>${esc(item.note.why)}</p>
          <p class="benign"><strong>Likely benign.</strong> ${esc(item.note.benign)}</p>
          <p>${esc(item.note.next)}</p>
        </section>`
      : `<p class="detail-quiet">This entry was present when you accepted the baseline. That means it is not new; it is not a verdict that it is safe.</p>`;
    const actions = item.isNew
      ? `<button class="btn secondary small" type="button" data-toast="In the real build this would open the entry in the Startup sub-tab.">${icon("play", "small")}Open startup entry</button>
         <button class="btn ghost small" type="button" data-toast="Removing a user-scope entry would ask for confirmation on this screen.">Remove from startup…</button>`
      : `<button class="btn secondary small" type="button" data-toast="A real build would open the containing folder here.">${icon("folder", "small")}Open startup folder</button>`;
    return `
      <div class="detail-head">
        <span class="detail-symbol">${icon("play")}</span>
        <div class="detail-head-copy">
          <h2>${esc(item.name)}</h2>
          <div class="detail-sub">Startup item</div>
        </div>
        ${badge}
      </div>
      ${note}
      <dl class="facts">
        <div><dt>Path</dt><dd class="mono">${esc(item.path)}</dd></div>
        <div><dt>Starts from</dt><dd>${esc(item.where)}</dd></div>
        <div><dt>Scope</dt><dd>${esc(item.scope)}</dd></div>
        <div><dt>Signature</dt><dd>${esc(item.signature)}</dd></div>
        <div><dt>State</dt><dd>${esc(item.state)}</dd></div>
      </dl>
      <div class="detail-actions">${actions}</div>`;
  }

  function listenerDetail(listener) {
    const notice = listener.notice;
    const badge = notice
      ? `<span class="badge warn">${esc(notice.label)}</span>`
      : `<span class="badge slate">No rule fired</span>`;
    const note = notice
      ? `<section class="detail-section">
          <h3>${esc(notice.title)}</h3>
          <p>${esc(notice.why)}</p>
          <p class="benign"><strong>Likely benign.</strong> ${esc(notice.benign)}</p>
        </section>`
      : `<p class="detail-quiet">No configured rule fired for this listener. That is what ranger observed, not a verdict that it is safe.</p>`;
    const next = notice
      ? `<section class="detail-section"><h3>What you can do</h3><p>${esc(notice.next)}</p></section>`
      : "";
    return `
      <div class="detail-head">
        <span class="detail-symbol">${icon("network")}</span>
        <div class="detail-head-copy">
          <h2>${esc(listener.endpoint)}</h2>
          <div class="detail-sub">${esc(listener.protocol)} listener</div>
        </div>
        ${badge}
      </div>
      ${note}
      <dl class="facts">
        <div><dt>Owner</dt><dd>${esc(listener.process)}</dd></div>
        <div><dt>Process ID</dt><dd class="mono">${esc(listener.pid)}</dd></div>
        <div><dt>User</dt><dd>${esc(listener.user)}</dd></div>
        <div><dt>Protocol</dt><dd>${esc(listener.protocol)}</dd></div>
        <div><dt>Reachable</dt><dd>${esc(listener.reach)}</dd></div>
      </dl>
      ${next}
      <div class="detail-actions">
        <button class="btn secondary small" type="button" data-nav="scout" data-scout-tab="processes">Open process list</button>
        <button class="btn ghost small" type="button" data-toast="A real build would open the owning process in Scout.">Show owning process</button>
      </div>`;
  }

  function changeDetail(change) {
    const badge = change.isNew
      ? `<span class="badge warn">Notice</span>`
      : `<span class="badge slate">Changed</span>`;
    const note = change.note
      ? `<section class="detail-section">
          <h3>${esc(change.note.title)}</h3>
          <p>${esc(change.note.why)}</p>
          <p class="benign"><strong>Likely benign.</strong> ${esc(change.note.benign)}</p>
          <p>${esc(change.note.next)}</p>
        </section>`
      : `<p class="detail-quiet">An entry was removed since the baseline. A removal is a fact about the inventory, not a finding about a program.</p>`;
    return `
      <div class="detail-head">
        <span class="detail-symbol">${icon("activity")}</span>
        <div class="detail-head-copy">
          <h2>${esc(change.title)}</h2>
          <div class="detail-sub">${esc(change.subject)}</div>
        </div>
        ${badge}
      </div>
      ${note}
      <dl class="facts">
        <div><dt>Subject</dt><dd>${esc(change.subject)}</dd></div>
        <div><dt>Source</dt><dd>${esc(change.source)}</dd></div>
        <div><dt>Observed</dt><dd>${esc(change.observed)}</dd></div>
        <div><dt>Compared with</dt><dd>Baseline · 14 Aug 2026</dd></div>
      </dl>
      <div class="detail-actions">
        <button class="btn secondary small" type="button" data-toast="This would jump to the matching item in Scout.">Open matching item</button>
        <button class="btn ghost small" type="button" data-toast="A new baseline records the present inventory as normal. It is never accepted automatically.">Accept as new baseline…</button>
      </div>`;
  }

  function scoutMarkup(tab) {
    if (tab === "processes") {
      const rows = processes.map((process, index) => `
        <tr data-row data-index="${index}" tabindex="0" aria-selected="${index === 0}" data-search="${esc((process.name + " " + process.path + " " + process.user).toLowerCase())}">
          <td><span class="cell-main">${esc(process.name)}</span><span class="cell-sub">${esc(process.path)}</span></td>
          <td class="quiet">${esc(process.user)}</td>
          <td class="quiet nowrap">${esc(process.started)}</td>
        </tr>`).join("");
      return `
        <div class="scout-grid">
          <section class="data-card" aria-label="Processes">
            <div class="table-toolbar">
              <span><strong>282</strong> processes this account can see</span>
              <span>Most recently started · 12 of 282 shown</span>
            </div>
            <div class="table-scroll">
              <table class="data-table">
                <colgroup><col style="width:58%"><col style="width:19%"><col style="width:23%"></colgroup>
                <thead><tr><th scope="col">Process</th><th scope="col">User</th><th scope="col">Started</th></tr></thead>
                <tbody>
                  ${rows}
                  <tr id="scout-empty" hidden><td colspan="3" class="empty-filter">No process matches that filter.</td></tr>
                </tbody>
              </table>
            </div>
          </section>
          <aside class="detail-pane" id="scout-detail" aria-label="Selected process">${processDetail(processes[0])}</aside>
        </div>`;
    }

    if (tab === "startup") {
      const rows = startupItems.map((item, index) => `
        <tr data-row data-index="${index}" tabindex="0" aria-selected="${index === 0}" data-search="${esc((item.name + " " + item.path + " " + item.where + " " + item.signature).toLowerCase())}">
          <td><span class="cell-main">${esc(item.name)}</span><span class="cell-sub">${esc(item.path)}</span></td>
          <td class="quiet">${esc(item.where)}</td>
          <td class="quiet">${esc(item.signature)}</td>
        </tr>`).join("");
      return `
        <div class="scout-grid">
          <section class="data-card" aria-label="Startup items">
            <div class="table-toolbar">
              <span><strong>132</strong> startup items ranger can see</span>
              <span>Showing 5 of 132</span>
            </div>
            <div class="table-scroll">
              <table class="data-table">
                <colgroup><col style="width:46%"><col style="width:27%"><col style="width:27%"></colgroup>
                <thead><tr><th scope="col">Program</th><th scope="col">Starts from</th><th scope="col">Signature</th></tr></thead>
                <tbody>
                  ${rows}
                  <tr id="scout-empty" hidden><td colspan="3" class="empty-filter">No startup item matches that filter.</td></tr>
                </tbody>
              </table>
            </div>
          </section>
          <aside class="detail-pane" id="scout-detail" aria-label="Selected startup item">${startupDetail(startupItems[0])}</aside>
        </div>`;
    }

    if (tab === "network") {
      const rows = listeners.map((listener, index) => `
        <tr data-row data-index="${index}" tabindex="0" aria-selected="${index === 1}" data-search="${esc((listener.endpoint + " " + listener.process + " " + listener.reach).toLowerCase())}">
          <td><span class="cell-main">${esc(listener.endpoint)}</span><span class="cell-sub">${esc(listener.protocol)} · PID ${esc(listener.pid)}</span></td>
          <td><span class="cell-main">${esc(listener.process)}</span><span class="cell-sub">${esc(listener.user)}</span></td>
          <td class="quiet">${esc(listener.reach)}</td>
        </tr>`).join("");
      return `
        <div class="scout-grid">
          <section class="data-card" aria-label="Listening sockets">
            <div class="table-toolbar">
              <span><strong>96</strong> listening sockets ranger can see</span>
              <span>Showing 8 of 96</span>
            </div>
            <div class="table-scroll">
              <table class="data-table">
                <colgroup><col style="width:39%"><col style="width:34%"><col style="width:27%"></colgroup>
                <thead><tr><th scope="col">Local endpoint</th><th scope="col">Owner</th><th scope="col">Reachable from</th></tr></thead>
                <tbody>
                  ${rows}
                  <tr id="scout-empty" hidden><td colspan="3" class="empty-filter">No listener matches that filter.</td></tr>
                </tbody>
              </table>
            </div>
          </section>
          <aside class="detail-pane" id="scout-detail" aria-label="Selected listener">${listenerDetail(listeners[1])}</aside>
        </div>`;
    }

    const rows = changes.map((change, index) => `
      <tr data-row data-index="${index}" tabindex="0" aria-selected="${index === 0}" data-search="${esc((change.title + " " + change.subject + " " + change.source).toLowerCase())}">
        <td><span class="cell-main">${esc(change.title)}</span><span class="cell-sub">${esc(change.subject)}</span></td>
        <td class="quiet">${esc(change.source)}</td>
        <td class="quiet nowrap">${esc(change.observed)}</td>
      </tr>`).join("");
    return `
      <div class="scout-grid">
        <section class="data-card" aria-label="Changes since baseline">
          <div class="table-toolbar">
            <span><strong>7</strong> changes since your baseline</span>
            <span>Baseline accepted 14 Aug 2026</span>
          </div>
          <div class="table-scroll">
            <table class="data-table">
              <colgroup><col style="width:54%"><col style="width:23%"><col style="width:23%"></colgroup>
              <thead><tr><th scope="col">Change</th><th scope="col">Source</th><th scope="col">Observed</th></tr></thead>
              <tbody>
                ${rows}
                <tr id="scout-empty" hidden><td colspan="3" class="empty-filter">No change matches that filter.</td></tr>
              </tbody>
            </table>
          </div>
        </section>
        <aside class="detail-pane" id="scout-detail" aria-label="Selected change">${changeDetail(changes[0])}</aside>
      </div>`;
  }

  function renderScout() {
    scoutContent.innerHTML = scoutMarkup(currentScout);
    const placeholders = {
      processes: "Filter processes…",
      startup: "Filter startup items…",
      network: "Filter listeners…",
      changes: "Filter changes…",
    };
    searchInput.placeholder = placeholders[currentScout];
    [...document.querySelectorAll(".subtab[data-scout-tab]")].forEach((button) => {
      button.setAttribute("aria-selected", String(button.dataset.scoutTab === currentScout));
    });
    applySearch();
  }

  function selectScoutRow(row) {
    if (!row) return;
    const rows = [...scoutContent.querySelectorAll("tr[data-row]")];
    rows.forEach((candidate) => candidate.setAttribute("aria-selected", String(candidate === row)));
    const index = Number(row.dataset.index);
    const detail = document.getElementById("scout-detail");
    if (!detail) return;
    if (currentScout === "processes") detail.innerHTML = processDetail(processes[index]);
    if (currentScout === "startup") detail.innerHTML = startupDetail(startupItems[index]);
    if (currentScout === "network") detail.innerHTML = listenerDetail(listeners[index]);
    if (currentScout === "changes") detail.innerHTML = changeDetail(changes[index]);
  }

  function applySearch() {
    if (!searchInput || !scoutContent) return;
    const query = searchInput.value.trim().toLowerCase();
    let shown = 0;
    scoutContent.querySelectorAll("tr[data-row]").forEach((row) => {
      const matches = !query || row.dataset.search.includes(query);
      row.hidden = !matches;
      if (matches) shown += 1;
    });
    const empty = document.getElementById("scout-empty");
    if (empty) empty.hidden = shown !== 0;
  }

  function setScoutTab(tab) {
    if (!scoutTabs.includes(tab)) return;
    currentScout = tab;
    searchInput.value = "";
    renderScout();
  }

  function setView(view) {
    if (!views.includes(view)) return;
    currentView = view;
    document.body.dataset.view = view;
    [...document.querySelectorAll(".rail-item[data-nav]")].forEach((item) => {
      if (item.dataset.nav === view) item.setAttribute("aria-current", "page");
      else item.removeAttribute("aria-current");
    });
    main.scrollTop = 0;
  }

  function setTheme(theme) {
    currentTheme = theme === "light" ? "light" : "dark";
    doc.dataset.theme = currentTheme;
    const target = currentTheme === "dark" ? "light" : "dark";
    themeLabel.textContent = target === "light" ? "Light" : "Dark";
    themeIcon.setAttribute("href", currentTheme === "dark" ? "#i-sun" : "#i-moon");
    themeButton.setAttribute("aria-label", `Switch to ${target} appearance`);
  }

  function showToast(message) {
    toastText.textContent = message;
    toast.hidden = false;
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      toast.hidden = true;
    }, 4600);
  }

  function openModal(name) {
    const modal = document.getElementById(`modal-${name}`);
    if (!modal) return;
    if (name === "clean" && !prepareCleanReview()) return;
    lastFocus = document.activeElement;
    document.querySelectorAll(".modal-backdrop").forEach((item) => {
      item.hidden = true;
    });
    modal.hidden = false;
    app.inert = true;
    const dialog = modal.querySelector(".modal");
    if (dialog) {
      dialog.tabIndex = -1;
      window.requestAnimationFrame(() => dialog.focus());
    }
  }

  function closeModal() {
    const open = [...document.querySelectorAll(".modal-backdrop")].find((item) => !item.hidden);
    if (!open) return;
    open.hidden = true;
    app.inert = false;
    if (lastFocus && typeof lastFocus.focus === "function") lastFocus.focus();
  }

  const cleanCheckboxes = [...document.querySelectorAll("[data-clean-item]")];
  const totalCleanBytes = cleanCheckboxes.reduce((sum, item) => sum + Number(item.dataset.bytes), 0);

  function formatSize(megabytes) {
    if (megabytes >= 1024) return `${(megabytes / 1024).toFixed(1)} GB`;
    return `${Math.round(megabytes)} MB`;
  }

  function refreshClean() {
    const selected = cleanCheckboxes.filter((item) => item.checked);
    const selectedBytes = selected.reduce((sum, item) => sum + Number(item.dataset.bytes), 0);
    document.getElementById("clean-total").textContent = formatSize(totalCleanBytes);
    document.getElementById("clean-total-categories").textContent = cleanCheckboxes.length;
    document.getElementById("clean-review-label").textContent = `Review selection (${selected.length})`;
    document.getElementById("clean-review-top").disabled = selected.length === 0;
    document.getElementById("clean-footer-count").textContent = `${selected.length} of ${cleanCheckboxes.length}`;
    document.getElementById("clean-footer-size").textContent = formatSize(selectedBytes);
    document.getElementById("clean-summary-count").textContent = `${selected.length} selected`;
    document.getElementById("clean-summary-size").textContent = formatSize(selectedBytes);
  }

  function prepareCleanReview() {
    const selected = cleanCheckboxes.filter((item) => item.checked);
    if (selected.length === 0) {
      showToast("Select at least one category to review.");
      return false;
    }
    const list = document.getElementById("clean-review-list");
    list.innerHTML = selected.map((item) => {
      const name = item.closest(".clean-row").querySelector(".clean-name").textContent;
      return `<li><span>${esc(name)}</span><span>${formatSize(Number(item.dataset.bytes))}</span></li>`;
    }).join("");
    const bytes = selected.reduce((sum, item) => sum + Number(item.dataset.bytes), 0);
    document.getElementById("clean-review-total").textContent = formatSize(bytes);
    return true;
  }

  function applyFindingFilter(filter) {
    if (!findingFilters[filter]) filter = "all";
    filterButtons.forEach((button) => {
      button.setAttribute("aria-pressed", String(button.dataset.findingFilter === filter));
    });
    document.querySelectorAll(".finding[data-kind]").forEach((finding) => {
      finding.hidden = !findingFilters[filter](finding.dataset.kind);
    });
  }

  document.addEventListener("click", (event) => {
    const element = event.target.closest("button, tr[data-row], [role='button']");
    if (!element) return;

    const closeButton = element.closest("[data-close]");
    if (closeButton) {
      closeModal();
      return;
    }

    const confirmButton = element.closest("[data-confirm]");
    if (confirmButton) {
      showToast(confirmButton.dataset.confirm);
      closeModal();
      return;
    }

    const dialogButton = element.closest("[data-dialog]");
    if (dialogButton) {
      openModal(dialogButton.dataset.dialog);
      return;
    }

    const themeControl = element.closest("#theme-toggle");
    if (themeControl) {
      setTheme(currentTheme === "dark" ? "light" : "dark");
      return;
    }

    const filterButton = element.closest("[data-finding-filter]");
    if (filterButton) {
      applyFindingFilter(filterButton.dataset.findingFilter);
      return;
    }

    const row = element.closest("tr[data-row]");
    if (row && scoutContent.contains(row)) {
      selectScoutRow(row);
      return;
    }

    const navButton = element.closest("[data-nav]");
    if (navButton) {
      if (navButton.dataset.nav === "settings" && !document.querySelector(".view-settings")) {
        showToast("Settings is retained in the plan; this concept board focuses on the five main jobs.");
        return;
      }
      if (navButton.dataset.scoutTab) {
        setView("scout");
        setScoutTab(navButton.dataset.scoutTab);
      } else {
        setView(navButton.dataset.nav);
      }
      return;
    }

    const tabButton = element.closest("[data-scout-tab]");
    if (tabButton) {
      setView("scout");
      setScoutTab(tabButton.dataset.scoutTab);
      return;
    }

    const toastButton = element.closest("[data-toast]");
    if (toastButton) {
      showToast(toastButton.dataset.toast);
    }
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      closeModal();
      return;
    }
    const row = event.target.closest && event.target.closest("tr[data-row]");
    if (row && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      selectScoutRow(row);
    }
  });

  document.querySelectorAll(".modal-backdrop").forEach((backdrop) => {
    backdrop.addEventListener("mousedown", (event) => {
      if (event.target === backdrop) closeModal();
    });
  });

  cleanCheckboxes.forEach((item) => item.addEventListener("change", refreshClean));
  searchInput.addEventListener("input", applySearch);

  // Start from the query string, so every screen can be linked or captured directly.
  setTheme(currentTheme);
  refreshClean();
  setScoutTab(currentScout);
  setView(currentView);
  applyFindingFilter("all");

  const dialog = params.get("dialog");
  if (dialog === "signature" || dialog === "clean" || dialog === "restore") {
    window.requestAnimationFrame(() => openModal(dialog));
  }
})();
