import { invoke } from "@tauri-apps/api/core";

const statusEl = document.getElementById("status");

async function waitForService() {
  try {
    // 调用 Rust 后端，等待 kimi web 服务就绪（最多约 60 秒）
    await invoke("wait_for_kimi");
    statusEl.textContent = "服务已就绪，正在跳转...";
    // 跳转到 kimi web 前端页面
    window.location.href = "http://localhost:5494";
  } catch (err) {
    console.error("Failed to start kimi web:", err);
    statusEl.innerHTML = `<span class="error">启动失败：${err}</span>`;
  }
}

waitForService();
