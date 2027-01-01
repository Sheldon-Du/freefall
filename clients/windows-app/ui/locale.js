// Shared by the panel, approval window and screen overlay.
"use strict";
const ui = (() => {
  let language = "zh-CN";
  let theme = "system";
  const system = matchMedia("(prefers-color-scheme: dark)");
  const t = (zh, en) => {
    if (language === "zh-TW") return traditionalChinese.get(zh) ?? zh;
    return language === "en" ? en : zh;
  };
  const labels = {
    Connecting: ["连接大脑…", "Connecting…"], Capturing: ["截取共享画面…", "Capturing screen…"],
    Submitted: ["已发送，等待接收…", "Submitted…"], Recording: ["录音中，松开发送…", "Recording… Release to send"],
    Thinking: ["思考中…", "Thinking…"], Working: ["执行中…", "Working…"], Listening: ["待命", "Ready"],
    Paused: ["已暂停", "Paused"], Waiting: ["等待中…", "Waiting…"], Checking: ["检查中…", "Checking…"],
    Transcribing: ["识别语音…", "Transcribing…"], Done: ["完成", "Done"], "Waiting for you": ["等待确认", "Waiting for approval"],
  };
  const messages = new Map([
    ["大脑还在启动，请稍等几秒", "The engine is starting. Try again in a few seconds."],
    ["先输入要做的事", "Enter a task first."],
    ["接管模式需要先在设置里阅读并同意说明", "Read and accept the Drive instructions in Settings first."],
    ["后台模式只能操作一个应用：先在“共享范围”里选一个应用", "Select an app for Background mode first."],
    ["未能确认 Windows 记事本在前台，已停止，避免在其他窗口输入。", "Stopped because Windows Notepad is not in the foreground."],
    ["已停止", "Stopped"], ["完成", "Done"], ["任务被大脑停止", "Task stopped by the engine"],
    ["已授权本次任务，结束后自动失效", "Approved for this task only"],
    ["本次任务逐步确认", "Step-by-step approval enabled"],
    ["本次任务未授权或已超时，未执行操作", "Approval declined or timed out. No actions taken."],
    ["已打开 Windows 记事本", "Opened Windows Notepad"],
    ["已打开并核对 Windows 记事本（notepad.exe）", "Opened and verified Windows Notepad (notepad.exe)"],
    ["你按了两次 Esc，已全部停止", "Stopped by double Esc"],
    ["本次未执行鼠标、键盘或控件操作", "No mouse, keyboard or control actions were performed."],
    ["操作已执行（离线判断模型未核对最终画面）", "Actions executed (offline decider could not verify the final screen)."],
    ["共享整个主屏幕", "Entire primary display"], ["刚刚录制的语音指令", "The voice request you just recorded"],
    ["接管", "Drive"], ["后台", "Background"],
    ["上一个任务还在进行，先停止它", "Stop the current task first."],
    ["录音超时，已取消。请按住说话，松开后发送。", "Recording timed out. Hold to talk and release to send."],
    ["按住时间太短，没有录到声音：请持续按住「按住说话」按钮或按住快捷键，说完再松开。", "Hold the talk button or shortcut longer while speaking, then release to send."],
    ["audio_empty: No audio: hold the talk keys", "No audio captured — hold the talk button or shortcut while speaking."],
    ["audio_busy: Still transcribing, try again", "Still transcribing the previous recording. Try again."],
    ["audio: No speech heard", "No speech detected in the recording."],
    ["没有获取到首帧，请检查共享范围和目标窗口是否可见，再试一次。", "No frame captured. Check the selected scope and window visibility."],
    ["大脑在 15 秒内没有接收任务。请点击右上角状态，查看日志并重启大脑。", "No acknowledgement after 15 seconds. Open the status menu to check logs and restart."],
    ["模型 20 秒没有回应：本机大模型看一张截图可能要几十秒，请稍等；一直没反应就点右上角“就绪”看大脑日志。", "No reply after 20 seconds. Local models can take longer. Open the status menu to view logs."],
  ]);
  function message(s) {
    if (!s) return s;
    if (language === "zh-CN") {
      if (s === "audio_empty: No audio: hold the talk keys") return "没有录到声音（请持续按住说话按钮或快捷键）";
      if (s === "audio_busy: Still transcribing, try again") return "上一条语音还在识别中，请稍后再试";
      if (s === "audio: No speech heard") return "录到了声音，但没有听出人声";
      return s;
    }
    if (language === "zh-TW") {
      if (traditionalChinese.has(s)) return traditionalChinese.get(s);
      if (s.startsWith("LocModel 里正在运行的模型不能看图")) {
        return "請在 LocModel 選擇可辨識圖片的視覺模型並載入視覺元件（mmproj）。";
      }
      // Keep app names and diagnostic details intact.
      return s.replace(/^只共享 (.+) 的窗口$/, "只分享 $1 的視窗")
        .replace(/^超过 (\d+) 秒，任务已结束$/, "超過 $1 秒，任務已結束")
        .replace(/^大脑没有运行：在设置里保存一次可重新启动$/, "引擎尚未執行，請在設定中儲存一次以重新啟動")
        .replace(/^大脑没有运行：/, "引擎尚未執行 · ")
        .replace(/^找不到正在运行的 /, "找不到正在執行的 ")
        .replace(/^已松开: /, "已放開 · ")
        .replace(/^启动系统记事本失败：/, "啟動系統記事本失敗 · ")
        .replace(/^打开麦克风失败: /, "開啟麥克風失敗 · ")
        .replace(/^麦克风: /, "麥克風 · ")
        .replace(/^麦克风采集失败（当前设备：(.+)）：/, "麥克風擷取失敗（目前裝置：$1）：")
        .replace(/^麦克风采集失败：/, "麥克風擷取失敗：")
        .replace(/^麦克风没有采集到音频数据（当前设备：(.+)）：请检查 Windows 默认输入设备、麦克风权限或重新插拔麦克风。$/, "麥克風未擷取到音訊資料（目前裝置：$1）：請檢查 Windows 預設輸入裝置、麥克風權限或重新插拔麥克風。")
        .replace(/^麦克风没有采集到音频数据：请检查 Windows 默认输入设备、麦克风权限或重新插拔麦克风。$/, "麥克風未擷取到音訊資料：請檢查 Windows 預設輸入裝置、麥克風權限或重新插拔麥克風。")
        .replace(/^麦克风采集到的全是静音（当前设备：(.+)）：请检查麦克风是否静音、Windows 默认输入设备是否选对，或在系统声音设置中测试麦克风。$/, "麥克風擷取到的全是靜音（目前裝置：$1）：請檢查麥克風是否靜音、Windows 預設輸入裝置是否正確，或在系統音效設定中測試麥克風。")
        .replace(/^麦克风采集到的全是静音：请检查麦克风是否静音、Windows 默认输入设备是否选对，或在系统声音设置中测试麦克风。$/, "麥克風擷取到的全是靜音：請檢查麥克風是否靜音、Windows 預設輸入裝置是否正確，或在系統音效設定中測試麥克風。")
        .replace(/^凭据管理器拒绝保存 (.+)，本次运行有效$/, "認證管理員無法儲存 $1，僅本次執行有效");
    }
    if (s.startsWith("LocModel 里正在运行的模型不能看图")) return "Choose a vision model in LocModel and load its vision component (mmproj).";
    return messages.get(s) || s
      .replace(/^大脑没有运行：/, "Engine offline · ")
      .replace("在设置里保存一次可重新启动", "Save in Settings to restart")
      .replace(/^找不到正在运行的 /, "App not running · ")
      .replace(/^只共享 (.+) 的窗口$/, "Only $1")
      .replace(/^超过 (\d+) 秒，任务已结束$/, "Time limit reached ($1 s)")
      .replace(/^已松开: /, "Released: ")
      .replace(/^麦克风采集失败（当前设备：(.+)）：/, "Microphone capture failed ($1): ")
      .replace(/^麦克风采集失败：/, "Microphone capture failed: ")
      .replace(/^麦克风没有采集到音频数据（当前设备：(.+)）：.+$/, "No audio received from microphone ($1). Check your Windows default input device and microphone permissions.")
      .replace(/^麦克风没有采集到音频数据：.+$/, "No audio received from microphone. Check your Windows default input device and microphone permissions.")
      .replace(/^麦克风采集到的全是静音（当前设备：(.+)）：.+$/, "Microphone captured only silence ($1). Check if the microphone is muted or wrong input device is selected.")
      .replace(/^麦克风采集到的全是静音：.+$/, "Microphone captured only silence. Check if the microphone is muted or wrong input device is selected.");
  }
  const dark = () => theme === "dark" || (theme === "system" && system.matches);
  function paint() {
    document.documentElement.dataset.scheme = dark() ? "dark" : "light";
  }
  function apply(lang, color) {
    language = ["zh-TW", "en"].includes(lang) ? lang : "zh-CN";
    theme = color || "system";
    document.documentElement.lang = language;
    paint();
    for (const [attr, property] of [["en", "textContent"], ["title", "title"], ["placeholder", "placeholder"]]) {
      for (const node of document.querySelectorAll("[data-" + attr + "]")) {
        const saved = "zh" + attr;
        if (!(saved in node.dataset)) node.dataset[saved] = node[property];
        node[property] = t(node.dataset[saved], node.dataset[attr]);
        if (property === "title") node.setAttribute("aria-label", node.title);
      }
    }
  }
  // Register before fetching so a slow initial response cannot overwrite a newer choice.
  async function follow() {
    let updated = false;
    await window.__TAURI__.event.listen("appearance", e => { updated = true; apply(...e.payload); });
    const prefs = await window.__TAURI__.core.invoke("get_appearance");
    if (!updated) apply(...prefs);
  }
  system.addEventListener("change", paint);
  paint();
  return { t, message, apply, follow, dark, label: key => labels[key] ? t(...labels[key]) : key };
})();
