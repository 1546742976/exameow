# Exameow

[简体中文](README_zh.md) · [English](README.md)

Exameow runs question banks, practice sessions, mock exams and wrong-answer tracking locally. An OpenAI-compatible AI model adds exam generation, document question extraction, grading and explanations. Practice and spreadsheet import work offline without a model.

### Import existing questions

Open **Practice → Import question bank**. Import CSV, XLS, XLSX, Word 97–2003 (.doc), modern Word (.docx), or PDF. Scanned PDF pages use on-device OCR. Word and PDF imports require an AI model. Review the questions, fill in or skip missing answers, and confirm to save the bank. Exports are saved as local files.

### AI model

Enter any OpenAI-compatible HTTP or HTTPS base URL and the model name in AI settings. Leave the key empty if the service needs none. AI requests send the content they process to the configured service.

### Build and run locally

- Install the dependencies and run `pnpm build`. The first build downloads the OCR assets, and subsequent builds use the cached files.
- Use `pnpm tauri dev` for desktop development. Run `pnpm build:cli` before using `pnpm tauri build --config src-tauri/tauri.desktop.conf.json` to package locally.
- For local web development, run `cargo run -p exameow-server` and `pnpm dev`, then open `http://localhost:5273`.
- On Linux, build the frontend and run `docker compose up --build`. Docker uses host networking so the app can reach the same machine's model. Open `http://127.0.0.1:3434`.
- Set `AI_ENDPOINT`, `AI_MODEL`, and optional `AI_API_KEY` for the web server and Docker. See [MCP.md](MCP.md) for local CLI and MCP access.

## Transfer between Windows and Android

Connect both devices to the same Wi-Fi. Open **Mine → System Settings → 同一 Wi-Fi 互传**. Start receiving on the destination, enter its one-time code on the sender, and confirm sending. Review and confirm the import on the destination. The code expires after three minutes. If prompted, allow Exameow on private networks in Windows Firewall.

Transfers include banks, question images, practice progress and wrong answers. For matching question IDs, the local question is kept and progress uses the latest timestamp. Overlapping daily totals use the larger counters per question type. The transfer limit is 32 MiB.

## Disclaimer

- This project is an **open-source learning tool**, intended for personal study, teaching, and internal training only.
- **AI-generated content is not guaranteed to be accurate.** Questions and analyses may contain errors — review them before use. The authors accept no liability for consequences arising from the use of generated content.
- **User-generated content (UGC) is the sole responsibility of its publisher.** Do not use the online exam feature to store or distribute unlawful, infringing, or sensitive material. The operator may remove violating content without notice. Reporting channels: ① the built-in **Report button** on every exam page — when 3 or more distinct IPs report the same exam, its link is **automatically locked and made inaccessible** pending admin review; ② GitHub Issues. Verified violations are taken down; wrongly suspended exams can be restored by the admin.
- The demo site (exam.superagentparty.com) is a free public service with **no guarantee of availability or data persistence** (exam data is retained for at most 7 days). Back up anything important.
- By using this project you accept all associated risks and agree to comply with the laws of your jurisdiction.

## Support

### Please star us!
⭐ Your support is the driving force for us to move forward!

### Tips Welcome!
<div align="center" style="display: flex; gap: 20px; justify-content: center; flex-wrap: wrap;">

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/agentparty)
[![爱发电](https://img.shields.io/badge/爱发电-支持我们-946ce6?style=for-the-badge&logo=affine&logoColor=white)](https://afdian.com/a/agentparty)

</div>

### Follow us
<div align="center">
  <a href="https://space.bilibili.com/26978344">
    <img src="screenshots/B.png" width="100" height="100" style="border-radius: 80%; overflow: hidden;" alt="bilibili"/>
  </a>
  <a href="https://www.youtube.com/@agentParty">
    <img src="screenshots/YT.png" width="100" height="100" style="border-radius: 80%; overflow: hidden;" alt="youtube"/>
  </a>
</div>

### Join the Community
If you have any questions or issues with the project, you are welcome to join our community.

1. QQ Group: `931057213` (Full) / `902882342` (Group 2)

2. Discord: [Discord link](https://discord.gg/f2dsAKKr2V)

## Contributors

<a href="https://github.com/heshengtao/exameow/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=heshengtao/exameow" alt="Contributors to heshengtao/exameow" />
</a>

## License

Apache-2.0

## Third-Party Licenses

This project uses third-party open source software. A complete list of dependencies, their licenses, and license URLs can be found in [THIRD_PARTY_LICENSES.csv](THIRD_PARTY_LICENSES.csv).
