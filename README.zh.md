# TACTIL — 触觉输出层：盲文格式（BRF、Unicode）、点显器、盲文压印机、触摸屏振动；使用 louis-rs 进行翻译。

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **中文**

版本：0.1.0-alpha.1 · 最后更新：2026-11-22

🌐 https://tactil.chiuta.ro

## 状态

早期骨架（pre-alpha）：工作区（workspace）可以构建，测试在 CI 中通过。每一项计划中的功能都是 `docs/issues/` 中的一个开放任务。

## 计划范围

- 六点和八点盲文单元；每个 BRF 字符都映射到其点位组合，并记录在一张表中。
- 页面布局：每行单元数、每页行数，以及绝不会拆分单元组的自动换行。
- 支持换页符（form feed）和可配置行尾的 BRF 写入器，以及 PEF（Portable Embosser Format）写入器。
- 可选后端：通过 `louis-rs` 将文本转换为单元，通过 BRLTTY/BrlAPI 输出到盲文点显器。
- 触摸屏振动时序模型（ATINGERE 的核心）和基于光栅图像的触觉图形。

以上内容目前都尚未实现：每一项都是 `docs/issues/` 中的一个开放任务。

## 构建与测试

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## 参与贡献

请阅读 `CONTRIBUTING.md`，从 `docs/issues/` 中选择一个带有 `good first issue` 标签的任务，然后提交 pull request。再小的贡献也不嫌小：表格中的一行、一个测试或一份翻译都算数。

## 独立实现

依据公开规范和教科书编写；未复制任何第三方源代码（参见 `CLEANROOM.md`）。

<!-- fff:quality:start -->
## 质量与安全

**Lighthouse**（2026-12-18；v12.8.2；移动设备模拟，未启用压缩的本地服务器）：性能 97 · 无障碍 100 · 最佳实践 100 · SEO 92。

评分是在未启用压缩的本地服务器上测得的；在其他主机上结果可能不同。

**实时质量页面：** 在页面地址后添加 `?calitate`（或在其后添加 `#calitate`），即可查看评分圆环、在你自己的浏览器中测得的性能检查，以及安全检查（HTTPS、Content-Security-Policy、Cookie、第三方主机等）。

- **Content-Security-Policy：** 页面针对脚本声明了严格的政策，既不允许 `unsafe-inline`，也不允许 `unsafe-eval`。
- **未声明任何外部连接：** 页面未声明任何对外主机（egress: none）。
- **漏洞报告：** 请参阅 `SECURITY.md`。
- **依赖项更新：** 已启用 Dependabot（`.github/dependabot.yml`）。

最新检查（格式化、代码检查、测试、依赖项审计）的详细信息请见主 README。
<!-- fff:quality:end -->

## 许可证

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## 支持

Trade-free：无追踪，无广告。如果它对您有用，可以支持作者： https://buymeacoffee.com/echo.of.the.strings
