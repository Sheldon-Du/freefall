# Freefall Windows 中文桌面版（v0.6.0）

基于开源项目 [**walidboulanouar/freefall**](https://github.com/walidboulanouar/freefall)（v0.6.0，MIT License）与 [**lingdujieshuo/freefall-windows**](https://github.com/lingdujieshuo/freefall-windows)（MIT License）的 Tauri 2 Windows 桌面端架构适配构建，提供开箱即用的 **简体中文界面、「带我操作」屏幕指引、混合云端/本机视觉模型配置与中文按住说话** 体验。

---

## 核心特性

1. **四种清晰的操作模式（安全优先）**
   - **演练（`dry-run`）**：只规划并展示操作步骤，绝不实际点击或输入，适合首次测试。
   - **带我操作（`guide`）**：AI 用简体中文分步讲解并在透明浮层上标出下一步该点哪里（圆圈/箭头/高亮/光标提示），**由你亲自点击与输入，绝不代点**。
   - **后台（`background`）**：仅操作你在「共享范围」中选定的单个应用窗口，不占用你的鼠标和键盘。
   - **接管（`drive`）**：经你阅读说明并逐次授权后，直接控制鼠标和键盘执行操作；移动鼠标或敲击键盘即暂停，**连按两次 `Esc` 立即全部停止**。

2. **混合模型预设（云端 API + 本机模型）**
   - **本机模型（截图与数据不出本机）**：
     - **LocModel**（默认 `http://127.0.0.1:8686/v1`，支持一键自动检测运行中的视觉模型）
     - **Ollama**（`http://127.0.0.1:11434/v1`）
     - **LM Studio**（`http://127.0.0.1:1234/v1`）
     - **自定义本机 OpenAI 兼容地址**（如 llama.cpp / vLLM）
   - **云端 API（API Key 仅存 Windows 凭据管理器，不写任何明文配置文件）**：
     - OpenAI、Anthropic、Google Gemini、DeepSeek、OpenRouter
     - **硅基流动（SiliconFlow）**（`https://api.siliconflow.cn/v1`）
     - **阿里百炼（DashScope）**（`https://dashscope.aliyuncs.com/compatible-mode/v1`）
     - **自定义云端 OpenAI 兼容接口**

3. **中文语音输入（按住说话）**
   - 全局快捷键默认 **`Ctrl+Alt+Space`** 按住说话（或点击面板左下角麦克风按钮），默认识别语言 `zh`。
   - 支持在「设置 → 语音」中一键下载本机离线 **Whisper Small (250 MB)** / **Whisper Turbo (1.1 GB)**（支持国内镜像 `hf-mirror.com`，全程 SHA-256 校验，语音不出本机），也支持 OpenAI / DeepSeek / Gemini 云端转写。

4. **沿用上游 v0.6.0 全部安全机制**
   - 双向 HMAC 所有者令牌验证（`FREEFALL_OWNER_TOKEN`），仅服务当前启动它的桌面应用；
   - 仅监听本机回环地址（`127.0.0.1`），随主程序退出自动结束；
   - 密码管理器窗口自动涂黑、首次接管显式同意、任务级/逐步授权弹窗不抢占前台焦点、连按两次 `Esc` 急停。

---

## 快速上手（3 分钟开启第一次「带我操作」）

1. **启动软件**
   - **便携版**：解压 `Freefall-Windows-ZH-portable.zip`，直接双击运行 `freefall-desktop.exe`（同目录需保留 `brain/` 文件夹）。
   - **安装版**：运行 `Freefall-Windows-ZH-setup.exe`（用户级安装，无需管理员权限）。
   - 右上角状态指示灯变为绿色 **「就绪」** 即表示内嵌 Python 3.13 大脑已启动。
2. **配置模型**
   - 点击右上角齿轮进入 **「设置 → 模型」**：
     - **使用云端 API**：在「云端 API」分组中选择你的服务商（如 OpenAI / Gemini / DeepSeek / 硅基流动 / 阿里百炼 / OpenRouter），粘贴 API Key（自动安全写入 Windows 凭据管理器），确认视觉模型 ID 后点击 **「保存并重启大脑」**。
     - **使用本机模型**：先在 LocModel / Ollama / LM Studio 启动一个**带视觉能力的模型**（如 Qwen3-VL / Qwen3.5 / Gemma 4），选择对应服务商（LocModel 可直接点「检测 LocModel」），点击 **「保存并重启大脑」**。
3. **体验「带我操作」**
   - 返回主面板，在顶部模式栏选择 **「带我操作」**。
   - 打开任意你想学习的软件窗口，在输入框点击示例（例如 *「教我在这个界面里怎么导出文件」* 或 *「告诉我下一步点哪里」*）或输入自己的问题，按回车发送（或按住 **`Ctrl+Alt+Space`** 语音提问）。
   - Freefall 会用中文回复操作步骤，并在屏幕浮层上标出目标位置；随时可按 **`Ctrl+Alt+F`** 呼出/隐藏面板，或 **连按两次 `Esc`** 立即停止。

---

## 本地开发与构建

- **Python 测试**：使用 Python 3.13 虚拟环境安装 `.[dev]` 后运行 `pytest`。
- **一键构建安装包（需 Rust MSVC + Python 3.13）**：在仓库根目录运行 `build.cmd`，或通过 GitHub Actions 工作流 `.github/workflows/build-windows-zh.yml` 自动编译便携版 ZIP 与 NSIS 安装包。

---

## 开源许可与致谢

本项目遵循 **MIT License**（见 [LICENSE](LICENSE)），并衷心致谢：
- 上游项目 [**walidboulanouar/freefall**](https://github.com/walidboulanouar/freefall)（Freefall v0.6.0 核心引擎、协议、Rust 客户端与安全架构，MIT）
- 参考项目 [**lingdujieshuo/freefall-windows**](https://github.com/lingdujieshuo/freefall-windows)（Tauri 2 Windows 桌面托盘、透明浮层、LocModel 检测与中文面板设计，MIT）
