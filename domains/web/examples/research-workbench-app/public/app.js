const statsNode = document.querySelector("#stats");
const tasksNode = document.querySelector("#tasks");
const errorNode = document.querySelector("#error");
const searchNode = document.querySelector("#search");
const form = document.querySelector("#create-form");
const titleNode = document.querySelector("#title");
const priorityNode = document.querySelector("#priority");

const showError = (message) => {
  errorNode.textContent = message;
  errorNode.classList.toggle("hidden", !message);
};

async function request(path, options) {
  const response = await fetch(path, options);
  const body = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(body?.error?.message ?? `HTTP ${response.status}`);
  return body;
}

async function refresh() {
  try {
    const query = encodeURIComponent(searchNode.value.trim());
    const [tasks, stats] = await Promise.all([
      request(`/api/tasks?q=${query}`),
      request("/api/stats"),
    ]);
    statsNode.textContent = `总数 ${stats.total} · 待办 ${stats.byStatus.open} · 进行中 ${stats.byStatus.doing} · 完成 ${stats.byStatus.done}`;
    tasksNode.replaceChildren(
      ...tasks.tasks.map((task) => {
        const item = document.createElement("li");
        const label = document.createElement("span");
        label.textContent = `${task.title} · ${task.priority} · ${task.status}`;
        item.append(label);
        if (task.status !== "done") {
          const button = document.createElement("button");
          button.type = "button";
          button.textContent = task.status === "open" ? "开始" : "完成";
          button.addEventListener("click", async () => {
            try {
              await request(`/api/tasks/${task.id}/status`, {
                method: "PATCH",
                headers: { "content-type": "application/json" },
                body: JSON.stringify({ status: task.status === "open" ? "doing" : "done" }),
              });
              showError("");
              await refresh();
            } catch (error) {
              showError(error.message);
            }
          });
          item.append(button);
        }
        return item;
      }),
    );
  } catch (error) {
    showError(error.message);
  }
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  try {
    await request("/api/tasks", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ title: titleNode.value, priority: priorityNode.value }),
    });
    titleNode.value = "";
    showError("");
    await refresh();
  } catch (error) {
    showError(error.message);
  }
});
searchNode.addEventListener("input", refresh);
refresh();
