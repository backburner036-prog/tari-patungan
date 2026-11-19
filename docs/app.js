// Patungan demo UI — walletless simulation of the on-chain template.
// No keys, no network, no real TARI. The "On-chain" tab explains the live path.
import { PatunganSim, STATUS_OPEN, STATUS_RELEASED, STATUS_CANCELLED } from "./sim.js";
import { ONCHAIN } from "./config.js";

const ACCOUNTS = ["organizer", "seller", "alice", "bob", "mallory"];
const START_BALANCE = 5000;
const START_EPOCH = 10;

let balances = {};
let pot = null;
let activeAccount = "alice";

function resetBalances() {
  balances = Object.fromEntries(ACCOUNTS.map((a) => [a, START_BALANCE]));
}

function el(id) {
  return document.getElementById(id);
}

function fmt(n) {
  return n.toLocaleString("en-US");
}

function statusBadge(status) {
  const map = {
    [STATUS_OPEN]: ["Open", "#1a7f37", "#d1f0d8"],
    [STATUS_RELEASED]: ["Released", "#8250df", "#e8ddf7"],
    [STATUS_CANCELLED]: ["Cancelled", "#cf222e", "#ffebe9"],
  };
  const [label, fg, bg] = map[status];
  return `<span style="background:${bg};color:${fg};padding:2px 10px;border-radius:999px;font-weight:600">${label}</span>`;
}

function renderAccounts() {
  el("accounts").innerHTML = ACCOUNTS.map(
    (a) => `
    <button class="acct ${a === activeAccount ? "active" : ""}" data-acct="${a}">
      <strong>${a}</strong>
      <span>${fmt(balances[a])} TARI</span>
      ${a === "organizer" ? '<em>opens pots</em>' : ""}
      ${a === "seller" ? '<em>receives pots</em>' : ""}
    </button>`
  ).join("");
  document.querySelectorAll(".acct").forEach((b) =>
    b.addEventListener("click", () => {
      activeAccount = b.dataset.acct;
      render();
    })
  );
}

function renderPot() {
  const box = el("pot");
  if (!pot) {
    box.innerHTML = `<p class="muted">No pot yet. Create one above — or use the example values and press “Open pot”.</p>`;
    return;
  }
  const info = pot.info();
  const pct = Math.min(100, Math.round((info.totalRaised / info.goal) * 100));
  const rows = info.contributors
    .map(
      (c) => `<tr><td>${c.account}</td><td style="text-align:right">${fmt(c.amount)} TARI</td></tr>`
    )
    .join("");
  box.innerHTML = `
    <h2>${escapeHtml(info.title)}</h2>
    <p>${statusBadge(info.status)}
      <span class="muted">goal ${fmt(info.goal)} TARI · deadline epoch ${info.deadlineEpoch} · current epoch ${info.currentEpoch}</span>
    </p>
    <div class="bar"><div style="width:${pct}%"></div></div>
    <p><strong>${fmt(info.totalRaised)} / ${fmt(info.goal)} TARI</strong> (${pct}%) · ${info.contributorCount} contributor(s) · vault ${fmt(info.vault)} TARI</p>
    <p class="muted">Organizer: ${info.organizer} · Seller: ${info.seller}</p>
    <table>
      <thead><tr><th>Contributor</th><th style="text-align:right">Contributed</th></tr></thead>
      <tbody>${rows || '<tr><td colspan="2" class="muted">Nobody yet — be the first.</td></tr>'}</tbody>
    </table>
    <div class="actions">
      <label>Amount (TARI) <input id="amount" type="number" min="1" value="100"></label>
      <button id="btn-contribute">Contribute</button>
      <button id="btn-release">Release to seller</button>
      <button id="btn-refund">Refund me</button>
      <button id="btn-cancel">Cancel pot (organizer)</button>
    </div>
    <div class="epoch">
      <span>Epoch ${info.currentEpoch} (about 20 min each on mainnet)</span>
      <button id="btn-epoch1">+1 epoch</button>
      <button id="btn-epoch5">+5 epochs</button>
    </div>
    <p id="msg" class="msg"></p>
  `;
  el("btn-contribute").addEventListener("click", () => {
    const amount = Number(el("amount").value);
    act(() => {
      if (amount > balances[activeAccount]) throw new Error("not enough balance (demo)");
      pot.contribute(activeAccount, amount);
      balances[activeAccount] -= amount;
    });
  });
  el("btn-release").addEventListener("click", () =>
    act(() => {
      const paid = pot.release();
      balances[pot.seller] += paid;
    })
  );
  el("btn-refund").addEventListener("click", () =>
    act(() => {
      const back = pot.refund(activeAccount);
      balances[activeAccount] += back;
      if (back === 0) flash("Nothing to refund for " + activeAccount + ".");
    })
  );
  el("btn-cancel").addEventListener("click", () =>
    act(() => pot.cancel(activeAccount === pot.organizer))
  );
  el("btn-epoch1").addEventListener("click", () => act(() => advanceEpoch(1)));
  el("btn-epoch5").addEventListener("click", () => act(() => advanceEpoch(5)));
}

function advanceEpoch(n) {
  pot.currentEpoch += n;
  pot.log(`— epoch ${pot.currentEpoch} —`, `time passed (+${n} epoch${n > 1 ? "s" : ""})`);
}

function act(fn) {
  try {
    fn();
    flash("");
  } catch (e) {
    flash("Rejected: " + e.message, true);
  }
  render();
}

function flash(msg, isError = false) {
  const m = el("msg");
  if (!m) return;
  m.textContent = msg;
  m.style.color = isError ? "#cf222e" : "#1a7f37";
}

function renderLog() {
  const log = el("log");
  if (!pot) {
    log.innerHTML = `<p class="muted">Actions you take appear here with the exact Ootle call they map to.</p>`;
    return;
  }
  log.innerHTML = pot.events
    .slice()
    .reverse()
    .map(
      (e) => `<div class="logrow"><code>${escapeHtml(e.call)}</code><span>${escapeHtml(e.note)}</span><em>epoch ${e.epoch}</em></div>`
    )
    .join("") || `<p class="muted">No actions yet.</p>`;
}

function render() {
  renderAccounts();
  renderPot();
  renderLog();
}

function escapeHtml(s) {
  return s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

// Create-pot form
el("create").addEventListener("submit", (e) => {
  e.preventDefault();
  const title = el("f-title").value.trim();
  const goal = Number(el("f-goal").value);
  const deadlineIn = Number(el("f-deadline").value);
  try {
    pot = new PatunganSim({
      organizer: "organizer",
      seller: "seller",
      title,
      goal,
      deadlineEpoch: START_EPOCH + deadlineIn,
      currentEpoch: START_EPOCH,
    });
    pot.log("pot.new(...)", `pot opened: goal ${fmt(goal)} TARI, deadline epoch ${START_EPOCH + deadlineIn}`);
    flash("");
  } catch (err) {
    flash("Rejected: " + err.message, true);
    return;
  }
  render();
});

el("btn-reset").addEventListener("click", () => {
  resetBalances();
  pot = null;
  render();
});

// Tabs
document.querySelectorAll(".tab").forEach((t) =>
  t.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((x) => x.classList.remove("active"));
    t.classList.add("active");
    el("tab-sim").hidden = t.dataset.tab !== "sim";
    el("tab-chain").hidden = t.dataset.tab !== "chain";
  })
);

// On-chain tab content
el("chain-body").innerHTML = `
  <p>The template is written and tested, but <strong>not published yet</strong> — publishing
  costs real TARI and needs a wallet signature, so it is a deliberate human step, not
  something this demo does for you.</p>
  <ol>
    <li>Build the WASM: <code>cd template && cargo build --release --target wasm32-unknown-unknown</code></li>
    <li>Publish it from the Tari wallet web UI (Sapient or Tari Universe) on Esmeralda, then mainnet.
        A ~72 KiB binary costs about 0.61 TARI to publish.</li>
    <li>Paste the resulting <code>template_…</code> address into <code>docs/config.js</code> and this
        tab lights up the live path (connect via <code>window.tari</code>, read the epoch, open a
        pot, contribute, release, refund).</li>
  </ol>
  <p>Current config: network <code>${escapeHtml(ONCHAIN.network)}</code> ·
  template <code>${ONCHAIN.templateAddress ? escapeHtml(ONCHAIN.templateAddress) : "(not published yet)"}</code></p>
  <p class="muted">Never put a key, a seed, or a payment address in this repository.</p>
`;

resetBalances();
el("f-deadline").value = 10;
render();
