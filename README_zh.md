# Exameow

[简体中文](README_zh.md) · [English](README.md)

过了喵在本机管理题库、练习、模拟考试和错题。连接 AI 模型后，可以生成题目、识别文档中的原题、判分和讲解。普通练习和表格导入可以直接离线使用。

### 导入已有题目

进入「练习 → 导入题库」。支持 CSV、XLS、XLSX、Word 97–2003（.doc）、现代 Word（.docx）和 PDF。扫描版 PDF 会先在本地识字。Word 和 PDF 需要先配置 AI 模型。核对预览后保存，答案缺失的题可以补齐，也可以跳过。题库可以导出为本地文件。

### AI 模型

在「我的 → AI 设置」填写 OpenAI 兼容接口的 HTTP 或 HTTPS 地址和模型名。地址可以是本机、局域网或公网。服务无需密钥时留空。使用 AI 功能时，处理所需的内容会发给你配置的服务。

### 本地开发与构建

- 安装依赖后运行 `pnpm build` 构建前端。首次构建会下载识字模型，之后使用已有文件。
- 运行 `pnpm tauri dev` 调试桌面版。先运行 `pnpm build:cli`，再用 `pnpm tauri build --config src-tauri/tauri.desktop.conf.json` 在本机打包。
- 本机 Web 使用 `cargo run -p exameow-server` 加 `pnpm dev`，浏览器打开 `http://localhost:5273`。
- Linux Docker 在前端构建后执行 `docker compose up --build`，通过主机网络访问本机模型，页面地址为 `http://127.0.0.1:3434`。
- Web 和 Docker 可通过 `AI_ENDPOINT`、`AI_MODEL`、可选的 `AI_API_KEY` 设置 AI 模型。桌面 CLI 和 MCP 用法见 [MCP.md](MCP.md)。

## Windows 与安卓互传

两台设备连同一个 Wi-Fi，打开「我的 → 系统设置 → 同一 Wi-Fi 互传」。接收端点「开始接收」，发送端填写接收端的连接码并点「确认发送」。接收端核对题库与图片数量后点「确认导入」。连接码持续 3 分钟，每次接收使用一次新码。Windows 防火墙弹窗中选择允许专用网络。

传输包含题库、图片、练习进度和错题。重复题目保留本机版本，练习进度与错题记录优先使用较新的一项。按日统计合并时，同日同题型取较大的计数。单次最多 32 MiB。

## 免责声明

- 本项目为**开源学习工具**,仅供个人学习、教学与内部培训等合法场景使用。
- **AI 生成内容的准确性不作保证**。题目与解析可能存在错误,请人工核对后使用;因使用生成内容造成的任何后果,项目作者不承担责任。
- **用户生成内容(UGC)与本项目无关**。通过在线考试功能发布的内容由发布者(教师)自行负责,严禁用于存储或分发违法违规、侵权或敏感信息;运营方有权在不通知的情况下删除违规内容。举报渠道:① 考试页面右上角内置**举报按钮**——当 ≥3 个不同 IP 的用户举报同一场考试时,该考试链接会**自动锁定为不可访问**,进入管理员复核队列;② 通过 GitHub Issues 举报。核实后违规内容将予以下架,误封的考试可由管理员恢复。
- 演示站(exam.superagentparty.com)为免费公共服务,**不承诺可用性与数据持久性**(考试数据最多保留 7 天)。重要数据请自行备份。
- 使用本项目即表示你同意自行承担使用风险,并遵守所在国家/地区的法律法规。

## 支持我们

### 请给我们点个 Star！
⭐ 你的支持是我们前进的动力！

### 欢迎打赏！
<div align="center" style="display: flex; gap: 20px; justify-content: center; flex-wrap: wrap;">

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/agentparty)
[![爱发电](https://img.shields.io/badge/爱发电-支持我们-946ce6?style=for-the-badge&logo=affine&logoColor=white)](https://afdian.com/a/agentparty)

</div>

### 关注我们
<div align="center">
  <a href="https://space.bilibili.com/26978344">
    <img src="screenshots/B.png" width="100" height="100" style="border-radius: 80%; overflow: hidden;" alt="bilibili"/>
  </a>
  <a href="https://www.youtube.com/@agentParty">
    <img src="screenshots/YT.png" width="100" height="100" style="border-radius: 80%; overflow: hidden;" alt="youtube"/>
  </a>
</div>

### 加入社区
如果你在使用过程中遇到任何问题，欢迎加入我们的社区交流。

1. QQ 群：`931057213`（1群已满） `902882342`（2群）

2. Discord: [Discord 链接](https://discord.gg/f2dsAKKr2V)

## 贡献者

<a href="https://github.com/heshengtao/exameow/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=heshengtao/exameow" alt="heshengtao/exameow 的贡献者" />
</a>

## License

Apache-2.0
