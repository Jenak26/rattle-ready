// rattle-ready in the browser: the same Rust checker as the CLI, compiled to WebAssembly.
import init, { check, check_markdown, version } from "./pkg/cargo_rattle_ready.js";

const $ = (s) => document.querySelector(s);
const MAX_FILES = 1500;
const CONCURRENCY = 16;

let ready = init().then(() => {
  $("#ver").textContent = "v" + version();
});

let lastFiles = null;
let lastOrigin = null; // { owner, repo, ref, sub } when the files came from GitHub

// ---------- tabs ----------
let tab = "github";
document.querySelectorAll(".tab").forEach((b) =>
  b.addEventListener("click", () => {
    tab = b.dataset.tab;
    document.querySelectorAll(".tab").forEach((x) => {
      x.classList.toggle("active", x === b);
      x.setAttribute("aria-selected", x === b ? "true" : "false");
    });
    document.querySelectorAll(".pane").forEach((p) => p.classList.toggle("hidden", p.dataset.pane !== tab));
  })
);
document.querySelectorAll(".ex").forEach((b) =>
  b.addEventListener("click", () => {
    $("#repo").value = b.dataset.repo;
    $("#form").requestSubmit();
  })
);

// ---------- helpers ----------
const esc = (s) =>
  String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const n = (x) => Number(x).toLocaleString("en-US");
const plural = (k, w) => `${n(k)} ${w}${k === 1 ? "" : "s"}`;

function status(msg, err = false) {
  const el = $("#status");
  el.textContent = msg;
  el.classList.toggle("err", err);
}

function wanted(path, includeTests) {
  const segs = path.split("/");
  const name = segs[segs.length - 1];
  if (segs.slice(0, -1).some((s) => s === "target" || s.startsWith("."))) return false;
  if (name === "Cargo.toml" || name === "build.rs") return true;
  if (!/\.(rs|rt)$/.test(name)) return false;
  if (segs.includes("src")) return true;
  return includeTests && segs.some((s) => s === "tests" || s === "benches" || s === "examples");
}

// ---------- GitHub ----------
function parseRepo(input) {
  let s = input.trim().replace(/\.git$/, "").replace(/\/+$/, "");
  s = s.replace(/^https?:\/\/(www\.)?github\.com\//, "").replace(/^github\.com\//, "");
  const parts = s.split("/").filter(Boolean);
  if (parts.length < 2) return null;
  const [owner, repo] = parts;
  let ref = null, sub = "";
  if (parts[2] === "tree" && parts[3]) {
    ref = parts[3];
    sub = parts.slice(4).join("/");
  }
  if (!/^[\w.-]+$/.test(owner) || !/^[\w.-]+$/.test(repo)) return null;
  return { owner, repo, ref, sub };
}

async function gh(url) {
  const r = await fetch(url, { headers: { Accept: "application/vnd.github+json" } });
  if (r.status === 404) throw new Error("Repository not found. Is it public?");
  if (r.status === 403 || r.status === 429) {
    throw new Error("GitHub's rate limit for anonymous requests was reached (60 per hour). Try again later, or use the Folder tab.");
  }
  if (!r.ok) throw new Error(`GitHub answered ${r.status}.`);
  return r.json();
}

async function fromGitHub(input, includeTests) {
  const o = parseRepo(input);
  if (!o) throw new Error("Enter a repository as owner/repo or a github.com link.");
  status(`Looking up ${o.owner}/${o.repo}…`);
  if (!o.ref) {
    const meta = await gh(`https://api.github.com/repos/${o.owner}/${o.repo}`);
    o.ref = meta.default_branch;
  }
  const tree = await gh(`https://api.github.com/repos/${o.owner}/${o.repo}/git/trees/${encodeURIComponent(o.ref)}?recursive=1`);
  const prefix = o.sub ? o.sub + "/" : "";
  let paths = tree.tree
    .filter((t) => t.type === "blob" && t.path.startsWith(prefix))
    .map((t) => t.path)
    .filter((p) => wanted(p.slice(prefix.length), includeTests));
  const notes = [];
  if (tree.truncated) notes.push("GitHub returned a partial file list for this very large repository.");
  if (paths.length > MAX_FILES) {
    notes.push(`Only the first ${MAX_FILES} of ${paths.length} files were read.`);
    paths = paths.slice(0, MAX_FILES);
  }
  if (!paths.some((p) => p.endsWith(".rs") || p.endsWith(".rt") || p.endsWith("Cargo.toml"))) {
    throw new Error("No Rust files found in that repository.");
  }
  const files = {};
  let done = 0;
  const queue = [...paths];
  async function worker() {
    while (queue.length) {
      const p = queue.shift();
      const url = `https://raw.githubusercontent.com/${o.owner}/${o.repo}/${encodeURIComponent(o.ref)}/${p.split("/").map(encodeURIComponent).join("/")}`;
      const r = await fetch(url);
      if (r.ok) files[p.slice(prefix.length)] = await r.text();
      done++;
      if (done % 10 === 0 || done === paths.length) status(`Reading files ${done} / ${paths.length}…`);
    }
  }
  await Promise.all(Array.from({ length: CONCURRENCY }, worker));
  return { files, origin: o, notes };
}

// ---------- folder ----------
async function fromFolder(includeTests) {
  const list = [...$("#folder").files];
  if (!list.length) throw new Error("Choose a folder first.");
  const files = {};
  const picked = list.filter((f) => {
    const rel = f.webkitRelativePath.split("/").slice(1).join("/");
    return wanted(rel, includeTests);
  });
  if (!picked.length) throw new Error("No Cargo.toml or Rust files found in that folder.");
  const notes = [];
  const use = picked.slice(0, MAX_FILES * 2);
  if (picked.length > use.length) notes.push(`Only the first ${use.length} of ${picked.length} files were read.`);
  let done = 0;
  for (const f of use) {
    files[f.webkitRelativePath.split("/").slice(1).join("/")] = await f.text();
    if (++done % 50 === 0) status(`Reading files ${done} / ${use.length}…`);
  }
  return { files, origin: null, notes };
}

function fromPaste() {
  const code = $("#code").value;
  if (!code.trim()) throw new Error("Paste some Rust code first.");
  return { files: { "main.rs": code }, origin: null, notes: [] };
}

// ---------- run ----------
$("#form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const includeTests = $("#tests").checked;
  const go = $("#go");
  go.disabled = true;
  $("#result").classList.add("hidden");
  try {
    await ready;
    const got = tab === "github" ? await fromGitHub($("#repo").value, includeTests)
      : tab === "folder" ? await fromFolder(includeTests)
      : fromPaste();
    status("Checking…");
    await new Promise((r) => setTimeout(r, 0));
    const json = JSON.stringify(got.files);
    const report = JSON.parse(check(json, includeTests));
    lastFiles = { json, includeTests };
    lastOrigin = got.origin;
    render(report, got.notes);
    status("");
    if (got.origin) {
      const q = `${got.origin.owner}/${got.origin.repo}`;
      history.replaceState(null, "", `?repo=${encodeURIComponent(q)}${includeTests ? "&tests=1" : ""}`);
    }
  } catch (err) {
    status(String(err.message || err), true);
  } finally {
    go.disabled = false;
  }
});

function link(file, line) {
  if (!lastOrigin) return null;
  const o = lastOrigin;
  const path = (o.sub ? o.sub + "/" : "") + file;
  return `https://github.com/${o.owner}/${o.repo}/blob/${encodeURIComponent(o.ref)}/${path.split("/").map(encodeURIComponent).join("/")}#L${line}`;
}

const BY_NAME = new Set(["R011Dependency", "R106DevDependency"]);

function render(r, notes) {
  const s = r.summary;
  const groups = new Map();
  for (const p of r.packages) for (const f of p.findings) {
    if (!groups.has(f.rule)) groups.set(f.rule, []);
    groups.get(f.rule).push(f);
  }
  const ids = [...groups.keys()].sort();
  const costs = r.packages.reduce((a, p) => {
    for (const [k, v] of Object.entries(p.costs)) a[k] = (a[k] || 0) + v;
    return a;
  }, {});

  const bad = s.blockers > 0;
  let h = `<div class="verdict ${bad ? "bad" : "good"}">
    <div><h2>${bad ? "✗ Not ready" : "✓ Ready for the Rust dialect"}</h2>
    <div class="sub">${esc(r.target)} · ${plural(s.files_scanned, "file")} scanned${bad ? "" : " · estimate"}</div></div>
    <div class="stats">
      <div class="stat r"><b>${n(s.blockers)}</b><span>blockers</span></div>
      <div class="stat a"><b>${n(s.behavior_changes)}</b><span>behavior</span></div>
      <div class="stat v"><b>${n(s.proof_obligations)}</b><span>obligations</span></div>
    </div></div>`;

  for (const [sev, label, cls] of [["blocker", "Blockers", "r"], ["behavior", "Behavior changes", "a"]]) {
    const mine = ids.filter((id) => r.rules[id].severity === sev);
    if (!mine.length) continue;
    h += `<h3 class="group ${cls}">${label}</h3>`;
    for (const id of mine) {
      const info = r.rules[id];
      const fs = groups.get(id);
      h += `<article class="rule ${sev}"><header><div><span class="code">${esc(info.code)}</span><span class="title">${esc(stripTicks(info.title))}</span></div><span class="count">×${n(fs.length)}</span></header>`;
      if (BY_NAME.has(id)) {
        h += `<div class="names">${fs.map((f) => esc(f.detail)).join(", ")}</div>`;
      } else {
        h += `<ul class="locs">` + fs.map((f, i) => {
          const url = link(f.file, f.line);
          const at = `${esc(f.file)}:${f.line}`;
          return `<li${i >= 5 ? ' class="hidden extra"' : ""}>${url ? `<a class="at" href="${esc(url)}" target="_blank" rel="noopener">${at}</a>` : `<span class="at">${at}</span>`}${esc(f.detail)}</li>`;
        }).join("") + `</ul>`;
        if (fs.length > 5) h += `<button class="more" type="button">show ${n(fs.length - 5)} more</button>`;
      }
      h += `<p class="why">${esc(stripTicks(info.why))}</p><p class="fix"><b>Fix:</b> ${esc(stripTicks(info.fix))}</p>
        <div class="links"><a href="${esc(info.guide)}" target="_blank" rel="noopener">Learn why →</a><a href="${esc(info.source)}" target="_blank" rel="noopener">Rattle source</a></div></article>`;
    }
  }

  const rows = [
    [costs.arithmetic, "+ - *", "prove no overflow"],
    [costs.division, "/ %", "prove the divisor isn't zero and no overflow"],
    [costs.shifts, "<< >>", "prove the shift is in range"],
    [costs.indexing, "a[i]", "prove the index is in bounds"],
    [costs.slicing, "a[i..j]", "prove the range is in bounds"],
    [costs.casts, "as", "prove the value fits"],
    [costs.unsafe_blocks, "unsafe { }", "write a separation-logic proof by hand"],
    [costs.linear_types, "non-Copy types", "add #[derive(Drop)] or consume exactly once"],
    [costs.functions, "functions", "could each carry a contract"],
  ];
  h += `<h3 class="group v">If you moved to plain Rattle</h3><table class="costs">` +
    rows.map(([k, w, y]) => `<tr><td class="n">${n(k || 0)}</td><td class="w">${esc(w)}</td><td class="y">${esc(y)}</td></tr>`).join("") +
    `</table><p class="note">Lower bounds: code inside most macro calls isn't counted. In the Rust dialect these operators panic at run time instead, so none of this blocks a first port.</p>`;

  h += `<div class="share"><button type="button" id="copy-md">Copy Markdown report</button><button type="button" id="copy-badge">Copy README badge</button><button type="button" id="dl-json">Download JSON</button>${lastOrigin ? '<button type="button" id="copy-link">Copy link to this check</button>' : ""}</div>`;
  const skipped = r.packages.flatMap((p) => p.parse_errors);
  const extra = [...notes, ...skipped.slice(0, 5).map((e) => "Skipped " + e)];
  if (skipped.length > 5) extra.push(`… and ${skipped.length - 5} more skipped files`);
  if (extra.length) h += `<div class="skipped">${extra.map(esc).join("<br>")}</div>`;

  const el = $("#result");
  el.innerHTML = h;
  el.classList.remove("hidden");
  el.querySelectorAll(".more").forEach((b) =>
    b.addEventListener("click", () => {
      b.previousElementSibling.querySelectorAll(".extra").forEach((li) => li.classList.remove("hidden"));
      b.remove();
    })
  );
  $("#copy-md").addEventListener("click", (e) => copy(check_markdown(lastFiles.json, lastFiles.includeTests), e.target));
  $("#copy-badge").addEventListener("click", (e) => {
    const msg = bad ? `${s.blockers}%20blocker${s.blockers === 1 ? "" : "s"}` : "dialect%20ready";
    copy(`[![rattle-ready](https://img.shields.io/badge/rattle--ready-${msg}-${bad ? "red" : "brightgreen"})](https://jenak26.github.io/rattle-ready/)`, e.target);
  });
  $("#dl-json").addEventListener("click", () => {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([JSON.stringify(r, null, 2)], { type: "application/json" }));
    a.download = "rattle-ready.json";
    a.click();
  });
  if (lastOrigin) $("#copy-link").addEventListener("click", (e) => copy(location.href, e.target));
  el.scrollIntoView({ behavior: "smooth", block: "start" });
}

function stripTicks(s) {
  return s.replace(/`/g, "");
}

async function copy(text, btn) {
  try {
    await navigator.clipboard.writeText(text);
    const old = btn.textContent;
    btn.textContent = "Copied ✓";
    setTimeout(() => (btn.textContent = old), 1400);
  } catch {
    prompt("Copy this:", text);
  }
}

// ---------- deep links: ?repo=owner/repo ----------
const params = new URLSearchParams(location.search);
if (params.get("repo")) {
  $("#repo").value = params.get("repo");
  if (params.get("tests") === "1") $("#tests").checked = true;
  $("#form").requestSubmit();
}
