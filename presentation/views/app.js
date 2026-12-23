const invoke = (cmd, args = {}) => {
  if (!window.__TAURI__ || !window.__TAURI__.core) {
    return Promise.reject("Tauri runtime is not available");
  }
  return window.__TAURI__.core.invoke(cmd, args);
};

const state = {
  clients: [],
  orders: [],
  payments: [],
  activities: [],
};

function showToast(message, isError = false) {
  const toast = document.getElementById("toast");
  toast.textContent = message;
  toast.classList.remove("hidden", "error");
  if (isError) toast.classList.add("error");
  setTimeout(() => toast.classList.add("hidden"), 3200);
}

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function renderSelectOptions() {
  const clientOptions = state.clients
    .map((c) => `<option value="${c.id}">#${c.id} - ${escapeHtml(c.name)}</option>`)
    .join("");
  document.getElementById("order-client-select").innerHTML =
    clientOptions || '<option value="">Create a client first</option>';
  document.getElementById("activity-client-select").innerHTML =
    clientOptions || '<option value="">Create a client first</option>';

  const orderOptions = state.orders
    .map((o) => `<option value="${o.id}">#${o.id} - ${escapeHtml(o.service)}</option>`)
    .join("");
  document.getElementById("payment-order-select").innerHTML =
    orderOptions || '<option value="">Create an order first</option>';
}

function renderStats() {
  document.getElementById("stat-clients").textContent = state.clients.length;
  document.getElementById("stat-orders").textContent = state.orders.length;
  const orderSum = state.orders.reduce((sum, o) => sum + o.total_amount, 0);
  const paymentSum = state.payments.reduce((sum, p) => sum + p.amount, 0);
  document.getElementById("stat-order-total").textContent = `$${orderSum.toLocaleString()}`;
  document.getElementById("stat-payment-total").textContent = `$${paymentSum.toLocaleString()}`;
}

function renderTables() {
  document.getElementById("clients-body").innerHTML = state.clients
    .map(
      (c) => `
      <tr>
        <td>${c.id}</td>
        <td>${escapeHtml(c.name)}</td>
        <td>${escapeHtml(c.company)}</td>
        <td>${escapeHtml(c.email)}<br/><small>${escapeHtml(c.phone)}</small></td>
        <td><span class="badge ${c.status ? "" : "inactive"}">${c.status ? "Active" : "Inactive"}</span></td>
        <td><button class="btn-danger" data-delete-client="${c.id}">Delete</button></td>
      </tr>`
    )
    .join("");

  document.getElementById("orders-body").innerHTML = state.orders
    .map(
      (o) => `
      <tr>
        <td>${o.id}</td>
        <td>#${o.client_id}</td>
        <td>${escapeHtml(o.service)}<br/><small>${escapeHtml(o.description)}</small></td>
        <td>$${o.total_amount.toLocaleString()}</td>
        <td><span class="badge ${o.status ? "" : "inactive"}">${o.status ? "Active" : "Closed"}</span></td>
        <td><button class="btn-danger" data-delete-order="${o.id}">Delete</button></td>
      </tr>`
    )
    .join("");

  document.getElementById("payments-body").innerHTML = state.payments
    .map(
      (p) => `
      <tr>
        <td>${p.id}</td>
        <td>#${p.order_id}</td>
        <td>$${p.amount.toLocaleString()}</td>
        <td>${escapeHtml(p.payment_method)}</td>
        <td>${escapeHtml(p.reference)}</td>
        <td><button class="btn-danger" data-delete-payment="${p.id}">Delete</button></td>
      </tr>`
    )
    .join("");

  document.getElementById("activities-body").innerHTML = state.activities
    .map(
      (a) => `
      <tr>
        <td>${a.id}</td>
        <td>#${a.client_id}</td>
        <td>${escapeHtml(a.activity_type)}</td>
        <td>${escapeHtml(a.description)}</td>
        <td><button class="btn-danger" data-delete-activity="${a.id}">Delete</button></td>
      </tr>`
    )
    .join("");

  renderSelectOptions();
  renderStats();
}

async function refreshAll() {
  try {
    const [clients, orders, payments, activities] = await Promise.all([
      invoke("tauri_list_clients"),
      invoke("tauri_list_orders"),
      invoke("tauri_list_payments"),
      invoke("tauri_list_activities"),
    ]);
    state.clients = clients;
    state.orders = orders;
    state.payments = payments;
    state.activities = activities;
    renderTables();
  } catch (err) {
    showToast(String(err), true);
  }
}

document.querySelectorAll(".nav-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".nav-btn").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    document.getElementById(`tab-${btn.dataset.tab}`).classList.add("active");
  });
});

document.querySelectorAll('[data-refresh="all"]').forEach((btn) => {
  btn.addEventListener("click", refreshAll);
});

document.getElementById("client-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const fd = new FormData(e.target);
  try {
    await invoke("tauri_create_client", {
      input: {
        id: null,
        name: fd.get("name"),
        phone: fd.get("phone"),
        email: fd.get("email"),
        company: fd.get("company"),
        status: fd.get("status") === "on",
      },
    });
    e.target.reset();
    showToast("Client saved");
    await refreshAll();
  } catch (err) {
    showToast(String(err), true);
  }
});

document.getElementById("order-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const fd = new FormData(e.target);
  try {
    await invoke("tauri_create_order", {
      input: {
        id: null,
        client_id: Number(fd.get("client_id")),
        service: fd.get("service"),
        description: fd.get("description"),
        total_amount: Number(fd.get("total_amount")),
        status: fd.get("status") === "on",
        due_date: null,
      },
    });
    e.target.reset();
    showToast("Order saved");
    await refreshAll();
  } catch (err) {
    showToast(String(err), true);
  }
});

document.getElementById("payment-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const fd = new FormData(e.target);
  try {
    await invoke("tauri_make_payment", {
      input: {
        id: null,
        order_id: Number(fd.get("order_id")),
        amount: Number(fd.get("amount")),
        payment_method: fd.get("payment_method"),
        reference: fd.get("reference"),
      },
    });
    e.target.reset();
    showToast("Payment recorded");
    await refreshAll();
  } catch (err) {
    showToast(String(err), true);
  }
});

document.getElementById("activity-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const fd = new FormData(e.target);
  try {
    await invoke("tauri_create_activity", {
      input: {
        id: null,
        client_id: Number(fd.get("client_id")),
        activity_type: fd.get("activity_type"),
        description: fd.get("description"),
      },
    });
    e.target.reset();
    showToast("Activity logged");
    await refreshAll();
  } catch (err) {
    showToast(String(err), true);
  }
});

document.addEventListener("click", async (e) => {
  const target = e.target;
  try {
    if (target.dataset.deleteClient) {
      await invoke("tauri_delete_client", { id: Number(target.dataset.deleteClient) });
      showToast("Client deleted");
      await refreshAll();
    } else if (target.dataset.deleteOrder) {
      await invoke("tauri_delete_order", { id: Number(target.dataset.deleteOrder) });
      showToast("Order deleted");
      await refreshAll();
    } else if (target.dataset.deletePayment) {
      await invoke("tauri_delete_payment", { id: Number(target.dataset.deletePayment) });
      showToast("Payment deleted");
      await refreshAll();
    } else if (target.dataset.deleteActivity) {
      await invoke("tauri_delete_activity", { id: Number(target.dataset.deleteActivity) });
      showToast("Activity deleted");
      await refreshAll();
    }
  } catch (err) {
    showToast(String(err), true);
  }
});

window.addEventListener("DOMContentLoaded", refreshAll);
